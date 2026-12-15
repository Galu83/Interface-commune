//! C-135 : la boucle des fenêtres perdue (une panique dans un dessin, une fenêtre fermée par
//! Windows) puis relancée : les fenêtres ouvertes sont recréées **et montrées**, et une fenêtre
//! gardée cachée (C-131) ne rend plus, rouverte, une fenêtre de Windows morte. C-143 : la fenêtre
//! dont le dessin fait perdre la boucle deux fois de suite est fermée au lieu d'être remontrée.
//!
//! Le défaut de C-135 : les fenêtres du logiciel survivent à la boucle, mais celles de Windows
//! meurent avec elle. Chaque fenêtre gardait son ancien HWND et se croyait déjà montrée : la neuve,
//! créée cachée, ne l'était jamais.
//!
//! Rien n'est vu : le volet est voilé (`volet::observer`) ; les fenêtres ouvertes sont hors des
//! écrans, voilées à chaque image, et ne prennent jamais le focus. Un seul essai dans ce fichier :
//! winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::print_stderr, reason = "l'essai écrit ce qu'il mesure")]

mod fuite;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use fuite::{Boucle, fenetre_de_titre, ouverture_vide};
use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture, garder_cachees};
use interface_commune::place::Place;
use interface_commune::systeme;

const SURVIT: &str = "Essai : fenêtre qui survit";
const FAUTIVE: &str = "Essai : fenêtre fautive";

/// Ce que le journal dit d'une boucle relancée.
const RELANCEE: &str = "recréée";

/// Une fenêtre hors des écrans, qui ne prend rien à personne.
fn hors_des_ecrans(titre: &str) -> Ouverture {
    Ouverture::new(titre, [300.0, 200.0])
        .place(Some([-30_000, -30_000, 300, 200]))
        .sans_focus()
        .hors_barre_des_taches()
}

/// Ce que la fenêtre ouverte voit à sa dernière image.
#[derive(Clone, Copy, Debug, Default)]
struct Vue {
    hwnd: isize,
    montree: bool,
}

/// Une fenêtre ouverte, qui panique à la demande.
#[derive(Clone, Default)]
struct Survit {
    vue: Arc<Mutex<Vue>>,
    /// Panique à la prochaine image, une fois.
    paniquer: Arc<AtomicBool>,
}

impl Survit {
    fn lue(&self) -> Vue {
        self.vue.lock().map(|v| *v).unwrap_or_default()
    }

    fn ecrire(&self, vue: Vue) {
        if let Ok(mut v) = self.vue.lock() {
            *v = vue;
        }
    }

    /// Oublie ce qu'elle a vu, et attend qu'elle soit montrée ; rend sa fenêtre de Windows, celle
    /// que Windows a vraiment.
    fn montree(&self, boucle: &Boucle, quand: &str) -> isize {
        self.ecrire(Vue::default());
        boucle.autres().redessiner();
        boucle.attendre(&format!("la fenêtre montrée {quand}"), || {
            let v = self.lue();
            v.montree && systeme::visible_et_style(v.hwnd).0
        });
        let h = self.lue().hwnd;
        assert_eq!(fenetre_de_titre(SURVIT), Some(h), "le cadre en donne une autre");
        h
    }
}

impl Contenu for Survit {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        let paniquer = self.paniquer.swap(false, Ordering::AcqRel);
        // Un texte affiché, cité par la panique : le journal ne doit pas l'avoir (C-144).
        assert!(!paniquer, "phrase refusée : {}", String::from("tournesol dicté"));
        ui.label("Survit");
        // Voilée à chaque image, avant d'être montrée : la fenêtre que le cadre donne, et celle
        // que Windows a vraiment (pas la même, sans la correction).
        let vraie = systeme::fenetre_du_fil(SURVIT, &[]);
        for h in [cadre.hwnd, vraie].into_iter().flatten() {
            systeme::voiler(h, true);
        }
        self.ecrire(Vue {
            hwnd: cadre.hwnd.unwrap_or(0),
            montree: cadre.montree,
        });
    }
}

/// Une fenêtre qui panique à chaque dessin, et même quand elle se ferme.
#[derive(Clone, Default)]
struct Fautive {
    /// Jamais : c'est ce que l'essai vérifie.
    saine: bool,
    dessins: Arc<AtomicU32>,
    fermetures: Arc<AtomicU32>,
}

impl Contenu for Fautive {
    fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
        self.dessins.fetch_add(1, Ordering::AcqRel);
        assert!(self.saine, "dessin fautif (essai)");
    }

    fn fermee(&mut self, _: Option<Place>) {
        self.fermetures.fetch_add(1, Ordering::AcqRel);
        assert!(self.saine, "phrase refusée : {}", String::from("tournesol dicté"));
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
    let survit = Survit::default();
    garder_cachees(false);
    boucle
        .autres()
        .ouvrir("survit", hors_des_ecrans(SURVIT), survit.clone());
    let avant = survit.montree(&boucle, "à son ouverture");

    // 3. La panique : la boucle est perdue, puis relancée. La fenêtre est recréée et remontrée.
    survit.paniquer.store(true, Ordering::Release);
    boucle.autres().redessiner();
    boucle.attendre("la boucle perdue, puis relancée", || {
        boucle.lignes(RELANCEE) == 1
    });
    let apres = survit.montree(&boucle, "après la relance");
    assert_eq!(
        boucle.autres().gardees(),
        0,
        "une fenêtre morte est encore gardée"
    );

    // 4. C-143 : une fenêtre fautive.
    une_fenetre_fautive_est_fermee(&boucle, &survit);

    // 5. La fenêtre gardée, rouverte : une fenêtre de Windows vivante.
    garder_cachees(true);
    let rouverte = boucle.ouvrir_vide("gardée", ouverture_vide());
    let rouverte_vit = systeme::fenetre_existe(rouverte);
    let journal = boucle.quitter();
    // C-144 : aucun texte affiché, seulement le lieu ; ni pour la boucle perdue, ni pour la fenêtre
    // fautive qui se ferme.
    for debut in [RELANCEE, "en se fermant : "] {
        let ligne = journal.iter().find(|l| l.contains(debut));
        let ligne = ligne.map_or("", String::as_str);
        assert!(ligne.contains("panique : message non noté, à "), "{journal:?}");
    }
    assert!(!journal.concat().contains("tournesol"), "{journal:?}");
    eprintln!("Ouverte {avant}, puis {apres} ; gardée {gardee}, puis {rouverte} (vit : {rouverte_vit}).");
    assert!(rouverte_vit, "la fenêtre rouverte est morte");
    assert_ne!(rouverte, gardee);
}

/// C-143 : une fenêtre qui panique à chaque dessin est remontrée une fois, puis fermée à la seconde
/// perte, le journal le dit avec son titre, et l'autre fenêtre reste. Son contenu panique encore en
/// se fermant : la boucle tient.
fn une_fenetre_fautive_est_fermee(boucle: &Boucle, survit: &Survit) {
    let fautive = Fautive::default();
    boucle
        .autres()
        .ouvrir("fautive", hors_des_ecrans(FAUTIVE), fautive.clone());
    boucle.attendre("la fenêtre fautive fermée", || {
        !boucle.autres().ouverte("fautive") && boucle.lignes("deux fois de suite") > 0
    });
    survit.montree(boucle, "après la fenêtre fautive");
    assert_eq!(
        fautive.dessins.load(Ordering::Acquire),
        2,
        "dessinée, puis remontrée une fois"
    );
    assert_eq!(
        fautive.fermetures.load(Ordering::Acquire),
        1,
        "son contenu l'apprend"
    );
    assert_eq!(boucle.lignes("Fenêtre « fautive » : son dessin a fait perdre"), 1);
    assert_eq!(
        boucle.lignes(FAUTIVE),
        0,
        "jamais le titre d'une fenêtre au journal"
    );
    assert_eq!(boucle.lignes(RELANCEE), 3, "une perte de plus par sa fermeture");
    assert_eq!(boucle.autres().cles(), ["survit"], "l'autre fenêtre reste");
}
