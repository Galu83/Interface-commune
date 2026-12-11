//! C-135 : la boucle des fenêtres perdue (une panique dans un dessin, une fenêtre fermée par
//! Windows) puis relancée : les fenêtres ouvertes sont recréées **et montrées**, et une fenêtre
//! gardée cachée (C-131) ne rend plus, rouverte, une fenêtre de Windows morte.
//!
//! Le défaut : les fenêtres du logiciel survivent à la boucle, mais celles de Windows meurent
//! avec elle. Chaque fenêtre gardait son ancien HWND et se croyait déjà montrée : la neuve, créée
//! cachée, ne l'était jamais.
//!
//! Rien n'est vu : le volet est voilé (`volet::observer`) ; la fenêtre ouverte est hors des
//! écrans, voilée à chaque image, et ne prend jamais le focus. Un seul essai dans ce fichier :
//! winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    clippy::panic,
    reason = "un dessin qui panique, hors des `#[test]`, est ce que l'essai vérifie"
)]

mod fuite;

use fuite::{Boucle, attendre, fenetre_de_titre, ouverture_vide};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture, garder_cachees};
use interface_commune::systeme;

const TITRE: &str = "Essai : fenêtre qui survit";

/// Ce que la fenêtre ouverte voit à sa dernière image.
#[derive(Clone, Copy, Default)]
struct Vue {
    hwnd: isize,
    montree: bool,
}

struct Survit {
    vue: Arc<Mutex<Vue>>,
    /// Panique à la prochaine image, une fois.
    paniquer: Arc<AtomicBool>,
}

impl Contenu for Survit {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if self.paniquer.swap(false, Ordering::AcqRel) {
            // Un texte affiché, cité par la panique : le journal ne doit pas l'avoir (C-144).
            panic!("phrase refusée : {}", String::from("tournesol dicté"));
        }
        ui.label("Survit");
        // Voilée à chaque image, avant d'être montrée : la fenêtre que le cadre donne, et celle
        // que Windows a vraiment (pas la même, sans la correction).
        for h in [cadre.hwnd, systeme::fenetre_du_fil(TITRE, &[])]
            .into_iter()
            .flatten()
        {
            systeme::voiler(h, true);
        }
        if let Ok(mut v) = self.vue.lock() {
            *v = Vue {
                hwnd: cadre.hwnd.unwrap_or(0),
                montree: cadre.montree,
            };
        }
    }
}

#[test]
fn la_boucle_relancee_remontre_les_fenetres_ouvertes() {
    let boucle = Boucle::lancer_supervisee();

    // 1. Une fenêtre gardée cachée (jamais montrée).
    let gardee = boucle.ouvrir_vide("gardée", ouverture_vide());
    boucle.fermer("gardée");
    assert_eq!(boucle.autres().gardees(), 1);

    // 2. Une fenêtre ouverte et montrée (hors des écrans, voilée).
    let paniquer = Arc::<AtomicBool>::default();
    let vue = Arc::new(Mutex::new(Vue::default()));
    let lue = || vue.lock().map(|v| *v).unwrap_or_default();
    garder_cachees(false);
    boucle.autres().ouvrir(
        "survit",
        Ouverture::new(TITRE, [300.0, 200.0])
            .place(Some([-30_000, -30_000, 300, 200]))
            .sans_focus()
            .hors_barre_des_taches(),
        Survit {
            vue: vue.clone(),
            paniquer: paniquer.clone(),
        },
    );
    assert!(attendre(|| lue().montree), "pas ouverte : {:?}", boucle.journal());
    let avant = lue().hwnd;
    assert!(systeme::visible_et_style(avant).0, "pas montrée");

    // 3. La panique : la boucle est perdue, puis relancée.
    if let Ok(mut v) = vue.lock() {
        *v = Vue::default();
    }
    paniquer.store(true, Ordering::Release);
    boucle.autres().redessiner();
    assert!(
        attendre(|| boucle.journal().iter().any(|l| l.contains("recréée"))),
        "la boucle n'est pas perdue : {:?}",
        boucle.journal()
    );
    assert!(
        attendre(|| lue().hwnd != 0 && boucle.liens.surface_prete.load(Ordering::Acquire) != 0),
        "la boucle n'est pas relancée : {:?}",
        boucle.journal()
    );
    boucle.autres().redessiner();
    let remontree = attendre(|| {
        let v = lue();
        v.montree && systeme::visible_et_style(v.hwnd).0
    });
    let apres = lue();
    let vraie = fenetre_de_titre(TITRE);
    let vraie_visible = vraie.is_some_and(|h| systeme::visible_et_style(h).0);

    // 4. La fenêtre gardée, rouverte : une fenêtre de Windows vivante.
    garder_cachees(true);
    let gardees = boucle.autres().gardees();
    let rouverte = boucle.ouvrir_vide("gardée", ouverture_vide());
    let rouverte_vit = systeme::fenetre_existe(rouverte);
    let journal = boucle.journal();
    boucle.quitter();

    eprintln!(
        "Après la relance : cadre {} (avant {avant}), montrée {}, vraie fenêtre {vraie:?} visible {vraie_visible} ; \
         gardée {gardee} puis {rouverte} (vit : {rouverte_vit}).",
        apres.hwnd, apres.montree
    );
    let perdue = journal.iter().find(|l| l.contains("recréée")).cloned();
    let perdue = perdue.unwrap_or_default();
    assert!(perdue.contains("panique : message non noté, à "), "{perdue}");
    assert!(!journal.concat().contains("tournesol"), "{journal:?}");
    assert!(remontree, "la fenêtre ouverte n'est pas remontrée : {journal:?}");
    assert_eq!(vraie, Some(apres.hwnd), "le cadre donne une autre fenêtre");
    assert_eq!(gardees, 0, "une fenêtre morte est encore gardée");
    assert!(rouverte_vit, "la fenêtre rouverte est morte");
    assert_ne!(rouverte, gardee);
}
