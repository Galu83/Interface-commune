//! Ce que montrent les pages communes des Paramètres (Général, Mise à jour, À propos), selon ce
//! que donne le logiciel.

use interface_commune::parametres::{Contexte, Parametres};
use interface_commune::{Communs, EtatMiseAJour, Identite, Reglages, Textes, Valeur, dessin, polices};

use crate::commun::{Demo, Dessine, image_parametres, texte, texte_souple};

/// La page Général montre les cartes propres du logiciel, après les réglages communs et
/// avant « Journal » ; un dossier fixe n'a pas de bouton « Choisir… ».
#[test]
fn carte_propre_dans_general_et_dossier_fixe() {
    if polices::polices().is_err() {
        return;
    }
    let demo = Demo::new();
    let mut s = Parametres::new(&demo, Some("general"));
    let v = image_parametres(&mut s, &demo);
    let y = |t: &str| texte(&v, t).expect(t).0.center().y;
    assert!(y("Notifications") < y("Carte propre"));
    assert!(y("Carte propre") < y("Journal"));
    s.aller_a("mise_a_jour");
    let v = image_parametres(&mut s, &demo);
    assert!(texte(&v, "Choisir…").is_some());
    let fixe = DossierFixe(Demo::new());
    let mut s = Parametres::new(&fixe, Some("mise_a_jour"));
    let v = image_parametres(&mut s, &fixe);
    assert!(texte(&v, "Dossier des installateurs").is_some());
    assert!(texte(&v, "Choisir…").is_none());
}

/// Un logiciel dont le dossier des installateurs ne se choisit pas.
struct DossierFixe(Demo);

impl Reglages for DossierFixe {
    fn identite(&self) -> &Identite {
        &self.0.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn communs(&self) -> Communs {
        Communs {
            dossier_fixe: true,
            ..self.0.communs()
        }
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Un logiciel qui change les pages communes : ses propres `Communs`, sa phrase pour
/// « Rétablir », et une carte propre dans Mise à jour et dans À propos.
struct Variante(Demo, Communs);

impl Reglages for Variante {
    fn identite(&self) -> &Identite {
        &self.0.identite
    }

    fn action(&self, cle: &str) {
        self.0.action(cle);
    }

    fn rechercher_mise_a_jour(&self) {}

    fn communs(&self) -> Communs {
        self.1.clone()
    }

    fn changer(&self, cle: &str, valeur: Valeur) {
        self.0.changer(cle, valeur);
    }

    fn dessiner_mise_a_jour(&self, ui: &mut egui::Ui, page: &mut Contexte) {
        dessin::carte_info(ui, page.palette, '\u{E7F4}', "Carte de mise à jour", "Inventée.");
    }

    fn dessiner_a_propos(&self, ui: &mut egui::Ui, page: &mut Contexte) {
        dessin::carte_info(ui, page.palette, '\u{E7F4}', "Carte à propos", "Inventée.");
        // Un groupe de changements d'un seul geste : une seule bulle « Annuler ».
        if page.sous_page.is_none() {
            page.changer_groupe(
                "Disposition",
                vec![
                    ("gauche".into(), Valeur::Nombre(1.0), Valeur::Nombre(2.0)),
                    ("droite".into(), Valeur::Nombre(3.0), Valeur::Nombre(4.0)),
                ],
            );
            page.ouvrir_sous_page(Some("Fait"));
        }
    }

    fn retablir_explication(&self) -> Option<String> {
        Some("Les dispositions inventées sont effacées.".into())
    }
}

/// Démarrage grisé avec sa raison, et la phrase de « Rétablir » fournie par le logiciel.
#[test]
fn demarrage_grise_et_retablir_du_logiciel() {
    if polices::polices().is_err() {
        return;
    }
    let base = Demo::new().communs();
    let l = Variante(
        Demo::new(),
        Communs {
            demarrage_bloque: Some("Refusé par une règle inventée.".into()),
            ..base
        },
    );
    let mut s = Parametres::new(&l, Some("general"));
    let v = image_parametres(&mut s, &l);
    assert!(texte(&v, "Refusé par une règle inventée.").is_some());
    assert!(texte(&v, Textes::default().demarrer_explication).is_none());
    s.confirmer_retablir = true;
    let v = image_parametres(&mut s, &l);
    assert!(texte(&v, "Les dispositions inventées sont effacées.").is_some());
}

/// Journal : l'interrupteur « Journal détaillé » et « Effacer le journal » ne se montrent que
/// si le logiciel les donne ; l'effacement passe par une question de confirmation.
#[test]
fn journal_detaille_et_effacer_avec_confirmation() {
    if polices::polices().is_err() {
        return;
    }
    let t = Textes::default();
    let base = Demo::new().communs();
    let sans = Variante(
        Demo::new(),
        Communs {
            journal_detaille: None,
            journal_effacable: false,
            ..base.clone()
        },
    );
    let mut s = Parametres::new(&sans, Some("general"));
    let v = image_parametres(&mut s, &sans);
    assert!(texte(&v, t.journal_detaille).is_none());
    assert!(texte(&v, t.effacer_le_journal).is_none());
    let avec = Variante(
        Demo::new(),
        Communs {
            journal_detaille: Some(false),
            journal_effacable: true,
            ..base
        },
    );
    let mut s = Parametres::new(&avec, Some("general"));
    let v = image_parametres(&mut s, &avec);
    assert!(texte(&v, t.journal_detaille).is_some());
    assert!(texte(&v, t.effacer_le_journal).is_some());
    assert!(texte(&v, t.oui_effacer).is_none());
    s.confirmer_effacer = true;
    let v = image_parametres(&mut s, &avec);
    assert!(texte(&v, t.effacer_journal_question).is_some());
    assert!(texte(&v, t.oui_effacer).is_some());
}

/// Carte « Journal », journal effaçable, en français : les deux boutons (« Ouvrir le journal »,
/// « Effacer le journal ») ne recouvrent jamais l'explication. La place réservée à droite se
/// mesure sur les boutons réels, pas sur une constante.
#[test]
fn boutons_du_journal_ne_recouvrent_pas_l_explication() {
    if polices::polices().is_err() {
        return;
    }
    let t = Textes::default();
    let l = Variante(
        Demo::new(),
        Communs {
            journal_effacable: true,
            ..Demo::new().communs()
        },
    );
    let mut s = Parametres::new(&l, Some("general"));
    let v = image_parametres(&mut s, &l);
    let explication = texte_souple(&v, t.journal_explication).expect("l'explication du journal");
    for nom in [t.ouvrir_le_journal, t.effacer_le_journal] {
        let (texte_bouton, _) = texte(&v, nom).expect("le bouton");
        // Le texte est centré dans le bouton, 14 points de marge de chaque côté (80 au moins).
        let bord = texte_bouton.center().x - (texte_bouton.width() + 28.0).max(80.0) / 2.0;
        assert!(
            explication.max.x <= bord + 0.5,
            "« {nom} » recouvre l'explication ({explication:?}, bord du bouton à {bord})"
        );
        assert!(
            (texte_bouton.center().y - explication.center().y).abs() < 48.0,
            "« {nom} » sur la même carte"
        );
    }
}

/// Une carte sans explication (« Chercher les mises à jour ») : le titre seul est centré sur la
/// hauteur de la carte, à la hauteur de l'interrupteur, et non collé en haut.
#[test]
fn titre_seul_centre_dans_sa_carte() {
    if polices::polices().is_err() {
        return;
    }
    let t = Textes::default();
    // Recherches actives : la carte n'a pas d'explication.
    let l = Variante(
        Demo::new(),
        Communs {
            recherches: Some(true),
            ..Demo::new().communs()
        },
    );
    let mut s = Parametres::new(&l, Some("mise_a_jour"));
    let v = image_parametres(&mut s, &l);
    let (titre, _) = texte(&v, t.chercher_mises_a_jour).expect("le titre seul");
    let etat = v
        .iter()
        .filter_map(|d| match d {
            Dessine::Texte { texte, rect, .. } if texte == t.active || texte == t.desactive => Some(*rect),
            Dessine::Texte { .. } | Dessine::Image(_) | Dessine::Rond(..) => None,
        })
        .min_by(|a, b| {
            let da = (a.center().y - titre.center().y).abs();
            let db = (b.center().y - titre.center().y).abs();
            da.total_cmp(&db)
        })
        .expect("l'état de l'interrupteur");
    assert!(
        (titre.center().y - etat.center().y).abs() <= 1.5,
        "titre seul pas centré : {titre:?} contre l'interrupteur {etat:?}"
    );
}

/// Notifications : le bouton « Essayer » ne se montre que si le logiciel le demande, et
/// seulement avec la carte « Notifications » ; sans lui, la page ne change pas.
#[test]
fn notifications_essayer_seulement_si_demande() {
    if polices::polices().is_err() {
        return;
    }
    let t = Textes::default();
    let base = Demo::new().communs();
    let essai = |notifications: Option<bool>, notifications_essai: bool| {
        let l = Variante(
            Demo::new(),
            Communs {
                notifications,
                notifications_essai,
                ..base.clone()
            },
        );
        let mut s = Parametres::new(&l, Some("general"));
        let v = image_parametres(&mut s, &l);
        (
            texte(&v, t.notifications).is_some(),
            texte(&v, t.essayer).is_some(),
        )
    };
    assert_eq!(essai(Some(false), false), (true, false));
    assert_eq!(essai(Some(false), true), (true, true));
    assert_eq!(essai(Some(true), true), (true, true));
    assert_eq!(essai(None, true), (false, false));
}

/// Mise à jour : l'interrupteur des recherches, « Automatique », la carte propre après le
/// dossier ; recherches coupées : une information, ni recherche ni dossier.
#[test]
fn mise_a_jour_recherches_et_dossier_automatique() {
    if polices::polices().is_err() {
        return;
    }
    let base = Demo::new().communs();
    let l = Variante(
        Demo::new(),
        Communs {
            recherches: Some(true),
            dossier_automatique: Some(false),
            mise_a_jour: EtatMiseAJour::Information("Dossier introuvable.".into()),
            ..base.clone()
        },
    );
    let mut s = Parametres::new(&l, Some("mise_a_jour"));
    let v = image_parametres(&mut s, &l);
    let y = |t: &str| texte(&v, t).expect(t).0.center().y;
    assert!(y("Chercher les mises à jour") < y("Dossier des installateurs"));
    assert!(y("Dossier des installateurs") < y("Carte de mise à jour"));
    assert!(texte(&v, "Automatique").is_some());
    assert!(texte(&v, "Dossier introuvable.").is_some());
    assert!(texte(&v, "Rechercher une mise à jour").is_some());
    let coupee = Variante(
        Demo::new(),
        Communs {
            recherches: Some(false),
            mise_a_jour: EtatMiseAJour::Coupee,
            ..base
        },
    );
    let mut s = Parametres::new(&coupee, Some("mise_a_jour"));
    let v = image_parametres(&mut s, &coupee);
    assert!(texte(&v, "Recherche des mises à jour coupée").is_some());
    assert!(texte(&v, "Rechercher une mise à jour").is_none());
    assert!(texte(&v, "Dossier des installateurs").is_none());
    // L'explication passe par les espaces insécables (« Coupé : ») : on cherche sa fin.
    assert!(v.iter().any(|d| matches!(
        d,
        Dessine::Texte { texte, .. } if texte.ends_with("ne cherche pas de nouvelle version.")
    )));
}

/// À propos : « Voir les licences », la carte propre avant les crédits, un long crédit qui
/// passe à la ligne, et un groupe de changements défait d'un seul « Annuler ».
#[test]
fn a_propos_licences_credits_et_groupe() {
    if polices::polices().is_err() {
        return;
    }
    let base = Demo::new().communs();
    let long = "Une bibliothèque inventée au nom vraiment très long, bien plus large que la page".repeat(2);
    let l = Variante(
        Demo::new(),
        Communs {
            fichier_licences: true,
            credits: vec![interface_commune::Credit {
                nom: long.clone(),
                licence: "MIT".into(),
            }],
            ..base
        },
    );
    let mut s = Parametres::new(&l, Some("a_propos"));
    let v = image_parametres(&mut s, &l);
    let y = |t: &str| texte(&v, t).expect(t).0.center().y;
    assert!(y("Licence") < y("Carte à propos"));
    assert!(y("Carte à propos") < y("Crédits"));
    assert!(texte(&v, "Voir les licences").is_some());
    let (credit, _) = texte(&v, &long).expect("crédit");
    assert!(credit.right() <= 920.0, "le crédit déborde : {credit:?}");
    // Les deux changements du groupe sont partis au logiciel ; « Annuler » remet les deux.
    let faits = l.0.changes.lock().expect("verrou").clone();
    assert!(faits.contains(&("gauche".into(), Valeur::Nombre(2.0))));
    assert!(faits.contains(&("droite".into(), Valeur::Nombre(4.0))));
    let defaits = s.annulation.annuler(std::time::Instant::now());
    assert_eq!(
        defaits,
        vec![
            ("gauche".to_string(), Valeur::Nombre(1.0)),
            ("droite".to_string(), Valeur::Nombre(3.0))
        ]
    );
}
