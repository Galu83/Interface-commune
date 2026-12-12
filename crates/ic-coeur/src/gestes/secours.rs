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
/// au-delà, il se ferme sans l'attendre ([`attente_de_la_fin`]).
pub const ATTENTE_FERMETURE: Duration = Duration::from_secs(5);
/// Pendant cette attente, le temps entre deux regards sur le fil des fenêtres.
pub const REGARD_SUR_LA_FIN: Duration = Duration::from_millis(10);
/// Le message d'une panique, au journal, ne garde que ce nombre de signes.
pub const PANIQUE_SIGNES: usize = 300;

/// Le message d'une panique tel que le journal le garde : ses [`PANIQUE_SIGNES`] premiers signes,
/// sur une seule ligne (chaque retour à la ligne devient une espace).
pub fn message_de_panique(message: &str) -> String {
    message
        .chars()
        .take(PANIQUE_SIGNES)
        .map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c })
        .collect()
}

/// Où en est la fermeture du logiciel, qui attend la fin du fil des fenêtres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttenteDeLaFin {
    /// Le fil a fini : le reprendre.
    Finie,
    /// Il n'a pas fini : regarder de nouveau dans ce temps.
    Attendre(Duration),
    /// L'attente bornée est passée : le logiciel se ferme sans lui (C-12).
    PartirSansLui,
}

/// La décision de la fermeture, `ecoule` après lui avoir demandé de finir, selon que le fil des
/// fenêtres est `fini` ; `borne` : l'attente la plus longue ([`ATTENTE_FERMETURE`]). Un fil fini
/// est repris ; sinon on regarde de nouveau ([`REGARD_SUR_LA_FIN`], sans dépasser la borne) ;
/// la borne atteinte, on part sans lui : une fenêtre qui ne répond plus ne retient jamais la
/// fermeture.
pub fn attente_de_la_fin(fini: bool, ecoule: Duration, borne: Duration) -> AttenteDeLaFin {
    if fini {
        return AttenteDeLaFin::Finie;
    }
    match borne.checked_sub(ecoule).filter(|reste| !reste.is_zero()) {
        Some(reste) => AttenteDeLaFin::Attendre(reste.min(REGARD_SUR_LA_FIN)),
        None => AttenteDeLaFin::PartirSansLui,
    }
}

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
/// **La seule copie de la règle de reprise** : la boucle de la bibliothèque
/// (`boucle_des_fenetres`) et la supervision d'une boucle du logiciel
/// (`superviser_les_fenetres`) l'appellent toutes deux, et n'en font que ce qu'elle rend.
/// Changer la règle, c'est changer cette fonction (et, si les mots changent, la phrase
/// d'[`EvenementPerte::phrase_de`]) ; l'essai `bords::fenetres::essais::reprise` le vérifie pour les deux.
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

/// Ce qui a été perdu, pour la ligne du journal ([`EvenementPerte::phrase_de`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perdues {
    /// Les fenêtres d'un logiciel qui tient sa propre boucle (`superviser_les_fenetres`).
    Fenetres,
    /// La fenêtre du volet et du petit menu, seule perdue dans la boucle de la bibliothèque
    /// (`boucle_des_fenetres`).
    FenetreDuVolet,
}

impl EvenementPerte {
    /// La ligne du journal d'un logiciel qui tient sa propre boucle (avec la cause, pour une
    /// panique) : [`EvenementPerte::phrase_de`] pour [`Perdues::Fenetres`].
    pub fn phrase(&self) -> String {
        self.phrase_de(Perdues::Fenetres, None)
    }

    /// La ligne du journal de la boucle de la bibliothèque, qui ne perd que sa fenêtre du
    /// volet et du petit menu : [`EvenementPerte::phrase_de`] pour [`Perdues::FenetreDuVolet`].
    pub fn phrase_du_volet(&self, refait: Option<&str>) -> String {
        self.phrase_de(Perdues::FenetreDuVolet, refait)
    }

    /// **La seule phrase** d'une perte, accordée à ce qui est perdu : ce qui s'est passé (avec
    /// la cause), puis la suite. `refait` : le clic refait par la fenêtre recréée tout de suite
    /// (« le volet », « le petit menu »…), s'il y en a un. Un échec passager est toujours repris
    /// au clic suivant ([`decider_la_reprise`]) : sa phrase ne dépend pas de la reprise.
    pub fn phrase_de(&self, quoi: Perdues, refait: Option<&str>) -> String {
        // Le sujet, et l'accord des participes (perdue, perdues…) et d'« impossible ».
        let (sujet, accord, pluriel) = match quoi {
            Perdues::Fenetres => ("Fenêtres", "es", "s"),
            Perdues::FenetreDuVolet => ("Fenêtre du volet et du petit menu", "e", ""),
        };
        let (ce_qui_arrive, suite) = match &self.perte {
            Perte::Echec(e) => (
                format!("impossible{pluriel} à recréer ({e})"),
                format!("{MENU_POUR_CE_CLIC}, nouvel essai au clic suivant"),
            ),
            Perte::Panique(cause) => (
                format!("perdu{accord} ({cause})"),
                self.recreation(accord, refait),
            ),
            Perte::Fermee => (
                format!("fermé{accord} par Windows"),
                self.recreation(accord, refait),
            ),
        };
        format!("{sujet} {ce_qui_arrive} : {suite}.")
    }

    /// La suite d'une panique ou d'une fermeture : recréée tout de suite (avec le clic refait),
    /// ou, en rafale, le menu de secours et recréée au clic suivant.
    fn recreation(&self, accord: &str, refait: Option<&str>) -> String {
        match self.reprise {
            Reprise::Maintenant => {
                let refait = refait
                    .map(|clic| format!(" ; {clic} demandé est rouvert"))
                    .unwrap_or_default();
                format!("recréé{accord}{refait}")
            }
            Reprise::AuClicSuivant => format!(
                "{} fois en {} s ; {MENU_POUR_CE_CLIC}, recréé{accord} au clic suivant",
                self.nombre,
                RAFALE.as_secs()
            ),
        }
    }
}

/// Ce que reçoit le clic en cours quand les fenêtres ne sont pas recréées tout de suite.
const MENU_POUR_CE_CLIC: &str = "menu de secours pour ce clic";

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

    /// Le message d'une panique est coupé à [`PANIQUE_SIGNES`] signes (pas octets), sur une seule
    /// ligne ; un message court reste entier.
    #[test]
    fn le_message_d_une_panique_est_coupe_et_sur_une_ligne() {
        assert_eq!(message_de_panique("court"), "court");
        assert_eq!(message_de_panique("a\r\nb\nc"), "a  b c");
        let long = "é".repeat(PANIQUE_SIGNES + 5);
        let coupe = message_de_panique(&long);
        assert_eq!(coupe.chars().count(), PANIQUE_SIGNES);
        assert_eq!(coupe, "é".repeat(PANIQUE_SIGNES));
    }

    /// La fermeture d'un logiciel dont le fil des fenêtres ne finit jamais, à l'horloge
    /// imitée : elle attend, en regards courts, puis part sans lui une fois l'attente bornée
    /// atteinte, jamais plus tard que 5 s (C-12).
    #[test]
    fn la_fermeture_n_attend_pas_plus_de_5_s() {
        let mut ecoule = Duration::ZERO;
        let mut regards = 0;
        loop {
            match attente_de_la_fin(false, ecoule, ATTENTE_FERMETURE) {
                AttenteDeLaFin::Attendre(d) => {
                    assert!(!d.is_zero() && d <= REGARD_SUR_LA_FIN, "{d:?}");
                    ecoule += d;
                    regards += 1;
                }
                AttenteDeLaFin::PartirSansLui => break,
                AttenteDeLaFin::Finie => unreachable!("le fil ne finit jamais"),
            }
            assert!(
                ecoule <= ATTENTE_FERMETURE,
                "attente au-delà de la borne : {ecoule:?}"
            );
        }
        assert_eq!(ecoule, ATTENTE_FERMETURE, "il a attendu jusqu'à la borne");
        assert!(ecoule <= Duration::from_secs(5), "C-12 : au plus 5 s");
        assert!(regards > 1, "regardé plusieurs fois avant de partir");
        // Au-delà de la borne (un regard tardif), il part aussi.
        let tard = ATTENTE_FERMETURE + Duration::from_secs(1);
        assert_eq!(
            attente_de_la_fin(false, tard, ATTENTE_FERMETURE),
            AttenteDeLaFin::PartirSansLui
        );
    }

    /// Un fil qui finit avant la borne est repris, même au dernier moment ; sans attente
    /// permise (une borne nulle), on part tout de suite ; le dernier regard ne dépasse pas la
    /// borne.
    #[test]
    fn la_fermeture_reprend_un_fil_fini() {
        let presque = ATTENTE_FERMETURE - Duration::from_millis(1);
        assert_eq!(
            attente_de_la_fin(true, presque, ATTENTE_FERMETURE),
            AttenteDeLaFin::Finie
        );
        assert_eq!(
            attente_de_la_fin(true, Duration::ZERO, Duration::ZERO),
            AttenteDeLaFin::Finie
        );
        assert_eq!(
            attente_de_la_fin(false, Duration::ZERO, Duration::ZERO),
            AttenteDeLaFin::PartirSansLui
        );
        assert_eq!(
            attente_de_la_fin(false, presque, ATTENTE_FERMETURE),
            AttenteDeLaFin::Attendre(Duration::from_millis(1))
        );
        assert_eq!(
            attente_de_la_fin(false, Duration::ZERO, ATTENTE_FERMETURE),
            AttenteDeLaFin::Attendre(REGARD_SUR_LA_FIN)
        );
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
            "Fenêtres fermées par Windows : 4 fois en 60 s ; menu de secours pour ce clic, recréées au clic suivant."
        );
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::AuClicSuivant).phrase(),
            "Fenêtres impossibles à recréer (x) : menu de secours pour ce clic, nouvel essai au clic suivant."
        );
        // Un échec est toujours repris au clic suivant : sa phrase ne dépend pas de la reprise.
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::Maintenant).phrase(),
            e(Perte::Echec("x".into()), 0, Reprise::AuClicSuivant).phrase()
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
            "Fenêtre du volet et du petit menu fermée par Windows : 5 fois en 60 s ; menu de secours pour ce clic, recréée au clic suivant."
        );
        assert_eq!(
            e(Perte::Echec("x".into()), 0, Reprise::AuClicSuivant).phrase_du_volet(Some("le volet")),
            "Fenêtre du volet et du petit menu impossible à recréer (x) : menu de secours pour ce clic, nouvel essai au clic suivant."
        );
        // Les deux lignes sont la même phrase, accordée à ce qui est perdu.
        let fermee = e(Perte::Fermee, 1, Reprise::Maintenant);
        assert_eq!(fermee.phrase(), fermee.phrase_de(Perdues::Fenetres, None));
        assert_eq!(
            fermee.phrase_du_volet(Some("le volet")),
            fermee.phrase_de(Perdues::FenetreDuVolet, Some("le volet"))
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
