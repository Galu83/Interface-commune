//! Les Paramètres mis en page par egui seul, sans aucune fenêtre (rien ne s'ouvre chez le
//! propriétaire pendant les essais), avec un logiciel inventé. Le volet et le petit menu sont
//! dans `tests/sans_fenetre.rs` ; ce qu'ils partagent, dans `tests/sans_fenetre/commun.rs`.
//!
//! Ici, la fenêtre entière : chaque page se dessine, les changements partent au logiciel, la
//! langue, le brouillon. La navigation est dans `sans_fenetre_parametres/navigation.rs`, les pages
//! communes dans `sans_fenetre_parametres/pages_communes.rs`.

// Dans un essai, un verrou empoisonné doit faire échouer l'essai.
#![allow(clippy::expect_used)]

// Le logiciel inventé et les images sans fenêtre, partagés avec `sans_fenetre.rs` : chaque
// fichier d'essais n'en prend qu'une partie, le reste n'y sert pas.
#[allow(dead_code)]
#[path = "sans_fenetre/commun.rs"]
mod commun;
#[path = "sans_fenetre_parametres/navigation.rs"]
mod navigation;
#[path = "sans_fenetre_parametres/pages_communes.rs"]
mod pages_communes;

use commun::*;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use interface_commune::parametres::{Contexte, Parametres};
use interface_commune::{Communs, Identite, Page, Reglages, Valeur, polices};

/// Chaque page des Paramètres se dessine sans fenêtre ; l'en-tête montre le nom et
/// « Version x.y.z » ; une page qui demande un redémarrage montre le bandeau.
#[test]
fn parametres_sans_fenetre() {
    let demo = Demo::new();
    let mut s = Parametres::new(&demo, Some("mise_a_jour"));
    assert_eq!(s.cle(), "mise_a_jour");
    let cles: Vec<String> = s.pages.iter().map(|p| p.cle.clone()).collect();
    assert_eq!(
        cles,
        [
            "accueil",
            "ecrans",
            "dispositions",
            "general",
            "mise_a_jour",
            "a_propos"
        ]
    );
    for cle in &cles {
        s.aller_a(cle);
        let textes = image(egui::vec2(920.0, 680.0), 1.0, |ui, p| s.dessiner(ui, p, &demo));
        if polices::polices().is_ok() {
            let tous: Vec<&str> = textes.iter().map(|(t, _)| t.as_str()).collect();
            assert!(tous.contains(&"Démo"), "{cle} : {tous:?}");
            assert!(tous.contains(&"Version 1.2.3"), "{cle} : {tous:?}");
            assert!(tous.contains(&"Mise à jour"), "{cle} : {tous:?}");
        }
    }
    assert!(s.redemarrage.is_some(), "le bandeau de redémarrage est demandé");
}

/// Effet immédiat : un changement part tout de suite au logiciel ; « Annuler » lui rend la
/// valeur d'avant.
#[test]
fn effet_immediat_et_annuler_vers_le_logiciel() {
    let demo = Demo::new();
    let mut s = Parametres::new(&demo, None);
    s.changer(
        &demo,
        "general.demarrage",
        "Démarrer avec Windows",
        Valeur::Booleen(true),
        Valeur::Booleen(false),
    );
    assert_eq!(
        demo.changes.lock().expect("verrou").last(),
        Some(&("general.demarrage".to_string(), Valeur::Booleen(false)))
    );
    for (cle, avant) in s.annulation.annuler(std::time::Instant::now()) {
        demo.changer(&cle, avant);
    }
    assert_eq!(
        demo.changes.lock().expect("verrou").last(),
        Some(&("general.demarrage".to_string(), Valeur::Booleen(true)))
    );
    assert!(demo.actions.lock().expect("verrou").is_empty());
}

/// Un logiciel qui ne prend que les Paramètres (trait `Reglages` seul), en anglais : tous
/// les mots communs sont en anglais, aucun texte français imposé.
#[test]
fn parametres_seuls_en_anglais() {
    let seul = Seul { identite: identite() };
    assert_eq!(Parametres::titre_fenetre(&seul), "Démo Settings");
    let mut s = Parametres::new(&seul, None);
    let titres: Vec<&str> = s.pages.iter().map(|p| p.titre.as_str()).collect();
    assert_eq!(titres, ["General", "Update", "About"]);
    for cle in ["general", "mise_a_jour", "a_propos"] {
        s.aller_a(cle);
        let v = image_parametres(&mut s, &seul);
        if polices::polices().is_err() {
            return;
        }
        let tous: Vec<&str> = v
            .iter()
            .filter_map(|d| match d {
                Dessine::Texte { texte, .. } => Some(texte.as_str()),
                Dessine::Image(_) | Dessine::Rond(..) => None,
            })
            .collect();
        for francais in [
            "Général",
            "Mise à jour",
            "À propos",
            "Ouvrir le journal",
            "Rechercher une mise à jour",
            "Dossier des installateurs",
        ] {
            assert!(!tous.contains(&francais), "{cle} : « {francais} » dans {tous:?}");
        }
        assert!(tous.contains(&"Version 1.2.3"), "{cle} : {tous:?}");
    }
}

/// La langue change pendant que les Paramètres sont ouverts : la navigation suit, sur la
/// même page.
#[test]
fn la_langue_change_en_direct() {
    let demo = Demo::new();
    let mut s = Parametres::new(&demo, Some("a_propos"));
    assert_eq!(s.pages[s.page].titre, "À propos");
    demo.anglais.store(true, Ordering::Relaxed);
    let _ = image_parametres(&mut s, &demo);
    assert_eq!(s.cle(), "a_propos");
    assert_eq!(s.pages[s.page].titre, "About");
    assert_eq!(Parametres::titre_fenetre(&demo), "Démo Settings");
}

/// Un logiciel à brouillon : ses réglages se modifient d'un bloc (un `Vec`), avec un pied de
/// page et une fermeture qui peut être refusée.
struct AvecBrouillon {
    identite: Identite,
    brouillon: Mutex<Vec<i32>>,
    /// La page change le brouillon à la prochaine image (une seule fois).
    modifier: AtomicBool,
    enregistrement_ok: AtomicBool,
    fermetures: Mutex<Vec<bool>>,
}

impl Reglages for AvecBrouillon {
    fn identite(&self) -> &Identite {
        &self.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn pages(&self) -> Vec<Page> {
        vec![Page::new("p", "Page du brouillon", '\u{E7F4}')]
    }

    fn dessiner_page(&self, _cle: &str, ui: &mut egui::Ui, page: &mut Contexte) {
        ui.label("Contenu du brouillon");
        if self.modifier.swap(false, Ordering::Relaxed) {
            self.brouillon.lock().expect("verrou").push(2);
            page.brouillon_modifie("Réglages");
        }
    }

    fn dessiner_pied(&self, ui: &mut egui::Ui, _page: &mut Contexte) {
        ui.label("Réglage pas enregistré");
    }

    fn instantane(&self) -> Option<interface_commune::Instantane> {
        Some(interface_commune::Instantane::new(
            self.brouillon.lock().expect("verrou").clone(),
        ))
    }

    fn remettre(&self, instantane: &interface_commune::Instantane) {
        if let Some(v) = instantane.get::<Vec<i32>>() {
            self.brouillon.lock().expect("verrou").clone_from(v);
        }
    }

    fn peut_fermer(&self, imposee: bool) -> bool {
        self.fermetures.lock().expect("verrou").push(imposee);
        self.enregistrement_ok.load(Ordering::Relaxed)
    }

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Un brouillon entier : la page le modifie, la bulle « Annuler » le remet d'un coup à l'état
/// d'avant l'image ; le pied de page est sous toutes les pages, communes comprises ; la
/// fermeture passe par le logiciel, qui peut la refuser.
#[test]
fn brouillon_entier_pied_de_page_et_fermeture() {
    if polices::polices().is_err() {
        return;
    }
    let l = AvecBrouillon {
        identite: identite(),
        brouillon: Mutex::new(vec![1]),
        modifier: AtomicBool::new(true),
        enregistrement_ok: AtomicBool::new(false),
        fermetures: Mutex::default(),
    };
    let mut s = Parametres::new(&l, Some("p"));
    let v = image_parametres(&mut s, &l);
    assert!(texte(&v, "Contenu du brouillon").is_some());
    assert!(
        texte(&v, "Réglage pas enregistré").is_some(),
        "pied sous une page propre"
    );
    assert_eq!(*l.brouillon.lock().expect("verrou"), vec![1, 2]);
    // La bulle est celle du brouillon : seul `annuler_brouillon` la défait, d'un coup.
    assert!(s.annulation.annuler(std::time::Instant::now()).is_empty());
    let avant = s
        .annulation
        .annuler_brouillon(std::time::Instant::now())
        .expect("bulle du brouillon");
    l.remettre(&avant);
    assert_eq!(*l.brouillon.lock().expect("verrou"), vec![1]);
    // Le pied est aussi sous les pages communes.
    let mut g = Parametres::new(&l, Some("general"));
    let v = image_parametres(&mut g, &l);
    assert!(texte(&v, "Réglage pas enregistré").is_some(), "pied sous Général");
    // Fermeture : refusée tant que l'enregistrement échoue, acceptée ensuite.
    let mut contenu = interface_commune::parametres::fenetre::ContenuParametres::new(
        std::sync::Arc::new(AvecBrouillon {
            identite: identite(),
            brouillon: Mutex::default(),
            modifier: AtomicBool::new(false),
            enregistrement_ok: AtomicBool::new(false),
            fermetures: Mutex::default(),
        }),
        Default::default(),
        None,
    );
    use interface_commune::autres_fenetres::Contenu;
    assert!(!contenu.peut_fermer(false), "refusée");
    assert!(
        !contenu.peut_fermer(true),
        "le refus est rendu tel quel, la fenêtre l'ignore"
    );
}
