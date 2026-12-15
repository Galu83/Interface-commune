//! C-131 : une autre fenêtre ouverte puis fermée sans cesse (une fenêtre vide, puis les
//! Paramètres) ne crée plus une fenêtre de Windows à chaque fois : la fenêtre fermée est gardée
//! cachée et reprise.
//!
//! Le défaut (vu dans un logiciel, 100 à 150 ouvertures de chaque sorte) : environ 85 Ko de mémoire
//! privée perdus à chaque ouverture-fermeture, jamais rendus. Mesuré ici avant la correction,
//! sur 150 ouvertures : +187 Ko par ouverture sans fin pour la fenêtre vide (150 fenêtres de
//! Windows créées), +185 Ko sur 100 ouvertures des Paramètres ; hors des tas de Windows et de Rust (le
//! tas de Rust ne bouge pas, les objets USER et GDI non plus) : c'est le pilote OpenGL qui garde
//! de la mémoire à chaque fenêtre d'eframe créée puis détruite.
//!
//! La mesure gardée ici est la plus directe et la plus stable : **une seule fenêtre de Windows**
//! pour 50 ouvertures de la fenêtre vide après 10 de mise en route, et une seule pour 20
//! ouvertures des Paramètres (avant : une nouvelle à chaque ouverture) ; d'une autre forme, une
//! fenêtre neuve, l'ancienne détruite ; jamais plus de `GARAGE_MAX` fenêtres gardées. La mémoire
//! privée est écrite pour information (`--nocapture`) : elle monte encore pendant une mise en
//! route du pilote (quelques dizaines d'ouvertures), puis reste plate. La pente après cette mise
//! en route, sous 20 Ko par ouverture, est vérifiée par l'essai long
//! `tests/fuite_autres_fenetres_endurance.rs`.
//!
//! Puis les fenêtres rouvertes pendant qu'elles se ferment (C-133, C-134) : par le logiciel, par
//! leur croix, par leur poignée.
//!
//! Un seul essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]

mod fuite;

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use fuite::{Boucle, cliquer_la_croix, fenetre_de_titre, ouverture_vide};
use interface_commune::autres_fenetres::{AutresFenetres, Cadre, Contenu, GARAGE_MAX, Ouverture};
use interface_commune::place::Place;
use interface_commune::textes::FRANCAIS;
use interface_commune::toutes_faites::{FenetreLecture, Lecture, Simple, ouvrir_lecture, ouvrir_simple};
use interface_commune::{Textes, systeme};

/// C-133 : un contenu qui rouvre sa propre clé pendant qu'on le ferme (avant que sa fenêtre de
/// Windows soit gardée), puis la fenêtre rouverte : ses images et sa fenêtre de Windows.
struct Rouvre {
    autres: AutresFenetres,
    suite: Option<Ouverture>,
    vu: Vu,
}

/// Ce que l'essai voit de la fenêtre rouverte.
#[derive(Clone, Default)]
struct Vu {
    images: Arc<AtomicU32>,
    hwnd: Arc<AtomicIsize>,
    rouverte: Arc<AtomicBool>,
}

impl Vu {
    /// Attend que la fenêtre en cours soit dessinée ; rend sa fenêtre de Windows.
    fn dessinee(&self, boucle: &Boucle) -> isize {
        boucle.attendre("« rouvre » dessinée", || {
            self.images.load(Ordering::Acquire) >= 4
        });
        self.hwnd.load(Ordering::Acquire)
    }
}

impl Contenu for Rouvre {
    fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if let Some(h) = cadre.hwnd {
            self.vu.hwnd.store(h, Ordering::Release);
            self.vu.images.fetch_add(1, Ordering::AcqRel);
        }
    }

    fn peut_fermer(&mut self, _: bool) -> bool {
        if let Some(o) = self.suite.take() {
            self.vu.images.store(0, Ordering::Release);
            self.vu.hwnd.store(0, Ordering::Release);
            self.vu.rouverte.store(true, Ordering::Release);
            let contenu = Rouvre {
                autres: self.autres.clone(),
                suite: None,
                vu: self.vu.clone(),
            };
            self.autres.ouvrir("rouvre", o, contenu);
        }
        true
    }
}

/// Rouvre la fenêtre pendant qu'on la ferme (par le logiciel, ou par sa croix), avec `suite` ; rend
/// les deux fenêtres de Windows.
fn rouvrir_pendant_la_fermeture(boucle: &Boucle, suite: Ouverture, croix: bool) -> (isize, isize) {
    let vu = Vu::default();
    let contenu = Rouvre {
        autres: boucle.autres().clone(),
        suite: Some(suite),
        vu: vu.clone(),
    };
    boucle.autres().ouvrir("rouvre", ouverture_vide(), contenu);
    let avant = vu.dessinee(boucle);
    if croix {
        cliquer_la_croix(avant);
    } else {
        boucle.autres().fermer("rouvre");
    }
    boucle.attendre("la fermeture demandée au contenu", || {
        vu.rouverte.load(Ordering::Acquire)
    });
    let apres = vu.dessinee(boucle);
    boucle.fermer("rouvre");
    (avant, apres)
}

/// Un contenu qui ferme sa fenêtre dès sa première image et rouvre aussitôt la même clé.
struct Eclair {
    autres: AutresFenetres,
    avant: Arc<AtomicIsize>,
    apres: Vu,
}

impl Contenu for Eclair {
    fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        self.avant
            .store(cadre.hwnd.unwrap_or_default(), Ordering::Release);
        cadre.fermer();
    }

    fn fermee(&mut self, _: Option<Place>) {
        let contenu = Rouvre {
            autres: self.autres.clone(),
            suite: None,
            vu: self.apres.clone(),
        };
        self.autres.ouvrir("eclair", ouverture_vide(), contenu);
    }
}

/// C-131 : fermée dès sa première image, puis rouverte : la même fenêtre de Windows, qui n'est pas
/// réduite (elle s'ouvrirait en icône, et ne serait plus gardée).
fn fermee_des_sa_premiere_image(boucle: &Boucle) {
    let (avant, apres) = (Arc::<AtomicIsize>::default(), Vu::default());
    let contenu = Eclair {
        autres: boucle.autres().clone(),
        avant: avant.clone(),
        apres: apres.clone(),
    };
    boucle.autres().ouvrir("eclair", ouverture_vide(), contenu);
    let rouverte = apres.dessinee(boucle);
    let avant = avant.load(Ordering::Acquire);
    assert!(
        avant != 0 && avant == rouverte,
        "fermée à sa première image : {avant} puis {rouverte}"
    );
    assert!(!systeme::vue_reduite(rouverte), "rouverte réduite");
    boucle.fermer("eclair");
    assert_eq!(
        boucle.ouvrir_vide("eclair", ouverture_vide()),
        rouverte,
        "pas gardée"
    );
    boucle.fermer("eclair");
}

/// La fenêtre de Windows de ce titre, une fois là.
fn fenetre_vue(boucle: &Boucle, titre: &str) -> Option<isize> {
    boucle.attendre(&format!("la fenêtre « {titre} »"), || {
        fenetre_de_titre(titre).is_some()
    });
    fenetre_de_titre(titre)
}

/// C-134 : une fenêtre toute faite fermée par sa poignée puis rouverte aussitôt, sous un autre titre
/// pour la reconnaître ; rend les deux fenêtres de Windows.
fn remplacer_une_fenetre_simple(boucle: &Boucle) -> (Option<isize>, Option<isize>) {
    let ouvrir = |titre: &str| {
        let textes: &Textes = &FRANCAIS;
        let simple = Simple {
            titre: titre.into(),
            ..Simple::default()
        };
        let ouverture = Ouverture::new(titre, [0.0, 0.0])
            .sans_focus()
            .hors_barre_des_taches();
        ouvrir_simple(boucle.autres(), "simple", ouverture, textes, simple, |_| {})
    };
    let une = ouvrir("Essai : simple, avant");
    let avant = fenetre_vue(boucle, "Essai : simple, avant");
    if let Some(p) = &une {
        p.fermer();
    }
    let deux = ouvrir("Essai : simple, après");
    let apres = fenetre_vue(boucle, "Essai : simple, après");
    assert!(une.is_some_and(|p| !p.ouverte()), "fermée par sa poignée");
    assert!(
        deux.as_ref().is_some_and(|p| p.ouverte()),
        "rouverte tout de suite"
    );
    if let Some(p) = deux {
        p.fermer();
    }
    (avant, apres)
}

/// Une fenêtre de lecture d'essai : `image` est appelée à chaque image, `fermee` à sa fermeture.
fn lecture(
    autres: &AutresFenetres,
    titre: &str,
    mut image: impl FnMut() + Send + 'static,
    mut fermee: impl FnMut() + Send + 'static,
) -> Option<FenetreLecture> {
    ouvrir_lecture(
        autres,
        "lecture",
        Ouverture::new(titre, [320.0, 160.0])
            .sans_focus()
            .hors_barre_des_taches(),
        Lecture::de("Un texte inventé."),
        Some(Box::new(move |_: &mut egui::Ui, _: &_| image())),
        move |_| fermee(),
    )
}

/// La poignée d'une fenêtre de lecture, posée par un fil et prise par l'autre.
type PoigneeLecture = Arc<Mutex<Option<FenetreLecture>>>;

fn poser(p: &PoigneeLecture, f: Option<FenetreLecture>) {
    if let Ok(mut p) = p.lock() {
        *p = f;
    }
}

fn fermer(p: &PoigneeLecture) {
    let prise = p.lock().ok().and_then(|mut p| p.take());
    if let Some(f) = prise {
        f.fermer();
    }
}

/// C-134 : deux remplacements à une image d'écart. Pendant son dessin, la première est remplacée
/// par une deuxième ; à la fermeture de la première (sa fenêtre de Windows vient d'être gardée), la
/// deuxième, jamais dessinée, est remplacée par une troisième, qui reprend cette fenêtre. Rend
/// les fenêtres de Windows de la première et de la troisième.
fn deux_remplacements(boucle: &Boucle) -> (Option<isize>, Option<isize>) {
    let (avant, apres) = ("Essai : lecture, avant", "Essai : lecture, après");
    let (une, deux) = (PoigneeLecture::default(), PoigneeLecture::default());
    let images = Arc::<AtomicU32>::default();
    let remplacer = Arc::<AtomicBool>::default();
    let dessin = {
        let autres = boucle.autres().clone();
        let (une, deux, remplacer) = (une.clone(), deux.clone(), remplacer.clone());
        move || {
            if remplacer.swap(false, Ordering::AcqRel) {
                fermer(&une);
                let d = lecture(&autres, "Essai : lecture, jamais dessinée", || {}, || {});
                poser(&deux, d);
            }
        }
    };
    let fermeture = {
        let (autres, images) = (boucle.autres().clone(), images.clone());
        move || {
            fermer(&deux);
            let images = images.clone();
            let compter = move || {
                images.fetch_add(1, Ordering::AcqRel);
            };
            let _ = lecture(&autres, apres, compter, || {});
        }
    };
    poser(&une, lecture(boucle.autres(), avant, dessin, fermeture));
    let h1 = fenetre_vue(boucle, avant);
    remplacer.store(true, Ordering::Release);
    boucle.autres().redessiner();
    boucle.attendre("la troisième fenêtre dessinée", || {
        images.load(Ordering::Acquire) >= 4
    });
    let h3 = fenetre_vue(boucle, apres);
    boucle.fermer("lecture");
    (h1, h3)
}

/// Les fenêtres rouvertes pendant qu'elles se ferment (C-133, C-134) : de la même forme, leur
/// fenêtre de Windows est reprise ; d'une autre, une neuve la remplace.
fn rouvertes_pendant_leur_fermeture(boucle: &Boucle) {
    let (a1, a2) = rouvrir_pendant_la_fermeture(boucle, ouverture_vide(), false);
    assert!(
        a1 != 0 && a1 == a2,
        "rouverte pendant sa fermeture : {a1} puis {a2}"
    );
    let (b1, b2) = rouvrir_pendant_la_fermeture(boucle, ouverture_vide().fixe(), false);
    boucle.attendre("celle d'avant, d'une autre forme, détruite", || {
        !systeme::fenetre_existe(b1)
    });
    assert!(
        b1 != 0 && b2 != 0 && b1 != b2,
        "rouverte d'une autre forme : {b1} puis {b2}"
    );
    let (c1, c2) = rouvrir_pendant_la_fermeture(boucle, ouverture_vide(), true);
    assert!(c1 != 0 && c1 == c2, "rouverte après sa croix : {c1} puis {c2}");
    let (s1, s2) = remplacer_une_fenetre_simple(boucle);
    assert!(
        s1.is_some() && s1 == s2,
        "fenêtre simple remplacée : {s1:?} puis {s2:?}"
    );
    fermee_des_sa_premiere_image(boucle);
    let (l1, l3) = deux_remplacements(boucle);
    assert!(
        l1.is_some() && l1 == l3,
        "remplacée deux fois : {l1:?} puis {l3:?}"
    );
}

#[test]
fn une_fenetre_rouverte_reprend_sa_fenetre_de_windows() {
    let boucle = Boucle::lancer();
    let detruite = |quoi: &str, h: isize| boucle.attendre(quoi, || !systeme::fenetre_existe(h));

    // 1. La fenêtre vide, ouverte et fermée sans cesse : une seule fenêtre de Windows.
    let vide = boucle.serie_vide(10, 50);
    vide.ecrire("fenêtre vide", 50);
    let gardees = boucle.autres().gardees();

    // 2. Les Paramètres, par le même chemin : une seule aussi.
    let parametres = boucle.serie_parametres(0, 20);
    parametres.ecrire("Paramètres", 20);

    // 3. D'une autre forme (cette fois sans `sans_focus` ; jamais montrée, elle ne prend rien),
    //    la fenêtre gardée de la même clé n'est pas reprise : elle est détruite, et une neuve la
    //    remplace.
    let ancienne = vide.fenetres.first().copied().unwrap_or_default();
    let neuve = boucle.ouvrir_vide(
        "vide",
        Ouverture::new("Fenêtre vide", [320.0, 160.0]).hors_barre_des_taches(),
    );
    detruite("la fenêtre gardée d'une autre forme détruite", ancienne);
    boucle.fermer("vide");

    // 4. Jamais plus de `GARAGE_MAX` fenêtres gardées : la plus ancienne est détruite.
    let mut premieres = Vec::new();
    for i in 0..=GARAGE_MAX {
        let cle = format!("autre-{i}");
        premieres.push(boucle.ouvrir_vide(&cle, ouverture_vide()));
        boucle.fermer(&cle);
    }
    let au_plus = boucle.autres().gardees();
    detruite("la plus ancienne fenêtre gardée détruite", premieres[0]);
    let la_derniere_reste = premieres.last().is_some_and(|h| systeme::fenetre_existe(*h));

    // 5. Rouvertes pendant qu'elles se ferment.
    rouvertes_pendant_leur_fermeture(&boucle);

    let journal = boucle.quitter();

    assert_eq!(
        vide.fenetres.len(),
        1,
        "une fenêtre de Windows créée à chaque ouverture : {:?}",
        vide.fenetres
    );
    assert!(gardees >= 1, "la fenêtre fermée n'est pas gardée ({gardees})");
    assert_eq!(
        parametres.fenetres.len(),
        1,
        "une fenêtre des Paramètres créée à chaque ouverture : {:?}",
        parametres.fenetres
    );
    assert_ne!(neuve, ancienne, "une autre forme a repris la fenêtre gardée");
    assert_eq!(au_plus, GARAGE_MAX, "fenêtres gardées");
    assert!(la_derniere_reste, "la dernière fenêtre fermée n'est pas gardée");
    // Une création ratée une fois puis réussie est permise : l'image où elle est tentée est
    // parfois faite hors du contexte de winit (C-60).
    assert!(
        journal
            .iter()
            .all(|l| !l.contains("pas pu la créer") || l.contains("(essai 1 sur")),
        "{journal:?}"
    );
}
