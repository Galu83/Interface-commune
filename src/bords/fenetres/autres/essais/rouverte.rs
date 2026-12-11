//! C-134 : une fenêtre rouverte pendant qu'elle se ferme (sa croix, son contenu, sa poignée) n'est
//! jamais perdue. Ce que devient la demande : `ic_coeur::gestes::rouverture` ; en vraies fenêtres :
//! `tests/fuite_autres_fenetres.rs`.

use super::verrous::sans_se_figer;
use super::*;

/// Un contenu qui se ferme lui-même pendant l'image `fermer_a` et rouvre sa clé au même
/// moment ; ou seulement quand la croix le ferme (`fermer_a` : `None`).
struct Revient {
    autres: AutresFenetres,
    trace: Trace,
    fermer_a: Option<u32>,
}

impl Revient {
    fn revenir(&self) {
        self.autres.ouvrir(
            "x",
            Ouverture::new("X", [100.0, 100.0]),
            Essai {
                nom: "neuve",
                trace: self.trace.clone(),
                fermer_a: None,
            },
        );
    }
}

impl Contenu for Revient {
    fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if Some(cadre.image) == self.fermer_a {
            cadre.fermer();
            self.revenir();
        }
    }
    fn peut_fermer(&mut self, imposee: bool) -> bool {
        if !imposee {
            self.revenir();
        }
        true
    }
    fn fermee(&mut self, _: Option<Place>) {
        self.trace.0.lock().unwrap().push("ancienne fermée".into());
    }
}

/// C-134 : une ouverture demandée pendant qu'une fenêtre de la même clé se ferme (sa croix,
/// son contenu) n'est jamais perdue : la neuve s'ouvre, avec le nouveau contenu. Avant : dite
/// « déjà ouverte », puis plus rien à l'écran.
#[test]
fn une_fenetre_qui_se_ferme_se_rouvre() {
    for (nom, fermer_a, croix, du_dehors) in [
        ("la croix, rouverte par son contenu", None, true, false),
        ("son contenu", Some(3), false, false),
        ("la croix, rouverte juste avant par le logiciel", None, true, true),
    ] {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let trace = Trace::default();
        let ancienne = Revient {
            autres: f.clone(),
            trace: trace.clone(),
            fermer_a,
        };
        f.ouvrir("x", Ouverture::new("X", [100.0, 100.0]), ancienne);
        let _ = image(&ctx, &f);
        let _ = image(&ctx, &f);
        if du_dehors {
            let neuve = Essai {
                nom: "neuve",
                trace: trace.clone(),
                fermer_a: None,
            };
            f.ouvrir("x", Ouverture::new("X", [100.0, 100.0]), neuve);
        }
        if croix {
            CROIX.with(|c| c.borrow_mut().push(id_de("x")));
        }
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().clear());
        assert!(f.ouverte("x"), "{nom} : ouverture perdue");
        assert!(f.a_faire(), "{nom} : personne ne dessinera la neuve");
        let _ = image(&ctx, &f);
        let (dessinees, _) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("x")], "{nom}");
        let t = trace.0.lock().unwrap().clone();
        assert_eq!(
            t,
            vec![
                "ancienne fermée",
                "neuve image 1 montrée false",
                "neuve image 2 montrée true"
            ],
            "{nom}"
        );
    }
}

/// C-134 : une fenêtre fermée par sa poignée et rouverte **pendant son propre dessin** (un
/// bouton qui la remplace), que ce
/// dessin la ferme aussi ou non : elle se ferme une seule fois, avant le premier dessin de la
/// neuve.
#[test]
fn retiree_et_rouverte_pendant_son_dessin() {
    struct Remplace {
        autres: AutresFenetres,
        jeton: Arc<Mutex<Option<Jeton>>>,
        trace: Trace,
        ferme_aussi: bool,
    }
    impl Contenu for Remplace {
        fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            let Some(j) = verrou(&self.jeton).clone().filter(|_| cadre.image == 2) else {
                return;
            };
            self.autres.retirer("x", &j);
            assert!(!self.autres.ouverte("x"));
            let neuve = Essai {
                nom: "neuve",
                trace: self.trace.clone(),
                fermer_a: None,
            };
            let o = Ouverture::new("X", [100.0, 100.0]);
            assert!(self.autres.ouvrir("x", o, neuve), "une neuve");
            // Sans effet sur la neuve.
            self.autres.retirer("x", &j);
            assert!(self.autres.ouverte("x"));
            if self.ferme_aussi {
                cadre.fermer();
            }
        }
        fn fermee(&mut self, _: Option<Place>) {
            self.trace.0.lock().unwrap().push("ancienne fermée".into());
        }
    }
    for ferme_aussi in [false, true] {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let (trace, jeton) = (Trace::default(), Arc::new(Mutex::new(None)));
        *verrou(&jeton) = f.inscrire(
            "x",
            Ouverture::new("X", [100.0, 100.0]),
            Box::new(Remplace {
                autres: f.clone(),
                jeton: jeton.clone(),
                trace: trace.clone(),
                ferme_aussi,
            }),
        );
        for _ in 0..4 {
            let _ = image(&ctx, &f);
        }
        let (dessinees, _) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("x")]);
        let t = trace.0.lock().unwrap().clone();
        assert_eq!(t.iter().filter(|l| *l == "ancienne fermée").count(), 1, "{t:?}");
        assert_eq!(t[0], "ancienne fermée", "{t:?}");
        assert_eq!(t[1], "neuve image 1 montrée false", "{t:?}");
    }
}

/// C-134 : l'ouverture d'une fenêtre qui reste ouverte n'est pas gardée : son contenu est lâché
/// à l'image suivante, et la fenêtre, fermée plus tard, ne se rouvre pas toute seule. Fermée
/// par le logiciel après l'ouverture : elle se ferme aussi, sans rien rouvrir.
#[test]
fn une_ouverture_refusee_ne_revient_pas_plus_tard() {
    struct Compte(Arc<()>);
    impl Contenu for Compte {
        fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
            assert!(Arc::strong_count(&self.0) > 1);
        }
    }
    let o = || Ouverture::new("X", [100.0, 100.0]);
    for par_le_logiciel in [false, true] {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let vivant = Arc::new(());
        f.ouvrir("x", o(), Vide);
        let _ = image(&ctx, &f);
        for _ in 0..3 {
            assert!(!f.ouvrir("x", o(), Compte(vivant.clone())), "déjà ouverte");
        }
        if par_le_logiciel {
            f.fermer("x");
        } else {
            let _ = image(&ctx, &f);
            assert!(f.ouverte("x"));
            assert_eq!(Arc::strong_count(&vivant), 1, "le contenu refusé est gardé");
            CROIX.with(|c| c.borrow_mut().push(id_de("x")));
        }
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().clear());
        assert!(f.cles().is_empty(), "rouverte toute seule");
        assert!(!f.ouverte("x"));
        assert_eq!(Arc::strong_count(&vivant), 1);
    }
}

/// C-133, C-134 : le contenu d'une ouverture refusée est lâché hors de tout verrou : en étant
/// lâché, il peut appeler toutes les fonctions publiques.
#[test]
fn un_contenu_refuse_est_lache_hors_des_verrous() {
    struct Appelle(AutresFenetres);
    impl Contenu for Appelle {
        fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {}
    }
    impl Drop for Appelle {
        fn drop(&mut self) {
            assert_eq!(self.0.cles(), vec!["x".to_string()]);
        }
    }
    // Figé, il ferait échouer l'essai au lieu de l'arrêter.
    for avec_poignee in [true, false] {
        sans_se_figer(&format!("avec poignée : {avec_poignee}"), move || {
            let ctx = contexte();
            let f = AutresFenetres::default();
            let o = || Ouverture::new("X", [100.0, 100.0]);
            f.ouvrir("x", o(), Vide);
            let refusee = || {
                let contenu = Appelle(f.clone());
                if avec_poignee {
                    assert!(f.inscrire("x", o(), Box::new(contenu)).is_none());
                } else {
                    assert!(!f.ouvrir("x", o(), contenu));
                }
            };
            // Lâchée par celle qui la remplace, par l'image qui la sert, par la fermeture.
            refusee();
            refusee();
            let _ = image(&ctx, &f);
            refusee();
            f.fermer("x");
        });
    }
}
