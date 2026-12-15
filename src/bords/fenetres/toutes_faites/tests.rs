//! Les essais des fenêtres toutes faites dans la boucle, sur le faux moteur egui
//! ([`crate::bords::fenetres::faux_moteur`]).

use super::*;
use crate::bords::fenetres::autres::id_de;
use crate::bords::fenetres::faux_moteur::{CROIX, ORDRES, REDUITE, TOUCHES, contexte, image};
use crate::dessin::toutes_faites::essais::simple;
use crate::dessin::toutes_faites::simple::HAUTEUR_MAX;
use crate::mesures::FENETRE_MARGES;
use crate::textes::FRANCAIS;
use ic_coeur::gestes::simple::LARGEUR as LARGEUR_SIMPLE;

/// Une fenêtre simple et une fenêtre de lecture s'ouvrent dans la boucle, se changent et
/// se ferment par leur poignée ou par la croix ; le rappel l'apprend. La fenêtre simple
/// demande la hauteur de son contenu.
#[test]
fn fenetres_toutes_faites_dans_la_boucle() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let recu = Arc::new(Mutex::new(Vec::<String>::new()));
    let r1 = recu.clone();
    let simple = ouvrir_simple(
        &f,
        "simple",
        Ouverture::new("Démo", [0.0, 0.0]),
        &FRANCAIS,
        simple(),
        move |r| r1.lock().unwrap().push(format!("{r:?}")),
    )
    .expect("ouverte");
    let r2 = recu.clone();
    let lecture = ouvrir_lecture(
        &f,
        "lecture",
        Ouverture::new("Lecture", [500.0, 400.0]),
        Lecture::de("Un texte inventé."),
        Some(Box::new(|ui: &mut Ui, _: &Palette| {
            ui.label("Pause");
        })),
        move |r| r2.lock().unwrap().push(format!("{r:?}")),
    )
    .expect("ouverte");
    assert!(
        ouvrir_lecture(
            &f,
            "lecture",
            Ouverture::new("Lecture", [500.0, 400.0]),
            Lecture::default(),
            None,
            |_| {}
        )
        .is_none()
    );
    let (d, _) = image(&ctx, &f);
    assert_eq!(d.len(), 2);
    let _ = image(&ctx, &f);
    let largeur = simple.lire(|s| s.largeur_fenetre());
    assert_eq!(largeur, LARGEUR_SIMPLE + 2.0 * f32::from(FENETRE_MARGES[0]));
    let tailles: Vec<egui::Vec2> = ORDRES.with(|o| {
        o.borrow()
            .iter()
            .filter_map(|(id, c)| {
                if let ViewportCommand::InnerSize(t) = c
                    && *id == id_de("simple")
                {
                    Some(*t)
                } else {
                    None
                }
            })
            .collect()
    });
    let t = tailles
        .last()
        .expect("la fenêtre prend la hauteur de son contenu");
    assert_eq!(t.x, largeur);
    assert!(t.y > 100.0 && t.y < HAUTEUR_MAX, "{t:?}");
    lecture.changer(|l| l.mot = Some(1));
    simple.changer(|s| s.barre = Some(1.0));
    simple.fermer();
    assert!(!simple.ouverte());
    let _ = image(&ctx, &f);
    assert_eq!(f.cles(), vec!["lecture".to_string()]);
    CROIX.with(|c| c.borrow_mut().push(id_de("lecture")));
    let _ = image(&ctx, &f);
    CROIX.with(|c| c.borrow_mut().clear());
    assert!(f.cles().is_empty());
    assert!(!lecture.ouverte());
    assert_eq!(*recu.lock().unwrap(), vec!["Fermee", "Fermee"]);
}

/// C-134 : fermée par sa poignée puis rouverte aussitôt (ici, avant toute image), une fenêtre
/// toute faite s'ouvre vraiment, avec son nouveau contenu, et rend sa poignée. Avant : « déjà
/// ouverte » (`None`), puis plus rien à l'écran. L'ancienne apprend sa fermeture une seule
/// fois, et son ancienne poignée ne ferme pas la neuve.
#[test]
fn rouverte_aussitot_apres_sa_poignee() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let trace = Arc::new(Mutex::new(Vec::<String>::new()));
    let ouvrir = |nom: &'static str| {
        let (t1, t2) = (trace.clone(), trace.clone());
        ouvrir_lecture(
            &f,
            "lecture",
            Ouverture::new("Lecture", [500.0, 400.0]),
            Lecture::de("Un texte inventé."),
            Some(Box::new(move |_: &mut Ui, _: &Palette| {
                t1.lock().unwrap().push(format!("{nom} dessinée"));
            })),
            move |r| t2.lock().unwrap().push(format!("{nom} {r:?}")),
        )
    };
    let une = ouvrir("une").expect("ouverte");
    let _ = image(&ctx, &f);
    une.fermer();
    assert!(!f.ouverte("lecture"));
    let deux = ouvrir("deux").expect("rouverte : la demande n'est pas perdue");
    assert!(!une.ouverte() && deux.ouverte());
    assert!(ouvrir("trois").is_none(), "la neuve est déjà ouverte");
    for _ in 0..3 {
        let _ = image(&ctx, &f);
    }
    assert_eq!(f.cles(), vec!["lecture".to_string()]);
    assert!(deux.ouverte());
    // L'ancienne apprend sa fermeture une fois, avant le premier dessin de la neuve.
    let t = trace.lock().unwrap().clone();
    assert_eq!(&t[..3], ["une dessinée", "une Fermee", "deux dessinée"]);
    assert!(t[3..].iter().all(|l| l == "deux dessinée"), "{t:?}");
    // L'ancienne poignée ne ferme ni ne change la neuve.
    une.fermer();
    une.changer(|l| l.mot = Some(1));
    let _ = image(&ctx, &f);
    assert!(deux.ouverte() && !une.ouverte());
    assert_eq!(deux.lire(|l| l.mot), None);
    // Ouverte et fermée plusieurs fois avant toute image : chacune apprend sa fermeture.
    trace.lock().unwrap().clear();
    deux.fermer();
    let trois = ouvrir("trois").expect("ouverte");
    trois.fermer();
    let quatre = ouvrir("quatre").expect("ouverte");
    quatre.fermer();
    assert!(f.a_faire(), "des fenêtres attendent leur fermeture");
    for _ in 0..3 {
        let _ = image(&ctx, &f);
    }
    assert!(f.cles().is_empty());
    assert!(!f.a_faire());
    assert_eq!(
        *trace.lock().unwrap(),
        vec!["deux Fermee", "trois Fermee", "quatre Fermee"]
    );
}

/// C-134, le cas d'un projet : une fenêtre simple remplacée par une autre de la même clé, avec
/// un autre contenu ; et `None` gardé pour une fenêtre ouverte qui va le rester.
#[test]
fn fenetre_simple_remplacee() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let recu = Arc::new(Mutex::new(Vec::<String>::new()));
    let ouvrir = |titre: &'static str| {
        let r = recu.clone();
        let mut s = simple();
        s.titre = titre.into();
        ouvrir_simple(
            &f,
            "simple",
            Ouverture::new("Démo", [0.0, 0.0]),
            &FRANCAIS,
            s,
            move |x| r.lock().unwrap().push(format!("{titre} {x:?}")),
        )
    };
    let attente = ouvrir("Attente").expect("ouverte");
    let _ = image(&ctx, &f);
    assert!(ouvrir("Refusée").is_none(), "ouverte, et elle le reste");
    attente.fermer();
    let fini = ouvrir("Fini").expect("rouverte tout de suite");
    assert!(fini.ouverte() && !attente.ouverte());
    for _ in 0..3 {
        let _ = image(&ctx, &f);
    }
    assert!(fini.ouverte());
    assert_eq!(fini.lire(|s| s.titre.clone()), "Fini");
    assert_eq!(*recu.lock().unwrap(), vec!["Attente Fermee"]);
    fini.fermer();
    let _ = image(&ctx, &f);
    assert!(f.cles().is_empty());
    assert_eq!(*recu.lock().unwrap(), vec!["Attente Fermee", "Fini Fermee"]);
}

/// C-141 : la poignée sait depuis quand la fenêtre est vraiment à l'écran, pas depuis quand elle
/// est demandée ; elle repart de zéro quand la fenêtre passe devant, est réduite, ou se refait.
/// Elle se lit aussi pendant le dessin.
#[test]
fn montree_depuis_son_arrivee_a_l_ecran() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let moi: Arc<Mutex<Option<FenetreLecture>>> = Arc::default();
    let lues = Arc::new(Mutex::new(Vec::new()));
    let (m, l) = (moi.clone(), lues.clone());
    let barre: BarreLecture = Box::new(move |_: &mut Ui, _: &Palette| {
        let p = m.lock().unwrap();
        l.lock()
            .unwrap()
            .push(p.as_ref().and_then(Poignee::montree_depuis));
    });
    let o = || Ouverture::new("Lecture", [500.0, 400.0]);
    let p = ouvrir_lecture(&f, "x", o(), Lecture::de("Un texte."), Some(barre), |_| {}).expect("ouverte");
    *moi.lock().unwrap() = Some(p.clone());
    // Une image, et ce que la poignée en dit (pendant son dessin, puis après).
    let une = |ctx: &egui::Context| {
        lues.lock().unwrap().clear();
        let _ = image(ctx, &f);
        assert_eq!(*lues.lock().unwrap(), vec![p.montree_depuis()]);
        p.montree_depuis()
    };
    // Demandée, dessinée cachée, puis Windows reçoit l'ordre de la montrer : pas encore.
    assert_eq!(p.montree_depuis(), None);
    assert_eq!(une(&ctx), None);
    assert_eq!(une(&ctx), None);
    let avant = std::time::Instant::now();
    let vue = une(&ctx).expect("à l'écran");
    assert!(vue >= avant, "comptée avant d'être à l'écran");
    assert_eq!(une(&ctx), Some(vue), "le compte ne bouge plus");
    // Passée devant (ici, la même clé rouverte).
    let deux = ouvrir_lecture(&f, "x", o(), Lecture::de("Un autre."), None, |_| {});
    assert!(deux.is_none());
    assert_eq!(une(&ctx), None);
    let vue = une(&ctx).expect("à l'écran");
    // Réduite, puis rendue.
    REDUITE.with(|r| r.set(true));
    assert_eq!(une(&ctx), None);
    assert_eq!(une(&ctx), None);
    REDUITE.with(|r| r.set(false));
    assert!(une(&ctx).expect("rendue") > vue);
    // La boucle des fenêtres perdue, puis relancée (C-135).
    let ctx = contexte();
    assert_eq!(une(&ctx), None);
    assert_eq!(une(&ctx), None);
    assert!(une(&ctx).is_some());
    // Fermée.
    p.fermer();
    assert_eq!(p.montree_depuis(), None);
    let _ = image(&ctx, &f);
    assert_eq!(p.montree_depuis(), None);
}

/// C-141 : fermée par sa croix, la fenêtre n'est plus à l'écran pour sa poignée.
#[test]
fn fermee_par_sa_croix_elle_n_est_plus_montree() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let o = Ouverture::new("Démo", [0.0, 0.0]);
    let p = ouvrir_simple(&f, "simple", o, &FRANCAIS, simple(), |_| {}).expect("ouverte");
    for _ in 0..3 {
        let _ = image(&ctx, &f);
    }
    assert!(p.montree_depuis().is_some());
    CROIX.with(|c| c.borrow_mut().push(id_de("simple")));
    let _ = image(&ctx, &f);
    CROIX.with(|c| c.borrow_mut().clear());
    assert_eq!(p.montree_depuis(), None);
}

/// C-134 : une fenêtre toute faite qui s'ouvre a toujours sa poignée. Demandée au moment où
/// l'on clique la croix de celle de la même clé, elle est refusée (`None`) et ne s'ouvre pas.
/// Avant : `None`, puis une fenêtre que personne ne pouvait changer ni fermer.
#[test]
fn refusee_pendant_la_croix_elle_ne_s_ouvre_pas() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let recu = Arc::new(Mutex::new(Vec::<String>::new()));
    let ouvrir = |titre: &'static str| {
        let r = recu.clone();
        let mut s = simple();
        s.titre = titre.into();
        ouvrir_simple(
            &f,
            "simple",
            Ouverture::new("Démo", [0.0, 0.0]),
            &FRANCAIS,
            s,
            move |x| r.lock().unwrap().push(format!("{titre} {x:?}")),
        )
    };
    let une = ouvrir("Une").expect("ouverte");
    for _ in 0..2 {
        let _ = image(&ctx, &f);
    }
    assert!(ouvrir("Deux").is_none(), "déjà ouverte");
    CROIX.with(|c| c.borrow_mut().push(id_de("simple")));
    let _ = image(&ctx, &f);
    CROIX.with(|c| c.borrow_mut().clear());
    for _ in 0..2 {
        let _ = image(&ctx, &f);
    }
    assert!(f.cles().is_empty(), "ouverte sans poignée");
    assert!(!une.ouverte());
    assert_eq!(*recu.lock().unwrap(), vec!["Une Fermee"]);
    // Redemandée, elle s'ouvre, avec sa poignée.
    let deux = ouvrir("Deux").expect("ouverte");
    let _ = image(&ctx, &f);
    assert!(deux.ouverte());
}

/// La fonction du logiciel est appelée le verrou rendu : elle peut rappeler la poignée (lire,
/// changer, fermer) sans interblocage, et son changement est gardé.
#[test]
fn la_fonction_du_logiciel_peut_rappeler_la_poignee() {
    let f = AutresFenetres::default();
    let o = Ouverture::new("Démo", [0.0, 0.0]);
    let p = ouvrir_simple(&f, "simple", o, &FRANCAIS, simple(), |_| {}).expect("ouverte");
    let q = p.clone();
    p.changer(|s| {
        s.titre = "Changé".into();
        assert!(
            q.lire(|s| s.titre != "Changé"),
            "une copie : rien n'est encore écrit"
        );
        assert!(q.ouverte());
    });
    assert_eq!(p.lire(|s| s.titre.clone()), "Changé");
    p.lire(|_| q.fermer());
    assert!(!p.ouverte());
}

/// Échap, comme le décide le cœur (`apres_echap`) : sans confirmation qui attend, il ferme la
/// fenêtre simple et la fenêtre de lecture ; le rappel l'apprend. La barre du logiciel, au-dessus
/// du texte lu, a les marges du cœur (`LECTURE_BARRE_MARGES`).
#[test]
fn echap_ferme_et_la_barre_a_les_marges_du_coeur() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let recu = Arc::new(Mutex::new(Vec::<String>::new()));
    let r1 = recu.clone();
    let o = Ouverture::new("Démo", [0.0, 0.0]);
    let simple = ouvrir_simple(&f, "simple", o, &FRANCAIS, simple(), move |r| {
        r1.lock().unwrap().push(format!("{r:?}"))
    })
    .expect("ouverte");
    let r2 = recu.clone();
    let barre = Arc::new(Mutex::new(None::<(egui::Pos2, egui::Pos2)>));
    let b = barre.clone();
    let lecture = ouvrir_lecture(
        &f,
        "lecture",
        Ouverture::new("Lecture", [500.0, 400.0]),
        Lecture::de("Un texte inventé."),
        Some(Box::new(move |ui: &mut Ui, _: &Palette| {
            *b.lock().unwrap() = Some((ui.ctx().content_rect().min, ui.max_rect().min));
        })),
        move |r| r2.lock().unwrap().push(format!("{r:?}")),
    )
    .expect("ouverte");
    let _ = image(&ctx, &f);
    let _ = image(&ctx, &f);
    let (fenetre, dedans) = barre.lock().unwrap().expect("la barre est dessinée");
    assert_eq!(dedans.x - fenetre.x, f32::from(LECTURE_BARRE_MARGES[0]));
    assert!(
        dedans.y - fenetre.y >= f32::from(LECTURE_BARRE_MARGES[1]),
        "{fenetre:?} {dedans:?}"
    );
    assert!(simple.ouverte() && lecture.ouverte());
    TOUCHES.with(|t| {
        let mut t = t.borrow_mut();
        t.push((id_de("simple"), egui::Key::Escape));
        t.push((id_de("lecture"), egui::Key::Escape));
    });
    let _ = image(&ctx, &f);
    TOUCHES.with(|t| t.borrow_mut().clear());
    let _ = image(&ctx, &f);
    assert!(!simple.ouverte() && !lecture.ouverte());
    assert!(f.cles().is_empty());
    assert_eq!(*recu.lock().unwrap(), vec!["Fermee", "Fermee"]);
}

/// Un changement fait dans un autre (la fonction de `changer` rappelle `changer`) : le dernier
/// fini, celui du dehors, l'emporte ; celui du dedans est perdu, et le journal le dit, avec la clé
/// de la fenêtre. Sans changement imbriqué, rien n'est noté.
#[test]
fn changer_dans_changer_la_perte_est_notee() {
    let f = AutresFenetres::default();
    let o = Ouverture::new("Démo", [0.0, 0.0]);
    let p = ouvrir_simple(&f, "simple", o, &FRANCAIS, simple(), |_| {}).expect("ouverte");
    let q = p.clone();
    let mut notes = Vec::new();
    p.changer_en_notant(
        |s| {
            s.titre = "Dehors".into();
            q.changer(|s| s.statut = "Dedans".into());
            assert_eq!(q.lire(|s| s.statut.clone()), "Dedans", "écrit, pour l'instant");
        },
        |l| notes.push(l),
    );
    assert_eq!(p.lire(|s| s.titre.clone()), "Dehors");
    assert_ne!(
        p.lire(|s| s.statut.clone()),
        "Dedans",
        "le changement du dedans est perdu"
    );
    assert_eq!(notes, vec![phrase_changement_remplace("simple")]);
    let mut notes = Vec::new();
    p.changer_en_notant(|s| s.statut = "Seul".into(), |l| notes.push(l));
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(p.lire(|s| s.statut.clone()), "Seul");
}
