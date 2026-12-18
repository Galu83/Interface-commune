//! Les demandes d'ouverture que le fil des fenêtres lit, en calcul pur (C-130) : depuis quand
//! elles attendent, laquelle est oubliée, que faire d'une demande pour la surface déjà montrée,
//! et chaque ligne du journal. La bibliothèque (`interface_commune::fenetres`) garde le canal, le
//! fil et la fenêtre ; elle reprend tout ceci à ses chemins.

use std::collections::VecDeque;
use std::time::Duration;

use super::temps::Horodatage;
use crate::theme::Surface;

/// Une demande envoyée et toujours pas lue par le fil des fenêtres après ce temps est notée au
/// journal, une fois, au plus tard à l'envoi suivant (un nouveau clic sur l'icône). Une
/// demande est d'ordinaire lue en quelques millisecondes ; pendant un réveil de Windows
/// (`interface_commune::reprise`), en 2 s au plus.
pub const DEMANDE_OUBLIEE: Duration = Duration::from_secs(3);

/// Les demandes envoyées et pas encore lues : l'heure de chaque envoi, dans l'ordre (la même
/// file que le canal). `T` : l'instant ([`Horodatage`]).
#[derive(Debug)]
pub struct NonLues<T> {
    envois: VecDeque<T>,
    /// L'attente en cours a déjà été notée au journal (une fois par attente).
    notee: bool,
}

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for NonLues<T> {
    fn default() -> Self {
        NonLues {
            envois: VecDeque::new(),
            notee: false,
        }
    }
}

impl<T> NonLues<T> {
    /// Une demande vient d'être envoyée.
    pub fn envoyee(&mut self, maintenant: T) {
        self.envois.push_back(maintenant);
    }

    /// La dernière demande n'a pas pu partir : plus personne ne peut la lire.
    pub fn refusee(&mut self) {
        self.envois.pop_back();
    }

    /// Une demande vient d'être lue ; la file vidée, une nouvelle attente pourra être notée.
    pub fn lue(&mut self) {
        self.envois.pop_front();
        if self.envois.is_empty() {
            self.notee = false;
        }
    }
}

impl<T: Horodatage> NonLues<T> {
    /// Depuis combien de temps la plus ancienne demande attend d'être lue (`None` : aucune).
    pub fn attente(&self, maintenant: T) -> Option<Duration> {
        self.envois.front().map(|t| maintenant.depuis_ou_zero(*t))
    }

    /// Avant un nouvel envoi : l'attente de la plus ancienne demande non lue, si elle dépasse
    /// [`DEMANDE_OUBLIEE`] et n'a pas encore été notée (rendue une seule fois par attente), et
    /// le nombre de demandes qui attendent.
    pub fn oubliee(&mut self, maintenant: T) -> Option<(Duration, usize)> {
        let attente = self.attente(maintenant)?;
        if attente < DEMANDE_OUBLIEE || self.notee {
            return None;
        }
        self.notee = true;
        Some((attente, self.envois.len()))
    }
}

/// La ligne du journal d'une demande oubliée : `attente` depuis l'envoi de la plus ancienne,
/// `non_lues` en tout, et l'état du fil des fenêtres vu par la sonde (`None` : pas inscrit).
pub fn phrase_demande_oubliee(attente: Duration, non_lues: usize, fil: Option<(bool, &str)>) -> String {
    let fil = match fil {
        Some((repos, etape)) => {
            let etape = if etape.is_empty() { "aucune" } else { etape };
            format!(
                "fil des fenêtres {}, dernière étape « {etape} »",
                if repos { "au repos" } else { "au travail" }
            )
        }
        None => "fil des fenêtres pas surveillé".into(),
    };
    format!(
        "Fenêtres : {non_lues} demande(s) d'ouverture pas lue(s) par la fenêtre du volet, la plus ancienne depuis {} ms ({fil}) ; elle est réveillée de nouveau.",
        attente.as_millis()
    )
}

/// Une demande pour la surface que la fenêtre du volet dit déjà montrée : ce qu'elle en fait
/// vraiment. Avant, la demande était ignorée sans un mot : une ouverture restée en route (encore
/// en mise en place, ou cachée pour Windows sans que le volet le sache) le restait, et chaque
/// clic de plus aussi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DejaMontree {
    /// Montrée et visible : la demande est en double ; rien.
    Rien,
    /// Encore en mise en place : elle est relancée (montrée encore, une image demandée).
    Relancer,
    /// Dite montrée, mais cachée ou réduite pour Windows : elle est ouverte de nouveau, en entier.
    Rouvrir,
}

/// Que faire d'une demande pour la surface déjà montrée ? `mise_en_place` : elle est encore en
/// mise en place ; `visible` : sa fenêtre est visible pour Windows (`IsWindowVisible`) et pas
/// réduite (`IsIconic` : eframe n'en ferait aucune image).
pub fn deja_montree(mise_en_place: bool, visible: bool) -> DejaMontree {
    match (mise_en_place, visible) {
        (true, _) => DejaMontree::Relancer,
        (false, true) => DejaMontree::Rien,
        (false, false) => DejaMontree::Rouvrir,
    }
}

/// « le volet » ou « le petit menu », pour le journal.
pub(crate) fn nom_de(s: Surface) -> &'static str {
    match s {
        Surface::Volet => "le volet",
        Surface::Menu => "le petit menu",
    }
}

/// La ligne du journal d'une demande pour la surface `s`, déjà montrée ([`deja_montree`]) ;
/// `depuis` : le temps écoulé depuis la demande qui l'a ouverte.
pub fn phrase_deja_montree(s: Surface, que_faire: DejaMontree, depuis: Duration) -> String {
    let ms = depuis.as_millis();
    match que_faire {
        DejaMontree::Rien => format!(
            "Volet : demande d'ouverture ignorée : {} est déjà montré (depuis {ms} ms).",
            nom_de(s)
        ),
        DejaMontree::Relancer => format!(
            "Volet : demande d'ouverture reçue alors que {} est encore en mise en place (depuis {ms} ms) : mise en place relancée.",
            nom_de(s)
        ),
        DejaMontree::Rouvrir => format!(
            "Volet : {} était dit montré (depuis {ms} ms) mais sa fenêtre est cachée ou réduite pour Windows : rouvert.",
            nom_de(s)
        ),
    }
}

/// La ligne du journal d'une ouverture annulée avant d'apparaître : un clic sur l'icône (la
/// même surface) ou un clic en dehors a demandé la fermeture pendant sa mise en place.
pub fn phrase_ouverture_annulee(s: Surface, images: u8, depuis: Duration) -> String {
    format!(
        "Volet : ouverture annulée avant d'apparaître ({}, après {images} image(s) de mise en place, {} ms après la demande) : un clic l'a refermé.",
        nom_de(s),
        depuis.as_millis()
    )
}

/// La ligne du journal d'une demande lue en retard par la fenêtre du volet : `attente` depuis
/// son envoi.
pub fn phrase_lue_en_retard(attente: Duration) -> String {
    format!(
        "Volet : demande d'ouverture lue {} ms après son envoi (la fenêtre du volet n'a pas été réveillée à temps).",
        attente.as_millis()
    )
}

/// La ligne du journal des demandes laissées sans être lues parce que la fenêtre du volet se
/// ferme (fin du logiciel, ou fenêtre à recréer).
pub fn phrase_pas_lues_a_la_sortie(attente: Duration) -> String {
    format!(
        "Volet : demande(s) d'ouverture pas lue(s), la fenêtre du volet se ferme (la plus ancienne attend depuis {} ms).",
        attente.as_millis()
    )
}

#[cfg(test)]
mod essais {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// C-130 : une demande pour la surface déjà montrée n'est plus ignorée en silence. Encore
    /// en mise en place, elle la relance ; dite montrée mais cachée pour Windows, elle la
    /// rouvre ; montrée et visible, elle est en double. Chaque cas a sa ligne au journal.
    #[test]
    fn demande_pour_la_surface_deja_montree() {
        assert_eq!(deja_montree(true, false), DejaMontree::Relancer);
        assert_eq!(deja_montree(true, true), DejaMontree::Relancer);
        assert_eq!(deja_montree(false, false), DejaMontree::Rouvrir);
        assert_eq!(deja_montree(false, true), DejaMontree::Rien);
        let l = phrase_deja_montree(Surface::Menu, DejaMontree::Relancer, ms(1_250));
        assert_eq!(
            l,
            "Volet : demande d'ouverture reçue alors que le petit menu est encore en mise en place (depuis 1250 ms) : mise en place relancée."
        );
        let l = phrase_deja_montree(Surface::Volet, DejaMontree::Rouvrir, ms(40));
        assert!(
            l.contains("le volet était dit montré") && l.contains("rouvert"),
            "{l}"
        );
        let l = phrase_deja_montree(Surface::Volet, DejaMontree::Rien, ms(40));
        assert!(l.contains("ignorée") && l.contains("déjà montré"), "{l}");
        let l = phrase_ouverture_annulee(Surface::Volet, 1, ms(12));
        assert!(
            l.contains("annulée avant d'apparaître") && l.contains("1 image(s)"),
            "{l}"
        );
        assert!(phrase_lue_en_retard(ms(3_400)).contains("3400 ms après son envoi"));
        assert!(phrase_pas_lues_a_la_sortie(ms(70)).contains("70 ms"));
    }

    /// C-130 : une demande envoyée et pas lue est notée une seule fois, au premier envoi qui
    /// la trouve plus vieille que [`DEMANDE_OUBLIEE`] ; lue, l'attente repart à zéro et une
    /// nouvelle attente pourra être notée.
    #[test]
    fn demandes_pas_lues() {
        let t0 = Duration::from_secs(1_000);
        let mut n = NonLues::default();
        assert_eq!(n.oubliee(t0), None);
        n.envoyee(t0);
        assert_eq!(n.attente(t0 + ms(500)), Some(ms(500)));
        // Un clic de plus, trop tôt pour dire la demande oubliée.
        assert_eq!(n.oubliee(t0 + ms(1_000)), None);
        n.envoyee(t0 + ms(1_000));
        // Le clic suivant, 4 s après la première : notée, une fois.
        assert_eq!(n.oubliee(t0 + ms(4_000)), Some((ms(4_000), 2)));
        n.envoyee(t0 + ms(4_000));
        assert_eq!(n.oubliee(t0 + ms(9_000)), None);
        // Toutes lues : plus rien n'attend ; une nouvelle attente sera notée.
        n.lue();
        n.lue();
        assert_eq!(n.attente(t0 + ms(9_000)), Some(ms(5_000)));
        n.lue();
        assert_eq!(n.attente(t0 + ms(9_000)), None);
        n.envoyee(t0 + ms(10_000));
        assert_eq!(
            n.oubliee(t0 + ms(14_000)),
            Some((ms(4_000), 1)),
            "une nouvelle attente n'est pas notée"
        );
        let l = phrase_demande_oubliee(ms(4_000), 1, Some((true, "volet : début de l'image")));
        assert_eq!(
            l,
            "Fenêtres : 1 demande(s) d'ouverture pas lue(s) par la fenêtre du volet, la plus ancienne depuis 4000 ms (fil des fenêtres au repos, dernière étape « volet : début de l'image ») ; elle est réveillée de nouveau."
        );
        assert!(phrase_demande_oubliee(ms(4_000), 1, None).contains("pas surveillé"));
    }

    /// La demande qui n'a pas pu partir n'attend personne ; celles d'avant attendent toujours.
    /// Une horloge qui recule ne fait rien attendre.
    #[test]
    fn demande_refusee_et_horloge_qui_recule() {
        let mut n = NonLues::default();
        n.envoyee(ms(100));
        n.envoyee(ms(200));
        n.refusee();
        assert_eq!(n.attente(ms(50)), Some(Duration::ZERO));
        assert_eq!(n.oubliee(ms(3_100)), Some((ms(3_000), 1)), "juste à la limite");
        n.lue();
        assert_eq!(n.attente(ms(9_000)), None);
    }
}
