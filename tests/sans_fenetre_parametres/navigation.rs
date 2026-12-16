//! L'en-tête et la navigation des Paramètres, à gauche : leurs mesures, le point d'alerte, les
//! pages qui arrivent après l'ouverture.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use interface_commune::parametres::Parametres;
use interface_commune::{Communs, Identite, Page, Reglages, Valeur, polices};

use crate::commun::{Demo, Dessine, identite, image_parametres, texte};

/// L'en-tête rend celui de PowerPeek : le vrai logo (une image de 32 points), le nom en 16
/// points, la version en 12 ; des lignes de navigation de 38 points ; Général, Mise à jour et
/// À propos juste après les pages du logiciel, 6 points plus bas, jamais au bas de la
/// fenêtre ; une colonne de 250 points au moins, plus large pour un nom de page long.
#[test]
fn entete_et_navigation_comme_powerpeek() {
    if polices::polices().is_err() {
        return;
    }
    let demo = Demo::new();
    let mut s = Parametres::new(&demo, Some("ecrans"));
    let v = image_parametres(&mut s, &demo);
    let logo = v
        .iter()
        .find_map(|d| match d {
            Dessine::Image(r) => Some(*r),
            Dessine::Texte { .. } | Dessine::Rond(..) => None,
        })
        .expect("le logo est une image");
    assert!(
        (logo.width() - 32.0).abs() < 0.5 && (logo.height() - 32.0).abs() < 0.5,
        "{logo:?}"
    );
    let (nom, taille_nom) = texte(&v, "Démo").expect("le nom");
    assert_eq!(taille_nom, 16.0);
    assert!(nom.left() > logo.right(), "le nom est à droite du logo");
    let (version, taille_version) = texte(&v, "Version 1.2.3").expect("la version");
    assert_eq!(taille_version, 12.0);
    assert!(version.top() >= nom.bottom() - 1.0, "la version est sous le nom");
    let y = |t: &str| texte(&v, t).expect(t).0.center().y;
    let pas = y("Dispositions") - y("Écrans");
    let espacement = 2.0 + 8.0;
    assert!(
        (pas - 38.0 - espacement).abs() < 0.6,
        "pas entre deux lignes : {pas}"
    );
    let saut = y("Général") - y("Dispositions");
    assert!(
        (saut - pas - 6.0).abs() < 0.6,
        "6 points avant Général : {saut} / {pas}"
    );
    assert!((y("Mise à jour") - y("Général") - pas).abs() < 0.6);
    assert!(
        (y("À propos") - y("Mise à jour") - pas).abs() < 0.6 && y("À propos") < 680.0 - 150.0,
        "les pages communes ne sont pas au bas"
    );
    let largeur = |s: &Parametres, l: &dyn Reglages| {
        let ctx = egui::Context::default();
        ctx.set_fonts(polices::polices_ou_vides());
        let mut w = 0.0;
        for _ in 0..2 {
            let mut o = ctx.run_ui(egui::RawInput::default(), |ui| w = s.largeur_navigation(ui, l));
            o.textures_delta.clear();
        }
        w
    };
    assert_eq!(
        largeur(&s, &demo),
        interface_commune::parametres::LARGEUR_NAVIGATION_MIN
    );
    let longue = Longue(Demo::new());
    let s2 = Parametres::new(&longue, None);
    let w = largeur(&s2, &longue);
    assert!(
        w > interface_commune::parametres::LARGEUR_NAVIGATION_MIN
            && w <= interface_commune::parametres::LARGEUR_NAVIGATION_MAX,
        "{w}"
    );
}

/// Un logiciel aux noms de pages longs.
struct Longue(Demo);

impl Reglages for Longue {
    fn identite(&self) -> &Identite {
        &self.0.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn pages(&self) -> Vec<Page> {
        vec![Page::new(
            "longue",
            "Une page au nom vraiment très, très long",
            '\u{E7F4}',
        )]
    }

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Un point d'alerte sur la ligne « Mise à jour » quand une version est prête (par défaut),
/// sur une page propre quand le logiciel le demande, nulle part ailleurs.
#[test]
fn point_d_alerte_dans_la_navigation() {
    if polices::polices().is_err() {
        return;
    }
    let ronds = |l: &dyn Reglages| {
        let mut s = Parametres::new(l, None);
        let v = image_parametres(&mut s, l);
        let lignes: Vec<(String, f32)> = ["Écrans", "Dispositions", "Général", "Mise à jour", "À propos"]
            .iter()
            .map(|t| (t.to_string(), texte(&v, t).expect(t).0.center().y))
            .collect();
        v.iter()
            .filter_map(|d| match d {
                Dessine::Rond(c, r) if (*r - interface_commune::parametres::RAYON_ALERTE).abs() < 0.01 => {
                    lignes
                        .iter()
                        .find(|(_, y)| (c.y - y).abs() < 4.0)
                        .map(|(t, _)| t.clone())
                }
                Dessine::Texte { .. } | Dessine::Image(_) | Dessine::Rond(..) => None,
            })
            .collect::<Vec<_>>()
    };
    let demo = Demo::new();
    assert_eq!(ronds(&demo), ["Mise à jour"]);
    let alerte = Alerte(Demo::new());
    assert_eq!(ronds(&alerte), ["Dispositions"]);
}

/// Un logiciel qui signale une de ses pages (et pas la mise à jour).
struct Alerte(Demo);

impl Reglages for Alerte {
    fn identite(&self) -> &Identite {
        &self.0.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn pages(&self) -> Vec<Page> {
        self.0.pages()
    }

    fn communs(&self) -> Communs {
        self.0.communs()
    }

    fn alerte(&self, cle: &str) -> bool {
        cle == "dispositions"
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Un logiciel dont les pages arrivent après l'ouverture des Paramètres (cas d'une interface
/// qui reçoit sa description d'un autre processus).
struct Tardif {
    identite: Identite,
    accueil: AtomicBool,
    pages: Mutex<Vec<Page>>,
}

impl Reglages for Tardif {
    fn identite(&self) -> &Identite {
        &self.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn accueil(&self) -> bool {
        self.accueil.load(Ordering::Relaxed)
    }

    fn pages(&self) -> Vec<Page> {
        self.pages.lock().expect("verrou").clone()
    }

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Des pages qui arrivent après l'ouverture apparaissent dans la navigation à l'image
/// suivante ; la page choisie est gardée ; une page qui disparaît ramène à Général.
#[test]
fn pages_arrivees_apres_l_ouverture() {
    let l = Tardif {
        identite: identite(),
        accueil: AtomicBool::new(false),
        pages: Mutex::new(Vec::new()),
    };
    let cles = |s: &Parametres| s.pages.iter().map(|p| p.cle.clone()).collect::<Vec<_>>();
    let mut s = Parametres::new(&l, None);
    assert_eq!(cles(&s), ["general", "mise_a_jour", "a_propos"]);
    s.aller_a("a_propos");

    // Les pages arrivent : la navigation les montre, « À propos » reste choisie.
    l.accueil.store(true, Ordering::Relaxed);
    *l.pages.lock().expect("verrou") = vec![
        Page::new("voix", "Voix", '\u{E720}'),
        Page::new("lecture", "Lecture", '\u{E7BE}'),
    ];
    image_parametres(&mut s, &l);
    assert_eq!(
        cles(&s),
        ["accueil", "voix", "lecture", "general", "mise_a_jour", "a_propos"]
    );
    assert_eq!(s.cle(), "a_propos");

    // Une page propre choisie reste choisie quand une autre s'ajoute devant elle.
    s.aller_a("lecture");
    l.pages
        .lock()
        .expect("verrou")
        .insert(0, Page::new("dictee", "Dictée", '\u{E720}'));
    s.suivre(&l);
    assert_eq!(s.cle(), "lecture");
    assert_eq!(s.pages.len(), 7);

    // La page montrée disparaît : retour à Général.
    l.pages.lock().expect("verrou").retain(|p| p.cle != "lecture");
    s.suivre(&l);
    assert_eq!(s.cle(), "general");
    assert!(!cles(&s).contains(&"lecture".to_string()));
}

/// La page montrée disparaît : le retour à Général referme la sous-page et les questions restées
/// ouvertes. Une page gardée, même à un autre rang, ne referme rien.
#[test]
fn une_page_disparue_referme_les_questions() {
    let l = Tardif {
        identite: identite(),
        accueil: AtomicBool::new(false),
        pages: Mutex::new(vec![Page::new("lecture", "Lecture", '\u{E7BE}')]),
    };
    let mut s = Parametres::new(&l, Some("lecture"));
    s.sous_page = Some("Une sous-page".into());
    s.confirmer_effacer = true;
    s.confirmer_retablir = true;

    l.accueil.store(true, Ordering::Relaxed);
    s.suivre(&l);
    assert_eq!((s.cle(), s.page), ("lecture", 1), "gardée, à un autre rang");
    assert!(s.sous_page.is_some() && s.confirmer_effacer && s.confirmer_retablir);

    l.pages.lock().expect("verrou").clear();
    s.suivre(&l);
    assert_eq!(s.cle(), "general");
    assert!(s.sous_page.is_none());
    assert!(!s.confirmer_effacer, "« effacer ? » encore ouverte");
    assert!(!s.confirmer_retablir, "« rétablir ? » encore ouverte");
}
