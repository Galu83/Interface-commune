//! Ouvrir et fermer le volet et le petit menu, en calcul pur : la décision d'un clic sur
//! l'icône d'après ce qui est ouvert, l'anti-rebond juste après une fermeture, la garde des
//! premiers instants, le clic en dehors qui ferme (C-28), et la mesure d'une ouverture pour le
//! journal. La bibliothèque (`interface_commune::fenetres`) reprend tout à ses chemins.

use std::time::Duration;

use super::temps::Horodatage;
use crate::placement::Limites;
use crate::theme::Surface;

/// Ce qui est ouvert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ouvert {
    /// Ni le volet, ni le petit menu, ni les Paramètres.
    #[default]
    Rien,
    /// Le volet (clic gauche) ou le petit menu (clic droit) est montré.
    Surface(Surface),
    /// La fenêtre des Paramètres.
    Parametres,
}

/// Ce que fait un clic sur l'icône (volet ou petit menu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionDuClic {
    /// Ouvrir la surface demandée (la précédente, s'il y en a une, laisse la place).
    Ouvrir,
    /// La surface demandée est déjà montrée : la fermer.
    Fermer,
    /// Ne rien faire (le clic vient de fermer la surface en lui prenant le focus).
    Ignorer,
}

/// La décision d'un clic sur l'icône pour `surface`, d'après ce qui est ouvert. Les Paramètres
/// ouverts ne bloquent pas le clic : il se comporte comme si rien n'était ouvert (le volet ou
/// le petit menu s'ouvre devant eux, qui restent ouverts derrière). `juste_fermee` : cette
/// surface vient de se fermer ([`juste_fermee`]).
pub fn decider_le_clic(ouvert: Ouvert, surface: Surface, juste_fermee: bool) -> DecisionDuClic {
    match ouvert {
        Ouvert::Surface(s) if s == surface => DecisionDuClic::Fermer,
        Ouvert::Surface(_) => DecisionDuClic::Ouvrir,
        // Le clic sur l'icône vient de la fermer (perte du focus) : ne pas la rouvrir.
        Ouvert::Rien | Ouvert::Parametres if juste_fermee => DecisionDuClic::Ignorer,
        Ouvert::Rien | Ouvert::Parametres => DecisionDuClic::Ouvrir,
    }
}

/// La décision d'un clic sur l'icône ([`decider_le_clic`]), corrigée par ce que Windows dit de
/// la fenêtre de la surface : `montree` vaut `Some(true)` si elle est visible et pas réduite,
/// `Some(false)` si elle est cachée ou réduite, `None` si aucune fenêtre n'est connue.
///
/// Une surface notée ouverte que Windows ne montre pas n'est pas « fermée » par le clic : seule
/// une image dessinée lit la demande de fermeture, et une fenêtre vue réduite n'en fait aucune
/// (eframe ne fait alors que sa logique). Avant, chaque clic suivant était pris pour un second
/// clic qui ferme, sans rien envoyer : le volet ne s'ouvrait plus jusqu'au redémarrage du
/// logiciel. La demande d'ouverture part donc, et la fenêtre la relance ou la rouvre
/// (`demandes::deja_montree`).
pub fn decider_le_clic_vu(
    ouvert: Ouvert,
    surface: Surface,
    juste_fermee: bool,
    montree: Option<bool>,
) -> DecisionDuClic {
    match decider_le_clic(ouvert, surface, juste_fermee) {
        DecisionDuClic::Fermer if montree == Some(false) => DecisionDuClic::Ouvrir,
        d @ (DecisionDuClic::Ouvrir | DecisionDuClic::Fermer | DecisionDuClic::Ignorer) => d,
    }
}

/// La ligne du journal d'un clic sur l'icône qui n'ouvre pas tout droit : `brute`, la décision
/// d'après ce qui est noté ouvert ([`decider_le_clic`]) ; `finale`, celle qui est suivie
/// ([`decider_le_clic_vu`]). Aucune ligne pour une ouverture ordinaire. Un clic qui ferme, ou
/// qui est ignoré, laisse ainsi toujours une trace.
pub fn phrase_du_clic(surface: Surface, brute: DecisionDuClic, finale: DecisionDuClic) -> Option<String> {
    let nom = super::demandes::nom_de(surface);
    match (brute, finale) {
        (DecisionDuClic::Fermer, DecisionDuClic::Fermer) => Some(format!(
            "Icône : clic sur {nom}, déjà montré : fermeture demandée."
        )),
        (DecisionDuClic::Ignorer, _) => Some(format!(
            "Icône : clic ignoré : {nom} vient de se fermer (moins de {} ms).",
            ANTI_REBOND.as_millis()
        )),
        (DecisionDuClic::Fermer, _) => Some(format!(
            "Icône : {nom} était noté ouvert, mais Windows ne le montre pas (caché ou réduit) : demande d'ouverture envoyée."
        )),
        (DecisionDuClic::Ouvrir, _) => None,
    }
}

/// Une mise en place (la fenêtre montrée encore invisible, qui prend son écran, sa taille et sa
/// place) plus longue que ce temps est abandonnée : la fenêtre est cachée, plus rien n'est noté
/// ouvert, et le clic suivant ouvre de nouveau. Elle dure d'ordinaire quelques millisecondes.
pub const MISE_EN_PLACE_MAX: Duration = Duration::from_secs(2);

/// Pendant une mise en place, la fenêtre se réveille au moins à ce pas pour la surveiller
/// ([`surveiller_la_mise_en_place`]), même sans image dessinée.
pub const PAS_DE_SURVEILLANCE: Duration = Duration::from_millis(250);

/// Ce que la surveillance d'une mise en place décide ([`surveiller_la_mise_en_place`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteDeLaMiseEnPlace {
    /// Elle avance : rien à faire.
    Continuer,
    /// La fenêtre est vue réduite : elle ne ferait plus aucune image, la mise en place resterait
    /// en route pour toujours. La marque est retirée, la fenêtre remontrée.
    Debloquer,
    /// Trop longue ([`MISE_EN_PLACE_MAX`]) : abandonnée, la fenêtre cachée.
    Abandonner,
}

/// La surveillance d'une mise en place, `depuis` la demande reçue ; `reduite` : sa fenêtre est
/// vue réduite (`IsIconic`, ce que lit eframe pour ne faire que la logique, sans image).
pub fn surveiller_la_mise_en_place(depuis: Duration, reduite: bool) -> SuiteDeLaMiseEnPlace {
    if depuis >= MISE_EN_PLACE_MAX {
        SuiteDeLaMiseEnPlace::Abandonner
    } else if reduite {
        SuiteDeLaMiseEnPlace::Debloquer
    } else {
        SuiteDeLaMiseEnPlace::Continuer
    }
}

/// La ligne du journal d'une mise en place débloquée : la fenêtre était vue réduite.
pub fn phrase_mise_en_place_debloquee(surface: Surface, images: u8, depuis: Duration) -> String {
    format!(
        "Volet : {} était vu réduit en pleine mise en place ({images} image(s), {} ms après la demande) : remontré.",
        super::demandes::nom_de(surface),
        depuis.as_millis()
    )
}

/// La ligne du journal d'une mise en place abandonnée ([`MISE_EN_PLACE_MAX`]) ; `reduite` et
/// `visible` : ce que Windows disait de sa fenêtre à ce moment.
pub fn phrase_mise_en_place_abandonnee(
    surface: Surface,
    images: u8,
    depuis: Duration,
    reduite: bool,
    visible: bool,
) -> String {
    format!(
        "Volet : ouverture abandonnée ({}, {images} image(s) de mise en place en {} ms ; fenêtre réduite : {}, visible : {}) : le prochain clic la refait.",
        super::demandes::nom_de(surface),
        depuis.as_millis(),
        oui_non(reduite),
        oui_non(visible)
    )
}

fn oui_non(b: bool) -> &'static str {
    if b { "oui" } else { "non" }
}

/// Après la fermeture du volet ou du petit menu, un clic sur l'icône ne le rouvre pas
/// pendant ce temps (ce clic est celui qui l'a fermé).
pub(crate) const ANTI_REBOND: Duration = Duration::from_millis(400);

/// `surface` s'est-elle fermée il y a moins d'`ANTI_REBOND` ? `fermee` : la dernière
/// fermeture (son instant et sa surface). Le clic sur l'icône qui l'a fermée en lui prenant le
/// focus ne doit pas la rouvrir aussitôt.
pub fn juste_fermee<T: Horodatage>(fermee: Option<(T, Surface)>, surface: Surface, maintenant: T) -> bool {
    fermee.is_some_and(|(t, s)| s == surface && maintenant.depuis_ou_zero(t) < ANTI_REBOND)
}

/// Une ouverture plus longue que ce temps est notée au journal, avec le détail.
pub const LENTE: Duration = Duration::from_millis(150);

/// Une image de l'animation d'ouverture plus longue que ce temps (l'échange des tampons a fait
/// attendre) est notée au journal.
pub const IMAGE_BLOQUEE: Duration = Duration::from_millis(100);

/// Les images dessinées pendant que la fenêtre du volet se prépare au repos, cachée, avant
/// d'être prête : egui y charge ses polices et ses textures, la première ouverture n'attend pas.
pub const IMAGES_DE_PREPARATION: u8 = 2;

/// Au plus tant d'images pour que la fenêtre prenne sa taille avant d'être montrée : au-delà,
/// elle est montrée quand même (Windows ou le pilote refusent la taille ; jamais d'attente sans
/// fin).
pub const IMAGES_DE_MISE_EN_PLACE_MAX: u8 = 8;

/// Si Windows n'a pas donné le focus à la fenêtre ouverte au bout de ce temps, il est redemandé.
pub const REDEMANDE_DU_FOCUS: Duration = Duration::from_millis(300);

/// Faut-il redemander le focus, `depuis` l'ouverture ? Une seule fois, plus de
/// [`REDEMANDE_DU_FOCUS`] après l'ouverture, si la fenêtre ne l'a jamais eu : sans focus, un
/// clic à côté ne la fermerait pas. `a_eu_le_focus` : elle l'a eu au moins une fois ;
/// `deja_redemande` : il a déjà été redemandé.
pub fn redemander_le_focus(a_eu_le_focus: bool, deja_redemande: bool, depuis: Duration) -> bool {
    !a_eu_le_focus && !deja_redemande && depuis > REDEMANDE_DU_FOCUS
}

/// Le volet ou le petit menu se ferme sans rien choisir : sur Échap, quand il perd le focus après
/// l'avoir eu (un clic ailleurs, une autre fenêtre passée devant), ou quand sa fermeture est
/// demandée (un autre clic sur l'icône). Échap ferme même pendant la garde des premiers instants
/// ([`Garde`], qui ne retient que les choix).
pub fn fermer_sans_choix(echap: bool, focus_perdu: bool, demandee: bool) -> bool {
    echap || focus_perdu || demandee
}

/// Le nom de la surface dans les lignes du journal.
pub fn nom_au_journal(surface: Surface) -> &'static str {
    match surface {
        Surface::Volet => "Volet",
        Surface::Menu => "Petit menu",
    }
}

/// Pendant ce temps après l'ouverture, clics et touches sont ignorés : un programme qui
/// ouvre le volet ou le petit menu ne peut pas cliquer une ligne dans la foulée, ni une
/// frappe destinée à une autre fenêtre choisir quelque chose.
pub const GARDE: Duration = Duration::from_millis(250);
/// La garde se lève au plus tard après ce temps.
pub const GARDE_MAX: Duration = Duration::from_secs(1);

/// La garde des premiers instants : ce qui est cliqué ou tapé pendant [`GARDE`] après
/// l'ouverture ne choisit rien. Elle se lève ensuite dès qu'aucun bouton ni aucune touche
/// n'est tenu : un appui commencé pendant la garde ne compte pas, même relâché après. Au bout
/// de [`GARDE_MAX`], elle se lève quoi qu'il arrive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Garde {
    levee: bool,
}

impl Garde {
    /// Les clics et les touches comptent-ils maintenant ?
    pub fn levee(&self) -> bool {
        self.levee
    }

    /// Ce qui est fait de `action` à cette image : rien tant que la garde n'est pas levée.
    /// `depuis` : le temps depuis l'ouverture ; `tenu` : un bouton ou une touche est enfoncé.
    pub fn filtrer<A>(&mut self, action: Option<A>, depuis: Duration, tenu: bool) -> Option<A> {
        let permise = if self.levee { action } else { None };
        if depuis >= GARDE_MAX || (depuis >= GARDE && !tenu) {
            self.levee = true;
        }
        permise
    }
}

/// Le point (pixels de l'écran) est-il en dehors de la fenêtre ? Le bord gauche et le bord
/// haut sont dedans, le bord droit et le bord bas dehors (comme Windows : [`Limites::contient`]).
pub(crate) fn est_dehors(point: [i32; 2], fenetre: Limites) -> bool {
    !fenetre.contient(point)
}

/// Un appui de bouton de souris (gauche, droit ou milieu) à `point`, `depuis` l'ouverture de
/// la fenêtre `fenetre`, doit-il la fermer ? Seulement un appui en dehors d'elle, et pas
/// pendant la [`GARDE`] des premiers instants. Un appui dedans ne ferme jamais : c'est la
/// fenêtre qui en fait ce qu'elle veut (choisir une ligne).
pub fn fermer_sur_appui(point: [i32; 2], fenetre: Limites, depuis: Duration) -> bool {
    depuis >= GARDE && est_dehors(point, fenetre)
}

/// Repère les nouveaux appuis de bouton de souris dans une suite de relevés (« un bouton est
/// enfoncé »), sans dépendre du focus : un appui est le passage de « aucun bouton » à « un
/// bouton ». Un bouton déjà tenu au premier relevé ne compte pas ; il faut d'abord le
/// relâcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appuis {
    tenu: bool,
}

impl Default for Appuis {
    fn default() -> Appuis {
        Appuis { tenu: true }
    }
}

impl Appuis {
    /// Ce relevé est-il un nouvel appui ?
    fn nouvel_appui(&mut self, tenu: bool) -> bool {
        let nouveau = tenu && !self.tenu;
        self.tenu = tenu;
        nouveau
    }

    /// Ce relevé, fait après une attente de `pas`, montre-t-il un nouvel appui ? `tenu` : un
    /// bouton est enfoncé en ce moment ; `appuye_depuis` : Windows dit qu'un bouton a été
    /// enfoncé depuis le relevé d'avant. Ce dernier ne compte qu'au [`PAS_DE_VEILLE_AU_CALME`],
    /// pour un appui commencé et fini entre deux relevés ; jamais au premier relevé d'une
    /// surveillance, où il peut parler d'un appui d'avant elle. Windows ne le garantit pas (un
    /// autre programme a pu le lire) : il ajoute un appui, il n'en retire jamais.
    pub fn releve(&mut self, tenu: bool, appuye_depuis: bool, pas: Duration) -> bool {
        let court = appuye_depuis && !tenu && !self.tenu && pas >= PAS_DE_VEILLE_AU_CALME;
        self.nouvel_appui(tenu) || court
    }
}

/// Le filet « clic en dehors » relit les boutons de la souris à ce pas tant qu'il se passe
/// quelque chose (un bouton tenu, la souris ou le clavier depuis moins de [`ACTIVITE`]) : un
/// clic dure bien plus longtemps.
pub const PAS_DE_VEILLE: Duration = Duration::from_millis(15);
/// Au calme (rien depuis [`ACTIVITE`]), le filet relit les boutons à ce pas : un volet laissé
/// ouvert ne réveille plus son fil 64 fois par seconde (C-132). Un appui plus court que ce pas
/// se voit par ce que Windows dit des boutons depuis le relevé d'avant ([`Appuis::releve`]).
pub const PAS_DE_VEILLE_AU_CALME: Duration = Duration::from_millis(100);
/// Sans souris ni clavier depuis ce temps, le filet passe au [`PAS_DE_VEILLE_AU_CALME`].
pub const ACTIVITE: Duration = Duration::from_secs(2);

/// Le pas du filet « clic en dehors » : un bouton est-il tenu (`tenu`), et le temps depuis la
/// dernière entrée de la souris ou du clavier vue par Windows (`depuis_l_entree`).
pub fn pas_de_veille(tenu: bool, depuis_l_entree: Duration) -> Duration {
    if tenu || depuis_l_entree < ACTIVITE {
        PAS_DE_VEILLE
    } else {
        PAS_DE_VEILLE_AU_CALME
    }
}

/// Le temps d'une ouverture, par étape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mesure {
    /// Du clic à la demande lue par le fil des fenêtres.
    pub attente: Duration,
    /// De la demande lue à la fenêtre montrée (taille, place, première image).
    pub mise_en_place: Duration,
    /// Les images dessinées pendant la mise en place.
    pub images: u8,
}

impl Mesure {
    pub(crate) fn total(&self) -> Duration {
        self.attente + self.mise_en_place
    }

    /// Faut-il la noter ? La première ouverture, et toute ouverture lente.
    pub fn a_noter(&self, premiere: bool) -> bool {
        premiere || self.total() > LENTE
    }

    /// La ligne du journal.
    pub fn phrase(&self, surface: Surface, premiere: bool) -> String {
        let quoi = nom_au_journal(surface);
        let pourquoi = if premiere {
            "première ouverture"
        } else {
            "ouverture lente"
        };
        format!(
            "{quoi} ouvert en {} ms ({pourquoi}) : {} ms pour arriver au fil des fenêtres, {} ms de mise en place ({} image(s)).",
            self.total().as_millis(),
            self.attente.as_millis(),
            self.mise_en_place.as_millis(),
            self.images
        )
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// C-132 : au calme, un appui commencé et fini entre deux relevés compte ; ni au pas rapide,
    /// ni au premier relevé (un appui d'avant la surveillance ne ferme rien), ni deux fois.
    #[test]
    fn un_appui_court_au_calme_compte() {
        let calme = PAS_DE_VEILLE_AU_CALME;
        let mut a = Appuis::default();
        assert!(
            !a.releve(false, true, Duration::ZERO),
            "appuyé avant la surveillance"
        );
        assert!(
            !a.releve(false, true, PAS_DE_VEILLE),
            "au pas rapide, l'état suffit"
        );
        assert!(!a.releve(false, false, calme), "rien");
        assert!(a.releve(false, true, calme), "un appui court");
        assert!(!a.releve(false, false, PAS_DE_VEILLE), "une seule fois");
        // Encore tenu au relevé : un appui, pas deux.
        assert!(a.releve(true, true, calme));
        assert!(!a.releve(true, false, PAS_DE_VEILLE));
        assert!(!a.releve(false, false, PAS_DE_VEILLE));
        // Le premier relevé n'en montre jamais un, même après une attente du calme.
        assert!(!Appuis::default().releve(false, true, calme));
        assert!(!Appuis::default().releve(true, true, calme));
        // Sans ce que dit Windows, un appui tenu compte comme avant.
        assert!(a.releve(true, false, calme));
    }

    /// C-132 : le filet relit la souris vite tant qu'il se passe quelque chose, lentement au
    /// calme ; un bouton tenu le garde au pas rapide.
    #[test]
    fn la_souris_est_relue_lentement_au_calme() {
        let juste_avant = ACTIVITE - Duration::from_millis(1);
        assert_eq!(pas_de_veille(false, Duration::ZERO), PAS_DE_VEILLE);
        assert_eq!(pas_de_veille(false, juste_avant), PAS_DE_VEILLE);
        assert_eq!(
            pas_de_veille(true, Duration::from_secs(600)),
            PAS_DE_VEILLE,
            "un bouton tenu"
        );
        assert_eq!(pas_de_veille(false, ACTIVITE), PAS_DE_VEILLE_AU_CALME, "au calme");
        assert_eq!(
            pas_de_veille(false, Duration::from_secs(600)),
            PAS_DE_VEILLE_AU_CALME
        );
        assert!(PAS_DE_VEILLE_AU_CALME > PAS_DE_VEILLE);
    }

    /// Chacune des trois raisons ferme seule ; sans aucune, rien ne se ferme.
    #[test]
    fn fermer_sans_choix_pour_chaque_raison() {
        assert!(!fermer_sans_choix(false, false, false));
        assert!(fermer_sans_choix(true, false, false), "Échap");
        assert!(fermer_sans_choix(false, true, false), "focus perdu");
        assert!(fermer_sans_choix(false, false, true), "demandée");
    }

    /// Le filet « clic en dehors » : un appui dedans ne ferme jamais, un appui dehors ferme
    /// (même sur les Paramètres, ou sur la barre où est l'icône), sauf pendant la garde des
    /// premiers instants.
    #[test]
    fn clic_dedans_ou_dehors() {
        let f = Limites::du_rect([100, 200, 400, 500]);
        // Dedans : bords gauche et haut compris, coin droit-bas exclu.
        for p in [[100, 200], [250, 350], [399, 499], [100, 499], [399, 200]] {
            assert!(!est_dehors(p, f), "{p:?}");
            assert!(!fermer_sur_appui(p, f, Duration::from_secs(5)), "{p:?}");
        }
        // Dehors, de tous les côtés.
        for p in [
            [99, 300],
            [400, 300],
            [250, 199],
            [250, 500],
            [0, 0],
            [-50, 300],
            [1000, 900],
        ] {
            assert!(est_dehors(p, f), "{p:?}");
            assert!(fermer_sur_appui(p, f, GARDE), "{p:?}");
        }
        // Garde : un appui dehors dans les premiers instants ne ferme rien.
        assert!(!fermer_sur_appui([0, 0], f, Duration::ZERO));
        assert!(!fermer_sur_appui([0, 0], f, GARDE - Duration::from_millis(1)));
        // Un appui dedans ne ferme jamais, garde levée ou non.
        assert!(!fermer_sur_appui([250, 350], f, Duration::ZERO));
    }

    /// Les appuis se repèrent au passage « aucun bouton » → « un bouton » ; un bouton déjà
    /// tenu à l'ouverture ne ferme rien tant qu'il n'est pas relâché.
    #[test]
    fn appuis_de_souris() {
        let mut a = Appuis::default();
        assert!(!a.nouvel_appui(true), "déjà tenu à l'ouverture");
        assert!(!a.nouvel_appui(true));
        assert!(!a.nouvel_appui(false));
        assert!(a.nouvel_appui(true), "nouvel appui");
        assert!(!a.nouvel_appui(true), "toujours tenu : pas un deuxième appui");
        assert!(!a.nouvel_appui(false));
        assert!(a.nouvel_appui(true), "un autre appui");

        let mut b = Appuis::default();
        assert!(!b.nouvel_appui(false), "rien de tenu à l'ouverture");
        assert!(b.nouvel_appui(true));
    }

    /// Avec les Paramètres ouverts, un clic sur l'icône ouvre le volet (clic gauche) ou le
    /// petit menu (clic droit), comme quand rien n'est ouvert ; le cas « juste fermée » reste
    /// respecté ; un clic sur la surface déjà montrée la ferme ; l'autre surface la remplace.
    #[test]
    fn clic_avec_les_parametres_ouverts() {
        for surface in [Surface::Volet, Surface::Menu] {
            let autre = if surface == Surface::Volet {
                Surface::Menu
            } else {
                Surface::Volet
            };
            // Rien d'ouvert, ou seulement les Paramètres : même décision.
            for ouvert in [Ouvert::Rien, Ouvert::Parametres] {
                assert_eq!(decider_le_clic(ouvert, surface, false), DecisionDuClic::Ouvrir);
                assert_eq!(decider_le_clic(ouvert, surface, true), DecisionDuClic::Ignorer);
            }
            assert_eq!(
                decider_le_clic(Ouvert::Surface(surface), surface, false),
                DecisionDuClic::Fermer
            );
            assert_eq!(
                decider_le_clic(Ouvert::Surface(autre), surface, false),
                DecisionDuClic::Ouvrir
            );
        }
    }

    /// Régression (volet qui ne s'ouvrait plus) : la surface notée ouverte, mais que Windows ne
    /// montre pas (cachée ou réduite), n'est plus « fermée » par le clic : la demande d'ouverture
    /// part. Montrée pour Windows, ou sans fenêtre connue, le clic la ferme comme avant ; les
    /// autres décisions ne changent jamais.
    #[test]
    fn un_clic_sur_une_surface_que_windows_ne_montre_pas_l_ouvre() {
        for surface in [Surface::Volet, Surface::Menu] {
            let notee = Ouvert::Surface(surface);
            assert_eq!(
                decider_le_clic_vu(notee, surface, false, Some(false)),
                DecisionDuClic::Ouvrir,
                "{surface:?} cachée ou réduite"
            );
            assert_eq!(
                decider_le_clic_vu(notee, surface, true, Some(false)),
                DecisionDuClic::Ouvrir
            );
            for montree in [Some(true), None] {
                assert_eq!(
                    decider_le_clic_vu(notee, surface, false, montree),
                    DecisionDuClic::Fermer,
                    "{surface:?} {montree:?}"
                );
            }
            for ouvert in [Ouvert::Rien, Ouvert::Parametres] {
                for juste in [false, true] {
                    for montree in [Some(true), Some(false), None] {
                        assert_eq!(
                            decider_le_clic_vu(ouvert, surface, juste, montree),
                            decider_le_clic(ouvert, surface, juste)
                        );
                    }
                }
            }
        }
    }

    /// Un clic qui ferme, qui est ignoré, ou qui rouvre une surface que Windows ne montre pas,
    /// laisse une ligne au journal ; une ouverture ordinaire, aucune.
    #[test]
    fn les_clics_qui_n_ouvrent_pas_tout_droit_sont_notes() {
        use DecisionDuClic::{Fermer, Ignorer, Ouvrir};
        let ferme = phrase_du_clic(Surface::Volet, Fermer, Fermer).expect("fermer");
        assert!(
            ferme.contains("le volet") && ferme.contains("fermeture demandée"),
            "{ferme}"
        );
        let ignore = phrase_du_clic(Surface::Menu, Ignorer, Ignorer).expect("ignorer");
        assert!(
            ignore.contains("le petit menu") && ignore.contains("400 ms"),
            "{ignore}"
        );
        let rouvre = phrase_du_clic(Surface::Volet, Fermer, Ouvrir).expect("rouvrir");
        assert!(rouvre.contains("demande d'ouverture envoyée"), "{rouvre}");
        assert_eq!(phrase_du_clic(Surface::Volet, Ouvrir, Ouvrir), None);
    }

    /// Une mise en place qui avance continue ; vue réduite, elle est débloquée ; à 2 s, réduite ou
    /// non, elle est abandonnée.
    #[test]
    fn une_mise_en_place_restee_en_route_est_debloquee_puis_abandonnee() {
        let ms = Duration::from_millis;
        assert_eq!(
            surveiller_la_mise_en_place(ms(5), false),
            SuiteDeLaMiseEnPlace::Continuer
        );
        assert_eq!(
            surveiller_la_mise_en_place(ms(5), true),
            SuiteDeLaMiseEnPlace::Debloquer
        );
        let juste_avant = MISE_EN_PLACE_MAX - ms(1);
        assert_eq!(
            surveiller_la_mise_en_place(juste_avant, false),
            SuiteDeLaMiseEnPlace::Continuer
        );
        assert_eq!(
            surveiller_la_mise_en_place(juste_avant, true),
            SuiteDeLaMiseEnPlace::Debloquer
        );
        for reduite in [false, true] {
            assert_eq!(
                surveiller_la_mise_en_place(MISE_EN_PLACE_MAX, reduite),
                SuiteDeLaMiseEnPlace::Abandonner
            );
        }
        assert_eq!(MISE_EN_PLACE_MAX, Duration::from_secs(2));
        assert!(PAS_DE_SURVEILLANCE < MISE_EN_PLACE_MAX);
        let p = phrase_mise_en_place_debloquee(Surface::Volet, 1, ms(40));
        assert!(
            p.contains("le volet") && p.contains("40 ms") && p.contains("remontré"),
            "{p}"
        );
        let p = phrase_mise_en_place_abandonnee(Surface::Menu, 0, ms(2_000), true, false);
        assert!(p.contains("le petit menu") && p.contains("2000 ms"), "{p}");
        assert!(p.contains("réduite : oui") && p.contains("visible : non"), "{p}");
    }

    /// Le journal note la première ouverture et toute ouverture de plus de 150 ms, avec le
    /// détail ; pas les autres.
    #[test]
    fn temps_d_ouverture_au_journal() {
        let rapide = Mesure {
            attente: Duration::from_millis(3),
            mise_en_place: Duration::from_millis(30),
            images: 2,
        };
        assert!(rapide.a_noter(true));
        assert!(!rapide.a_noter(false));
        let lente = Mesure {
            mise_en_place: Duration::from_millis(200),
            ..rapide
        };
        assert!(lente.a_noter(false));
        // 150 ms pile n'est pas lent ; une de plus, si.
        let pile = Mesure {
            attente: Duration::from_millis(50),
            mise_en_place: Duration::from_millis(100),
            images: 1,
        };
        assert!(!pile.a_noter(false));
        let une_de_plus = Mesure {
            mise_en_place: Duration::from_millis(101),
            ..pile
        };
        assert!(une_de_plus.a_noter(false));
        let phrase = lente.phrase(Surface::Volet, false);
        assert!(phrase.contains("203 ms"), "{phrase}");
        assert!(phrase.contains("200 ms de mise en place"), "{phrase}");
        assert!(
            rapide
                .phrase(Surface::Menu, true)
                .starts_with("Petit menu ouvert")
        );
    }

    /// Le focus est redemandé une seule fois, et seulement passé le délai, à une fenêtre qui ne
    /// l'a jamais eu.
    #[test]
    fn focus_redemande_une_fois() {
        let apres = REDEMANDE_DU_FOCUS + Duration::from_millis(1);
        assert!(redemander_le_focus(false, false, apres));
        assert!(
            !redemander_le_focus(false, false, REDEMANDE_DU_FOCUS),
            "pas avant le délai"
        );
        assert!(!redemander_le_focus(false, false, Duration::ZERO));
        assert!(!redemander_le_focus(true, false, apres), "elle l'a eu");
        assert!(!redemander_le_focus(false, true, apres), "déjà redemandé");
    }

    /// Les noms des surfaces au journal.
    #[test]
    fn noms_au_journal() {
        assert_eq!(nom_au_journal(Surface::Volet), "Volet");
        assert_eq!(nom_au_journal(Surface::Menu), "Petit menu");
    }

    /// Rien n'est choisi pendant les premiers instants, ni par un appui commencé pendant la
    /// garde et relâché après ; ensuite, tout marche normalement.
    #[test]
    fn garde_des_premiers_instants() {
        let mut g = Garde::default();
        let ms = Duration::from_millis;
        assert_eq!(g.filtrer(Some(1), ms(10), false), None);
        assert_eq!(g.filtrer(None::<i32>, ms(300), true), None);
        assert!(!g.levee());
        assert_eq!(g.filtrer(Some(2), ms(320), false), None);
        assert!(g.levee());
        assert_eq!(g.filtrer(Some(3), ms(400), false), Some(3));
        let mut g = Garde::default();
        assert_eq!(g.filtrer(None::<i32>, ms(900), true), None);
        assert!(!g.levee());
        assert_eq!(g.filtrer(None::<i32>, GARDE_MAX, true), None);
        assert!(g.levee());
    }

    /// Un clic sur l'icône juste après la fermeture de cette même surface ne la rouvre pas ;
    /// passé l'anti-rebond, ou pour l'autre surface, si.
    #[test]
    fn juste_fermee_par_le_clic() {
        let t = Duration::from_secs(1_000);
        let ms = |n| t + Duration::from_millis(n);
        let fermee = Some((t, Surface::Volet));
        assert!(!juste_fermee(None, Surface::Volet, t));
        assert!(juste_fermee(fermee, Surface::Volet, t));
        assert!(juste_fermee(fermee, Surface::Volet, ms(399)));
        assert!(!juste_fermee(fermee, Surface::Volet, ms(400)));
        assert!(!juste_fermee(fermee, Surface::Menu, ms(10)));
        // Une horloge qui recule compte comme « tout de suite » (comme `Instant::elapsed`).
        assert!(juste_fermee(Some((ms(50), Surface::Menu)), Surface::Menu, t));
    }
}
