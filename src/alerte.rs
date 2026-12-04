//! L'alerte du volet : un choix illustré marqué « à confirmer » ([`Confirmation`]) ne ferme pas
//! le volet à son clic. Le volet montre l'alerte **à la place de ses briques** : un titre, une
//! phrase et deux boutons, « confirmer » puis « annuler » (le principal, en accent).
//!
//! - **Annuler** : le bouton principal, Entrée et Échap. L'alerte se retire, les briques
//!   reviennent ; le volet reste ouvert (un second Échap le ferme). Un clic hors du volet le
//!   ferme, alerte comprise : rien n'est rendu.
//! - **Confirmer** : seul ce bouton rend la clé du choix au logiciel (`Reglages::action`),
//!   volet fermé, comme un choix ordinaire.
//! - **Jamais sous la souris du clic qui ouvre l'alerte** : l'alerte garde au moins la hauteur
//!   des briques qu'elle remplace (le volet ne change pas de taille ni de place), et ses
//!   boutons se posent en bas, ou juste sous le texte, ou plus bas encore, là où ce point n'est
//!   pas ([`haut_des_boutons`]). En plus, les boutons ne répondent pas pendant
//!   [`DELAI_BOUTONS`] : le second clic d'un double-clic ne confirme jamais.
//!
//! L'alerte montrée est gardée dans la mémoire egui du volet, d'une image à l'autre ; elle
//! s'ouvre au clic, ou par le logiciel (`Poste::ouvrir_volet(Some(cle))`), et se retire quand
//! le volet se cache.

use egui::{Key, Modifiers, Rect, RichText, Sense, Ui, vec2};

use crate::apparence::couleur;
use crate::briques::Brique;
use crate::dessin::{self, Genre, icone};
use crate::polices::semibold;
use crate::theme::{Palette, TAILLE_TEXTE, Ton};

/// La demande de confirmation d'un choix illustré : ce que dit l'alerte et ses deux boutons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    /// En gras, après le triangle « attention » (« Écran 1 et Écran 2 resteront noirs »).
    pub titre: String,
    /// La phrase dessous, qui passe à la ligne.
    pub phrase: String,
    /// Le bouton qui confirme (« Afficher quand même ») : le seul qui rend la clé du choix.
    pub confirmer: String,
    /// Le bouton principal, en accent (« Annuler ») : aussi Entrée et Échap.
    pub annuler: String,
}

/// Les boutons de l'alerte ne répondent pas pendant ce temps après son ouverture (secondes) :
/// le temps de double-clic de Windows par défaut. Le second clic d'un double-clic tombe dedans.
pub const DELAI_BOUTONS: f64 = 0.5;
/// La hauteur des boutons (points : celle de `dessin::bouton`).
const HAUTEUR_BOUTONS: f32 = 32.0;
/// Le vide gardé autour du point de la souris : aucun bouton ne s'en approche plus (points).
pub const MARGE_SOURIS: f32 = 8.0;
/// Les marges de l'alerte (gauche et droite, haut et bas).
const MARGES: [i8; 2] = [12, 10];
/// L'écart entre le texte et les boutons, au plus près.
const ECART_TEXTE: f32 = 12.0;

/// L'alerte montrée dans le volet, gardée d'une image à l'autre.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Montree {
    /// La clé du choix à confirmer.
    pub cle: String,
    /// Où était la souris au clic qui l'a ouverte (hauteur, en points) ; `None` : ouverte par
    /// le logiciel ou au clavier.
    pub souris_y: Option<f32>,
    /// Quand elle s'est ouverte (temps d'egui, secondes).
    pub depuis: f64,
    /// La hauteur des briques qu'elle remplace : elle n'est jamais plus basse.
    pub hauteur_min: f32,
}

/// Ce que l'utilisateur a fait dans l'alerte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reponse {
    /// Le bouton qui confirme : la clé du choix.
    Confirmer(String),
    /// Annuler, Entrée ou Échap.
    Annuler,
}

fn id_montree() -> egui::Id {
    egui::Id::unique("interface_commune::alerte du volet")
}

fn id_hauteur() -> egui::Id {
    egui::Id::unique("interface_commune::hauteur des briques du volet")
}

fn id_boutons() -> egui::Id {
    egui::Id::unique("interface_commune::boutons de l'alerte")
}

/// L'alerte montrée dans le volet de ce contexte, s'il y en a une.
pub(crate) fn montree(ctx: &egui::Context) -> Option<Montree> {
    ctx.data(|d| d.get_temp::<Montree>(id_montree()))
}

/// Ouvre l'alerte du choix `cle` ; `souris_y` : la hauteur du clic qui l'ouvre (points), que
/// les boutons évitent.
pub(crate) fn ouvrir(ctx: &egui::Context, cle: &str, souris_y: Option<f32>) {
    let m = Montree {
        cle: cle.to_string(),
        souris_y,
        depuis: ctx.input(|i| i.time),
        hauteur_min: ctx.data(|d| d.get_temp::<f32>(id_hauteur())).unwrap_or(0.0),
    };
    ctx.data_mut(|d| d.insert_temp(id_montree(), m));
    ctx.request_repaint();
}

/// Montre l'alerte du choix `cle` dans le volet de ce contexte, comme si le logiciel l'avait
/// demandée (`Poste::ouvrir_volet(Some(cle))`) : sans point de souris à éviter. Sans effet
/// visible si aucun choix du volet n'a cette clé et une [`Confirmation`].
pub fn montrer(ctx: &egui::Context, cle: &str) {
    ouvrir(ctx, cle, None);
}

/// Retire l'alerte (le volet se cache, ou l'utilisateur a répondu).
pub fn retirer(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.remove::<Montree>(id_montree());
        d.remove::<[Rect; 2]>(id_boutons());
    });
}

/// Retient la hauteur des briques dessinées à cette image (points) : l'alerte qui les
/// remplacera n'en aura pas moins.
pub(crate) fn retenir_hauteur(ctx: &egui::Context, hauteur: f32) {
    ctx.data_mut(|d| d.insert_temp(id_hauteur(), hauteur));
}

/// Les boutons de l'alerte à la dernière image : (confirmer, annuler). Pour les essais.
#[cfg(test)]
pub(crate) fn boutons(ctx: &egui::Context) -> Option<[Rect; 2]> {
    ctx.data(|d| d.get_temp::<[Rect; 2]>(id_boutons()))
}

/// La confirmation que demande le choix illustré `cle` parmi ces briques, s'il en demande une.
pub(crate) fn confirmation_de<'a>(briques: &'a [Brique], cle: &str) -> Option<&'a Confirmation> {
    briques.iter().find_map(|b| match b {
        Brique::ChoixIllustre {
            cle: k,
            confirmer: Some(c),
            ..
        } if k == cle => Some(c),
        Brique::ChoixIllustre { .. }
        | Brique::Interrupteur { .. }
        | Brique::Choix { .. }
        | Brique::Segments { .. }
        | Brique::Appareil { .. }
        | Brique::Section(_)
        | Brique::Raccourcis(_)
        | Brique::Action { .. }
        | Brique::Pastilles { .. } => None,
    })
}

/// Le haut de la rangée des boutons (points). Elle va de préférence **en bas** de l'alerte
/// (`bas` : son haut à cet endroit), sinon **juste sous le texte** (`apres_texte`) ; si le point
/// de la souris (`souris_y`) tombe dans la rangée à ces deux places, à [`MARGE_SOURIS`] près, la
/// rangée descend **sous ce point** (l'alerte grandit d'autant). Jamais au-dessus du texte.
pub fn haut_des_boutons(apres_texte: f32, bas: f32, hauteur: f32, souris_y: Option<f32>) -> f32 {
    let bas = bas.max(apres_texte);
    let libre = |y: f32| souris_y.is_none_or(|s| s < y - MARGE_SOURIS || s > y + hauteur + MARGE_SOURIS);
    if libre(bas) {
        bas
    } else if libre(apres_texte) {
        apres_texte
    } else {
        // Les deux places tombent sous la souris : plus bas que le point, et jamais plus haut
        // que la place du bas.
        souris_y.map_or(bas, |s| (s + MARGE_SOURIS + 1.0).max(bas))
    }
}

/// Dessine l'alerte `m` de la confirmation `c`, à la place des briques ; rend la réponse de
/// l'utilisateur à cette image. Entrée et Échap sont pris ici (le volet ne les voit pas).
pub(crate) fn dessiner(ui: &mut Ui, p: &Palette, c: &Confirmation, m: &Montree) -> Option<Reponse> {
    let entree = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let echap = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let actifs = ui.input(|i| i.time) - m.depuis >= DELAI_BOUTONS;
    let haut = ui.cursor().top();
    // L'écart qu'egui ajoute après le cadre : il compte dans la hauteur des briques.
    let ecart = ui.spacing().item_spacing.y;
    let mut reponse = None;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(MARGES[0], MARGES[1]))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            let attention = Ton::Attention;
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(dessin::ETAT_ICONE, 20.0), Sense::hover());
                icone(ui, r.center(), attention.glyphe(), 14.0, attention.couleur(p));
                ui.add(
                    egui::Label::new(
                        RichText::new(dessin::insecables(&c.titre)).font(semibold(TAILLE_TEXTE)),
                    )
                    .wrap(),
                );
            });
            ui.add(
                egui::Label::new(
                    RichText::new(dessin::insecables(&c.phrase))
                        .size(TAILLE_TEXTE)
                        .color(couleur(p.texte_secondaire)),
                )
                .wrap(),
            );
            let apres_texte = ui.cursor().top() + ECART_TEXTE;
            let bas = haut + m.hauteur_min - ecart - f32::from(MARGES[1]) - HAUTEUR_BOUTONS;
            let y = haut_des_boutons(apres_texte, bas, HAUTEUR_BOUTONS, m.souris_y);
            ui.add_space((y - ui.cursor().top()).max(0.0));
            let rangee = Rect::from_min_size(
                egui::pos2(ui.cursor().left(), y),
                vec2(ui.available_width(), HAUTEUR_BOUTONS),
            );
            let (annuler, confirmer) = ui
                .scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(rangee)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                    |ui| {
                        let a = dessin::bouton(ui, p, None, &c.annuler, Genre::Accent);
                        dessin::focus(ui, p, &a, 4);
                        let k = dessin::bouton(ui, p, None, &c.confirmer, Genre::Normal);
                        dessin::focus(ui, p, &k, 4);
                        (a, k)
                    },
                )
                .inner;
            ui.ctx()
                .data_mut(|d| d.insert_temp(id_boutons(), [confirmer.rect, annuler.rect]));
            if actifs && annuler.clicked() {
                reponse = Some(Reponse::Annuler);
            } else if actifs && confirmer.clicked() && !entree {
                reponse = Some(Reponse::Confirmer(m.cle.clone()));
            }
            if !actifs {
                // Une image de plus quand les boutons se réveillent, même sans geste.
                let reste = DELAI_BOUTONS - (ui.input(|i| i.time) - m.depuis);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(reste.max(0.0)));
            }
        });
    let fait = ui.cursor().top() - haut;
    if fait < m.hauteur_min {
        ui.add_space(m.hauteur_min - fait);
    }
    if entree || echap {
        reponse = Some(Reponse::Annuler);
    }
    reponse
}

#[cfg(test)]
#[path = "alerte_essais.rs"]
mod essais;
