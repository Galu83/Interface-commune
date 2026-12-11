//! L'écoute des changements de réglage de Windows (C-127) : une fenêtre qui reçoit les messages
//! diffusés par Windows (la fenêtre cachée d'une zone, donc celle de l'icône) les passe à
//! [`message_de_windows`] ; si le thème a changé, les fenêtres qui le suivent
//! ([`Abonnement`]) sont réveillées.

use std::sync::Mutex;

use ic_coeur::theme::est_un_message_du_theme;

use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;
use crate::theme::ChoixWindows;

/// Ce que partagent les fenêtres qui écoutent Windows et celles qui suivent le thème.
struct Partage {
    /// Le nombre d'écoutes en cours ([`ecouter_windows`]).
    ecoutes: usize,
    /// Le numéro du dernier changement du thème vu par une écoute.
    changements: u64,
    /// Le dernier thème lu sur un message (`None` : aucun encore ; le premier message compte
    /// donc toujours pour un changement). Windows prévient chaque fenêtre qui écoute : la
    /// première reçue compte, les suivantes voient que rien n'a changé depuis.
    dernier_lu: Option<ChoixWindows>,
    /// Les fenêtres à réveiller quand le thème change.
    a_reveiller: Vec<Suiveuse>,
    /// Le numéro de la prochaine inscription.
    prochaine: u64,
}

/// Une fenêtre qui suit le thème : le numéro de son inscription, son contexte, la fenêtre egui.
struct Suiveuse {
    numero: u64,
    contexte: egui::Context,
    fenetre: egui::ViewportId,
}

// ÉTAT GLOBAL : la fenêtre qui reçoit le message de Windows (l'icône, une zone) et celles qui
// suivent le thème (`Apparence`) vivent sur des fils différents et n'ont aucun autre lien.
static PARTAGE: Mutex<Partage> = Mutex::new(Partage {
    ecoutes: 0,
    changements: 0,
    dernier_lu: None,
    a_reveiller: Vec::new(),
    prochaine: 1,
});

/// Ce que rend [`ecouter_windows`] : l'écoute dure tant que cette valeur vit.
#[must_use = "Windows n'est écouté que tant que cette valeur vit"]
pub struct EcouteDeWindows(());

impl Drop for EcouteDeWindows {
    fn drop(&mut self) {
        let mut p = verrou(&PARTAGE);
        p.ecoutes = p.ecoutes.saturating_sub(1);
    }
}

/// Dit qu'une fenêtre de premier niveau de ce programme passe ses messages à
/// [`message_de_windows`] : tant que l'écoute vit, `Apparence::suivre` ne relit plus le thème
/// à heure fixe. `Horloge` et `Zone` le font d'elles-mêmes.
pub fn ecouter_windows() -> EcouteDeWindows {
    verrou(&PARTAGE).ecoutes += 1;
    EcouteDeWindows(())
}

/// Une fenêtre écoute-t-elle les messages de Windows ([`ecouter_windows`]) ?
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou
/// disparaître).
pub fn windows_ecoute() -> bool {
    verrou(&PARTAGE).ecoutes > 0
}

/// Le numéro du dernier changement du thème vu par une écoute.
pub(super) fn changements() -> u64 {
    verrou(&PARTAGE).changements
}

/// À appeler par la procédure d'une fenêtre qui écoute, pour chaque message reçu. Pour un
/// message du thème ([`est_un_message_du_theme`]), le thème est relu ; s'il a changé, les
/// `Apparence` suivies l'appliqueront à leur prochaine image, et leurs fenêtres sont
/// réveillées pour la faire (par un petit fil à part : la procédure n'attend jamais une
/// fenêtre). Rend `true` si le thème a changé.
pub fn message_de_windows(message: u32) -> bool {
    est_un_message_du_theme(message) && signaler(super::choix_windows())
}

/// Le thème lu sur un message : compté comme un changement s'il diffère du dernier lu.
fn signaler(lu: ChoixWindows) -> bool {
    let a_reveiller: Vec<(egui::Context, egui::ViewportId)> = {
        let mut p = verrou(&PARTAGE);
        if p.dernier_lu.as_ref() == Some(&lu) {
            return false;
        }
        p.dernier_lu = Some(lu);
        p.changements += 1;
        p.a_reveiller
            .iter()
            .map(|s| (s.contexte.clone(), s.fenetre))
            .collect()
    };
    if !a_reveiller.is_empty() {
        ignorer(
            std::thread::Builder::new()
                .name("thème : réveil".into())
                .spawn(move || {
                    for (contexte, fenetre) in a_reveiller {
                        contexte.request_repaint_of(fenetre);
                    }
                }),
            "sans ce fil, les fenêtres prennent le thème à leur prochaine image",
        );
    }
    true
}

/// L'inscription d'une fenêtre à réveiller quand le thème change, rendue quand elle est lâchée.
pub(super) struct Abonnement(u64);

impl Abonnement {
    /// Inscrit la fenêtre de `ctx`.
    pub(super) fn de(ctx: &egui::Context) -> Abonnement {
        // Lue avant de prendre le verrou : elle prend celui du contexte.
        let (contexte, fenetre) = (ctx.clone(), ctx.viewport_id());
        let mut p = verrou(&PARTAGE);
        let numero = p.prochaine;
        p.prochaine += 1;
        p.a_reveiller.push(Suiveuse {
            numero,
            contexte,
            fenetre,
        });
        Abonnement(numero)
    }

    #[cfg(test)]
    pub(super) fn numero(&self) -> u64 {
        self.0
    }
}

impl Drop for Abonnement {
    fn drop(&mut self) {
        // Le contexte est lâché après le verrou : sa mémoire pourrait tenir une autre inscription.
        let _rendue = {
            let mut p = verrou(&PARTAGE);
            let place = p.a_reveiller.iter().position(|s| s.numero == self.0);
            place.map(|i| p.a_reveiller.remove(i))
        };
    }
}

/// Le nombre de fenêtres inscrites sous ce numéro.
#[cfg(test)]
pub(super) fn inscrites(numero: u64) -> usize {
    verrou(&PARTAGE)
        .a_reveiller
        .iter()
        .filter(|s| s.numero == numero)
        .count()
}
