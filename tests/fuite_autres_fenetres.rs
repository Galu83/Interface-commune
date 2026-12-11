//! C-131 : une autre fenêtre ouverte puis fermée sans cesse (une fenêtre vide, puis les
//! Paramètres) ne crée plus une fenêtre de Windows à chaque fois : la fenêtre fermée est gardée
//! cachée et reprise.
//!
//! Le défaut (vu par KVMSoft, 100 à 150 ouvertures de chaque sorte) : environ 85 Ko de mémoire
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
//! en route, sous 20 Ko par ouverture (le seuil de l'essai d'endurance de KVMSoft), est vérifiée
//! par l'essai long `tests/fuite_autres_fenetres_endurance.rs`.
//!
//! Puis les fenêtres rouvertes pendant qu'elles se ferment (C-133, C-134) : par le logiciel, par
//! leur croix, par leur poignée.
//!
//! Un seul essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    reason = "une fenêtre qui ne s'ouvre pas doit arrêter l'essai, aussi hors du `#[test]`"
)]

mod fuite;

use fuite::{Boucle, GARDEES_MAX, ouverture_vide};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use interface_commune::autres_fenetres::{AutresFenetres, Cadre, Contenu, Ouverture};
use interface_commune::textes::FRANCAIS;
use interface_commune::toutes_faites::{FenetreLecture, Lecture, Simple, ouvrir_lecture, ouvrir_simple};
use interface_commune::{Textes, systeme};

/// C-133 : un contenu qui rouvre sa propre clé pendant qu'on le ferme (avant que sa fenêtre de
/// Windows soit gardée), puis la fenêtre rouverte : ses images et sa fenêtre de Windows.
struct Rouvre {
    autres: AutresFenetres,
    suite: Option<Ouverture>,
    images: Arc<AtomicU32>,
    hwnd: Arc<AtomicIsize>,
    rouverte: Arc<AtomicBool>,
}

impl Contenu for Rouvre {
    fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if let Some(h) = cadre.hwnd {
            self.hwnd.store(h, Ordering::Release);
            self.images.fetch_add(1, Ordering::AcqRel);
        }
    }

    fn peut_fermer(&mut self, _: bool) -> bool {
        if let Some(o) = self.suite.take() {
            self.images.store(0, Ordering::Release);
            self.hwnd.store(0, Ordering::Release);
            self.rouverte.store(true, Ordering::Release);
            self.autres.clone().ouvrir(
                "rouvre",
                o,
                Rouvre {
                    autres: self.autres.clone(),
                    suite: None,
                    images: self.images.clone(),
                    hwnd: self.hwnd.clone(),
                    rouverte: self.rouverte.clone(),
                },
            );
        }
        true
    }
}

/// Rouvre la fenêtre pendant qu'on la ferme (par le logiciel, ou par sa croix), avec `suite` ; rend
/// les deux fenêtres de Windows.
fn rouvrir_pendant_la_fermeture(boucle: &Boucle, suite: Ouverture, croix: bool) -> (isize, isize) {
    let (images, hwnd) = (Arc::<AtomicU32>::default(), Arc::<AtomicIsize>::default());
    let rouverte = Arc::<AtomicBool>::default();
    let dessinee = || {
        fuite::attendre(|| images.load(Ordering::Acquire) >= 4);
        hwnd.load(Ordering::Acquire)
    };
    boucle.autres().ouvrir(
        "rouvre",
        ouverture_vide(),
        Rouvre {
            autres: boucle.autres().clone(),
            suite: Some(suite),
            images: images.clone(),
            hwnd: hwnd.clone(),
            rouverte: rouverte.clone(),
        },
    );
    let avant = dessinee();
    if croix {
        fuite::cliquer_la_croix(avant);
    } else {
        boucle.autres().fermer("rouvre");
    }
    assert!(
        fuite::attendre(|| rouverte.load(Ordering::Acquire)),
        "la fermeture n'est pas demandée au contenu"
    );
    let apres = dessinee();
    boucle.fermer("rouvre");
    (avant, apres)
}

/// C-134 : une fenêtre toute faite fermée par sa poignée puis rouverte aussitôt, sous un autre titre
/// pour la reconnaître ; rend les deux fenêtres de Windows.
fn remplacer_une_fenetre_simple(boucle: &Boucle) -> (Option<isize>, Option<isize>) {
    let ouvrir = |titre: &str| {
        let textes: &Textes = &FRANCAIS;
        ouvrir_simple(
            boucle.autres(),
            "simple",
            Ouverture::new(titre, [0.0, 0.0])
                .sans_focus()
                .hors_barre_des_taches(),
            textes,
            Simple {
                titre: titre.into(),
                ..Simple::default()
            },
            |_| {},
        )
    };
    let vue = |titre: &str| {
        fuite::attendre(|| fuite::fenetre_de_titre(titre).is_some());
        fuite::fenetre_de_titre(titre)
    };
    let une = ouvrir("Essai : simple, avant").expect("ouverte");
    let avant = vue("Essai : simple, avant");
    une.fermer();
    let deux = ouvrir("Essai : simple, après").expect("rouverte tout de suite");
    let apres = vue("Essai : simple, après");
    assert!(deux.ouverte() && !une.ouverte());
    deux.fermer();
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

/// C-134 : deux remplacements à une image d'écart. Pendant son dessin, la première est remplacée
/// par une deuxième ; à la fermeture de la première (sa fenêtre de Windows vient d'être gardée), la
/// deuxième, jamais dessinée, est remplacée par une troisième, qui reprend cette fenêtre. Rend
/// les fenêtres de Windows de la première et de la troisième.
fn deux_remplacements(boucle: &Boucle) -> (Option<isize>, Option<isize>) {
    let (avant, apres) = ("Essai : lecture, avant", "Essai : lecture, après");
    let une = Arc::new(Mutex::new(None::<FenetreLecture>));
    let deux = Arc::new(Mutex::new(None::<FenetreLecture>));
    let images = Arc::<AtomicU32>::default();
    let remplacer = Arc::<AtomicBool>::default();
    let dessin = {
        let (autres, une, deux, remplacer) = (
            boucle.autres().clone(),
            une.clone(),
            deux.clone(),
            remplacer.clone(),
        );
        move || {
            if remplacer.swap(false, Ordering::AcqRel) {
                une.lock().expect("verrou").take().expect("ouverte").fermer();
                let d = lecture(&autres, "Essai : lecture, jamais dessinée", || {}, || {});
                *deux.lock().expect("verrou") = Some(d.expect("premier remplacement"));
            }
        }
    };
    let fermeture = {
        let (autres, deux, images) = (boucle.autres().clone(), deux.clone(), images.clone());
        move || {
            deux.lock().expect("verrou").take().expect("remplacée").fermer();
            let images = images.clone();
            let compter = move || {
                images.fetch_add(1, Ordering::AcqRel);
            };
            lecture(&autres, apres, compter, || {}).expect("deuxième remplacement");
        }
    };
    *une.lock().expect("verrou") = lecture(boucle.autres(), avant, dessin, fermeture);
    let h1 = fuite::attendre(|| fuite::fenetre_de_titre(avant).is_some())
        .then(|| fuite::fenetre_de_titre(avant))
        .flatten();
    remplacer.store(true, Ordering::Release);
    boucle.autres().redessiner();
    fuite::attendre(|| images.load(Ordering::Acquire) >= 4 && fuite::fenetre_de_titre(apres).is_some());
    let h3 = fuite::fenetre_de_titre(apres);
    boucle.fermer("lecture");
    (h1, h3)
}

#[test]
fn une_fenetre_rouverte_reprend_sa_fenetre_de_windows() {
    let boucle = Boucle::lancer();

    // 1. La fenêtre vide, ouverte et fermée sans cesse : une seule fenêtre de Windows.
    let vide = boucle.serie_vide(10, 50);
    vide.ecrire("fenêtre vide", 50);
    let gardees = boucle.autres().gardees();

    // 2. Les Paramètres, par le même chemin : une seule aussi.
    let parametres = boucle.serie_parametres(0, 20);
    parametres.ecrire("Paramètres", 20);

    // 3. D'une autre forme (avec le focus), la fenêtre gardée de la même clé n'est pas reprise :
    //    elle est détruite, et une neuve la remplace.
    let ancienne = vide.fenetres.first().copied().unwrap_or_default();
    let neuve = boucle.ouvrir_vide(
        "vide",
        Ouverture::new("Fenêtre vide", [320.0, 160.0]).hors_barre_des_taches(),
    );
    let ancienne_detruite = fuite::attendre(|| !systeme::fenetre_existe(ancienne));
    boucle.fermer("vide");

    // 4. Jamais plus de `GARAGE_MAX` fenêtres gardées : la plus ancienne est détruite.
    let mut premieres = Vec::new();
    for i in 0..=GARDEES_MAX {
        let cle = format!("autre-{i}");
        premieres.push(boucle.ouvrir_vide(&cle, ouverture_vide()));
        boucle.fermer(&cle);
    }
    let au_plus = boucle.autres().gardees();
    let plus_ancienne_detruite = fuite::attendre(|| !systeme::fenetre_existe(premieres[0]));
    let la_derniere_reste = premieres.last().is_some_and(|h| systeme::fenetre_existe(*h));

    // 5. Rouverte pendant qu'elle se ferme (C-133) : de la même forme, elle est reprise ; d'une
    //    autre, une neuve la remplace. Par sa croix aussi (C-134).
    let (a1, a2) = rouvrir_pendant_la_fermeture(&boucle, ouverture_vide(), false);
    let (b1, b2) = rouvrir_pendant_la_fermeture(&boucle, ouverture_vide().fixe(), false);
    let b1_detruite = fuite::attendre(|| !systeme::fenetre_existe(b1));
    let (c1, c2) = rouvrir_pendant_la_fermeture(&boucle, ouverture_vide(), true);

    // 6. Une fenêtre toute faite, remplacée par sa poignée (C-134).
    let (s1, s2) = remplacer_une_fenetre_simple(&boucle);

    // 7. Deux remplacements de suite (C-134) : la fenêtre de Windows suit.
    let (l1, l3) = deux_remplacements(&boucle);

    let journal = boucle.journal();
    boucle.quitter();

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
    assert!(ancienne_detruite, "la fenêtre gardée d'une autre forme reste");
    assert_eq!(au_plus, GARDEES_MAX, "fenêtres gardées");
    assert!(plus_ancienne_detruite, "la plus ancienne fenêtre gardée reste");
    assert!(la_derniere_reste, "la dernière fenêtre fermée n'est pas gardée");
    assert!(
        a1 != 0 && a1 == a2,
        "rouverte pendant sa fermeture : {a1} puis {a2}"
    );
    assert!(
        b1 != 0 && b2 != 0 && b1 != b2,
        "rouverte d'une autre forme : {b1} puis {b2}"
    );
    assert!(b1_detruite, "celle d'avant, d'une autre forme, reste");
    assert!(c1 != 0 && c1 == c2, "rouverte après sa croix : {c1} puis {c2}");
    assert!(
        s1.is_some() && s1 == s2,
        "fenêtre simple remplacée : {s1:?} puis {s2:?}"
    );
    assert!(
        l1.is_some() && l1 == l3,
        "remplacée deux fois : {l1:?} puis {l3:?}"
    );
    assert!(
        journal.iter().all(|l| !l.contains("pas pu la créer")),
        "{journal:?}"
    );
}
