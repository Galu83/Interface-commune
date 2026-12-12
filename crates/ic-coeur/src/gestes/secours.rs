//! Les fenêtres perdues, en calcul pur : compter les pertes récentes, reconnaître une rafale,
//! décider quand recréer (tout de suite, ou au clic suivant avec le menu de Windows pour le
//! clic en cours), et la ligne du journal. La bibliothèque (`interface_commune::fenetres`)
//! garde la boucle, la panique attrapée et les fenêtres ; elle reprend tout ceci à ses
//! chemins.

use std::time::Duration;

use super::temps::Horodatage;

/// Au-delà de ce nombre de pertes de la fenêtre du volet en [`RAFALE`], elle n'est plus
/// recréée tout de suite : le clic reçoit le menu de secours, et elle est recréée au clic
/// suivant.
pub const RECREATIONS_EN_RAFALE: usize = 3;
/// La fenêtre de temps des pertes en rafale.
pub const RAFALE: Duration = Duration::from_secs(60);
/// Le temps qu'une fenêtre qui ne répond plus peut retenir la fermeture du logiciel (C-12) :
/// au-delà, il se ferme sans l'attendre.
pub const ATTENTE_FERMETURE: Duration = Duration::from_secs(5);

/// Les pertes récentes des fenêtres (la fenêtre du volet, ou toute la boucle des fenêtres).
/// `T` : l'instant ([`Horodatage`]).
#[derive(Debug, Clone)]
pub struct Pertes<T>(Vec<T>);

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for Pertes<T> {
    fn default() -> Self {
        Pertes(Vec::new())
    }
}

impl<T: Horodatage> Pertes<T> {
    /// Compte une perte ; rend le nombre de pertes dans la dernière [`RAFALE`].
    pub fn compter(&mut self, maintenant: T) -> usize {
        self.0.retain(|t| maintenant.depuis_ou_zero(*t) < RAFALE);
        self.0.push(maintenant);
        self.0.len()
    }
}

impl<T> Pertes<T> {
    /// Le nombre de pertes gardées (sans en compter une de plus).
    pub(crate) fn nombre(&self) -> usize {
        self.0.len()
    }

    /// `n` pertes dans la dernière [`RAFALE`] font-elles une rafale (plus de
    /// [`RECREATIONS_EN_RAFALE`]) ? Privée : la règle ne se lit que par [`decider_la_reprise`].
    fn en_rafale(n: usize) -> bool {
        n > RECREATIONS_EN_RAFALE
    }
}

/// Pourquoi la boucle des fenêtres s'est arrêtée alors qu'elle devait durer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Perte {
    /// Une panique attrapée (par exemple eframe qui ne peut plus rendre son contexte OpenGL
    /// courant au réveil des écrans), avec sa cause pour le journal
    /// (`interface_commune::fenetres::cause_de_panique`).
    Panique(String),
    /// Elle s'est fermée d'elle-même (par Windows).
    Fermee,
    /// Elle n'a pas pu être recréée, alors qu'elle a déjà été lancée : un échec passager
    /// (écrans en veille, carte graphique qui se relance).
    Echec(String),
}

/// Quand les fenêtres perdues sont recréées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reprise {
    /// Tout de suite ; le clic qui s'ouvrait est refait par les fenêtres recréées.
    Maintenant,
    /// Pertes en rafale (ou échec passager) : le menu de Windows pour le clic en cours, et
    /// les fenêtres sont recréées au clic suivant. Jamais de boucle folle, jamais bloqué
    /// jusqu'au prochain lancement.
    AuClicSuivant,
}

/// Quand recréer après `perte`, et le nombre de pertes dans la dernière [`RAFALE`]. Un échec
/// passager n'est pas une perte de plus : un nouvel essai au clic suivant, sans lire l'heure.
/// Sinon la perte est comptée (`maintenant` n'est appelé qu'alors) : au-delà de
/// [`RECREATIONS_EN_RAFALE`], au clic suivant ; sinon tout de suite.
///
/// **La seule copie de la règle de reprise** (A12-4) : la boucle de la bibliothèque
/// (`boucle_des_fenetres`) et la supervision d'une boucle du logiciel
/// (`superviser_les_fenetres`) l'appellent toutes deux, et n'en font que ce qu'elle rend.
/// Changer la règle, c'est changer cette fonction (et, si les mots changent, les phrases
/// d'[`EvenementPerte`]) ; l'essai `bords::fenetres::essais::reprise` le vérifie pour les deux.
pub fn decider_la_reprise<T: Horodatage>(
    perte: &Perte,
    pertes: &mut Pertes<T>,
    maintenant: impl FnOnce() -> T,
) -> (usize, Reprise) {
    if let Perte::Echec(_) = perte {
        return (pertes.nombre(), Reprise::AuClicSuivant);
    }
    let n = pertes.compter(maintenant());
    let reprise = if Pertes::<T>::en_rafale(n) {
        Reprise::AuClicSuivant
    } else {
        Reprise::Maintenant
    };
    (n, reprise)
}

/// Une perte des fenêtres, telle que la supervision la donne au logiciel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvenementPerte {
    /// Pourquoi les fenêtres se sont arrêtées.
    pub perte: Perte,
    /// Le nombre de pertes dans la dernière [`RAFALE`], celle-ci comprise.
    pub nombre: usize,
    /// Quand les fenêtres sont recréées.
    pub reprise: Reprise,
}

impl EvenementPerte {
    /// La ligne du journal (avec la cause, pour une panique).
    pub fn phrase(&self) -> String {
        let quoi = match &self.perte {
            Perte::Panique(cause) => format!("Fenêtres perdues ({cause})"),
            Perte::Fermee => "Fenêtres fermées par Windows".into(),
            Perte::Echec(e) => format!("Fenêtres impossibles à recréer ({e})"),
        };
        match (&self.perte, self.reprise) {
            (_, Reprise::Maintenant) => format!("{quoi} : recréées."),
            (Perte::Echec(_), Reprise::AuClicSuivant) => {
                format!("{quoi} : menu de Windows pour ce clic, nouvel essai au clic suivant.")
            }
            (_, Reprise::AuClicSuivant) => format!(
                "{quoi} : {} fois en {} s ; menu de Windows pour ce clic, recréées au clic suivant.",
                self.nombre,
                RAFALE.as_secs()
            ),
        }
    }

    /// La ligne du journal de la boucle de la bibliothèque, qui ne perd que sa fenêtre du
    /// volet et du petit menu. `refait` : le clic refait par la fenêtre recréée (« le volet »,
    /// « le petit menu »…), s'il y en a un.
    pub fn phrase_du_volet(&self, refait: Option<&str>) -> String {
        const FENETRE: &str = "Fenêtre du volet et du petit menu";
        let refait = refait
            .map(|clic| format!(" ; {clic} demandé est rouvert"))
            .unwrap_or_default();
        let rafale = format!("{} fois en {} s", self.nombre, RAFALE.as_secs());
        match (&self.perte, self.reprise) {
            (Perte::Panique(cause), Reprise::Maintenant) => {
                format!("{FENETRE} perdue ({cause}) : recréée{refait}.")
            }
            (Perte::Panique(cause), Reprise::AuClicSuivant) => format!(
                "{FENETRE} perdue ({cause}) : {rafale} ; menu de secours pour ce clic, recréée au clic suivant."
            ),
            (Perte::Fermee, Reprise::Maintenant) => {
                format!("{FENETRE} fermée par Windows : recréée{refait}.")
            }
            (Perte::Fermee, Reprise::AuClicSuivant) => {
                format!("{FENETRE} fermée par Windows : {rafale} ; recréée au clic suivant.")
            }
            (Perte::Echec(e), Reprise::Maintenant) => {
                format!("Volet impossible à recréer ({e}) ; nouvel essai tout de suite{refait}.")
            }
            (Perte::Echec(e), Reprise::AuClicSuivant) => format!(
                "Volet impossible à recréer ({e}) ; menu de secours pour ce clic, nouvel essai au clic suivant."
            ),
        }
    }
}

/// Ce que devient une fenêtre quand la boucle, perdue, est relancée (C-135, C-143).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relance {
    /// Recréée et montrée de nouveau.
    Recreer,
    /// Fermée : son dessin a fait perdre la boucle deux fois de suite.
    Fermer,
}

/// Les fois où le dessin d'une même fenêtre a fait perdre la boucle (C-143) : deux fois de suite,
/// elle est fermée au lieu d'être remontrée, sinon elle reviendrait devant et prendrait le focus
/// pour le perdre encore, sans fin. Le compte retombe quand une autre cause fait perdre la
/// boucle, ou après une [`RAFALE`] sans perte ; une fenêtre rouverte en commence un neuf.
#[derive(Debug, Clone)]
pub struct Fautes<T> {
    /// La perte qu'elle vient de causer, avant que la boucle soit relancée.
    derniere: Option<T>,
    /// Celle d'avant, si rien ne s'est passé entre les deux.
    precedente: Option<T>,
}

// À la main, pour la même raison que `Pertes`.
impl<T> Default for Fautes<T> {
    fn default() -> Self {
        Fautes {
            derniere: None,
            precedente: None,
        }
    }
}

impl<T: Horodatage> Fautes<T> {
    /// Le dessin de cette fenêtre fait perdre la boucle.
    pub fn noter(&mut self, maintenant: T) {
        self.derniere = Some(maintenant);
    }

    /// La boucle est relancée, quelle que soit la cause de sa perte.
    pub fn relancer(&mut self) -> Relance {
        let precedente = std::mem::replace(&mut self.precedente, self.derniere.take());
        match (precedente, self.precedente) {
            (Some(avant), Some(t)) if t.depuis_ou_zero(avant) < RAFALE => Relance::Fermer,
            _ => Relance::Recreer,
        }
    }
}

/// La ligne du journal pour une fenêtre fermée ([`Relance::Fermer`]), nommée par sa clé.
pub fn phrase_fenetre_fautive(cle: &str) -> String {
    format!("Fenêtre « {cle} » : son dessin a fait perdre les fenêtres deux fois de suite ; fermée.")
}

/// Comment finit la supervision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fin {
    /// Le logiciel se ferme.
    Quitter,
    /// La boucle n'a jamais pu être créée (ni OpenGL ni fenêtre possibles) : le menu de
    /// Windows pour de bon.
    Impossible(String),
}

#[cfg(test)]
mod essais {
    use super::*;

    fn s(n: u64) -> Duration {
        Duration::from_secs(1_000 + n)
    }

    /// Une fenêtre qui ne répond plus ne retient pas la fermeture plus de 5 s (C-12).
    #[test]
    fn la_fermeture_n_attend_pas_plus_de_5_s() {
        assert_eq!(ATTENTE_FERMETURE, Duration::from_secs(5));
    }

    /// Les pertes se comptent sur la dernière minute ; plus de trois font une rafale.
    #[test]
    fn pertes_sur_la_derniere_rafale() {
        let mut p = Pertes::<Duration>::default();
        assert_eq!(p.nombre(), 0);
        assert_eq!(p.compter(s(0)), 1);
        assert_eq!(p.compter(s(10)), 2);
        assert_eq!(p.compter(s(20)), 3);
        assert!(!Pertes::<Duration>::en_rafale(3));
        assert_eq!(p.compter(s(30)), 4);
        assert!(Pertes::<Duration>::en_rafale(4));
        // Une minute après la première, elle ne compte plus.
        assert_eq!(p.compter(s(60)), 4);
        assert_eq!(p.nombre(), 4);
        // Une horloge qui recule ne fait rien oublier.
        assert_eq!(p.compter(s(5)), 5);
    }

    /// Un échec passager : au clic suivant, sans compter ni lire l'heure. Une panique ou une
    /// fermeture : tout de suite, puis au clic suivant au-delà de trois en une minute.
    #[test]
    fn reprise_selon_la_perte() {
        let mut p = Pertes::<Duration>::default();
        let echec = Perte::Echec("écrans en veille".into());
        let heure_lue = std::cell::Cell::new(0);
        let horloge = |t| {
            heure_lue.set(heure_lue.get() + 1);
            t
        };
        assert_eq!(
            decider_la_reprise(&echec, &mut p, || horloge(s(0))),
            (0, Reprise::AuClicSuivant)
        );
        assert_eq!(heure_lue.get(), 0, "un échec ne lit pas l'heure");
        let panique = Perte::Panique("contexte perdu".into());
        for n in 1..=3 {
            assert_eq!(
                decider_la_reprise(&panique, &mut p, || horloge(s(n))),
                (n as usize, Reprise::Maintenant)
            );
        }
        assert_eq!(
            decider_la_reprise(&Perte::Fermee, &mut p, || horloge(s(4))),
            (4, Reprise::AuClicSuivant)
        );
        assert_eq!(heure_lue.get(), 4);
        assert_eq!(
            decider_la_reprise(&echec, &mut p, || horloge(s(5))),
            (4, Reprise::AuClicSuivant)
        );
        assert_eq!(heure_lue.get(), 4);
    }

    /// Les lignes du journal, mot pour mot.
    #[test]
    fn phrases_des_pertes() {
        let e = |perte, nombre, reprise| EvenementPerte {
            perte,
            nombre,
            reprise,
        };
        assert_eq!(
            e(Perte::Panique("p".into()), 1, Reprise::Maintenant).phrase(),
            "Fenêtres perdues (p) : recréées."
        );
        assert_eq!(
            e(Perte::Fermee, 4, Reprise::AuClicSuivant).phrase(),
            "Fenêtres fermées par Windows : 4 fois en 60 s ; menu de Windows pour ce clic, recréées au clic suivant."
        );
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::AuClicSuivant).phrase(),
            "Fenêtres impossibles à recréer (x) : menu de Windows pour ce clic, nouvel essai au clic suivant."
        );
    }

    /// Les lignes du journal de la boucle de la bibliothèque, mot pour mot.
    #[test]
    fn phrases_du_volet() {
        let e = |perte, nombre, reprise| EvenementPerte {
            perte,
            nombre,
            reprise,
        };
        let panique = || Perte::Panique("p".into());
        assert_eq!(
            e(panique(), 1, Reprise::Maintenant).phrase_du_volet(Some("le petit menu")),
            "Fenêtre du volet et du petit menu perdue (p) : recréée ; le petit menu demandé est rouvert."
        );
        assert_eq!(
            e(panique(), 1, Reprise::Maintenant).phrase_du_volet(None),
            "Fenêtre du volet et du petit menu perdue (p) : recréée."
        );
        assert_eq!(
            e(panique(), 4, Reprise::AuClicSuivant).phrase_du_volet(None),
            "Fenêtre du volet et du petit menu perdue (p) : 4 fois en 60 s ; menu de secours pour ce clic, recréée au clic suivant."
        );
        assert_eq!(
            e(Perte::Fermee, 2, Reprise::Maintenant).phrase_du_volet(None),
            "Fenêtre du volet et du petit menu fermée par Windows : recréée."
        );
        assert_eq!(
            e(Perte::Fermee, 5, Reprise::AuClicSuivant).phrase_du_volet(None),
            "Fenêtre du volet et du petit menu fermée par Windows : 5 fois en 60 s ; recréée au clic suivant."
        );
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::Maintenant).phrase_du_volet(Some("le volet")),
            "Volet impossible à recréer (x) ; nouvel essai tout de suite ; le volet demandé est rouvert."
        );
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::AuClicSuivant).phrase_du_volet(None),
            "Volet impossible à recréer (x) ; menu de secours pour ce clic, nouvel essai au clic suivant."
        );
    }

    /// C-143 : la fenêtre dont le dessin fait perdre la boucle revient une fois ; la deuxième de
    /// suite, elle est fermée.
    #[test]
    fn fenetre_fautive_fermee_a_la_deuxieme_perte() {
        let mut f = Fautes::<Duration>::default();
        assert_eq!(f.relancer(), Relance::Recreer, "elle n'a rien fait");
        f.noter(s(0));
        assert_eq!(f.relancer(), Relance::Recreer, "remontrée une fois");
        f.noter(s(59));
        assert_eq!(f.relancer(), Relance::Fermer);
    }

    /// C-143, « de suite » : le compte retombe quand une autre cause fait perdre la boucle, et
    /// après 60 s sans perte. Une perte notée deux fois avant la relance ne compte qu'une fois.
    #[test]
    fn le_compte_d_une_fenetre_fautive_retombe() {
        let mut f = Fautes::<Duration>::default();
        f.noter(s(0));
        assert_eq!(f.relancer(), Relance::Recreer);
        // Une autre cause.
        assert_eq!(f.relancer(), Relance::Recreer);
        f.noter(s(2));
        f.noter(s(3));
        assert_eq!(f.relancer(), Relance::Recreer, "la première de suite");
        // 60 s plus tard.
        f.noter(s(63));
        assert_eq!(f.relancer(), Relance::Recreer, "trop loin de la précédente");
        f.noter(s(64));
        assert_eq!(f.relancer(), Relance::Fermer);
        // Une horloge qui recule ne fait rien oublier.
        f.noter(s(1));
        assert_eq!(f.relancer(), Relance::Fermer);
    }

    /// C-143 : la ligne du journal, mot pour mot.
    #[test]
    fn phrase_d_une_fenetre_fautive() {
        assert_eq!(
            phrase_fenetre_fautive("Essai"),
            "Fenêtre « Essai » : son dessin a fait perdre les fenêtres deux fois de suite ; fermée."
        );
    }
}
