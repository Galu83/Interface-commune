//! C-133 : les fonctions des autres fenêtres répondent tout de suite, de tout fil, pendant qu'une
//! fenêtre dessine, et depuis un contenu sur sa propre fenêtre.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use super::super::registre::{Ouverte, Partagee};
use super::*;
use crate::bords::ignorer::ignorer;

/// Le plus long qu'on attend un essai de verrous : au-delà, il est figé (son fil est laissé).
/// Une borne d'échec seulement, plus longue que [`GESTE`].
const FIGE: Duration = Duration::from_secs(60);

/// Le plus long qu'un fil, pris exprès, attend que l'autre ait fini son geste. Une borne d'échec
/// seulement : sans verrou tenu, le geste finit dès que son fil passe, si lent que soit le PC.
const GESTE: Duration = Duration::from_secs(30);

/// Fait `quoi` sur un fil à part ; l'essai échoue, au lieu de rester pris, s'il se fige.
pub(super) fn sans_se_figer(nom: &str, quoi: impl FnOnce() + Send + 'static) {
    let (fini, fin) = channel();
    let fil = std::thread::spawn(move || {
        quoi();
        ignorer(fini.send(()), "l'essai a déjà échoué : il n'attend plus");
    });
    match fin.recv_timeout(FIGE) {
        Ok(()) => fil.join().expect("le fil de l'essai"),
        Err(RecvTimeoutError::Timeout) => panic!("{nom} : figé"),
        // Il a paniqué avant la fin : sa panique est celle de l'essai.
        Err(RecvTimeoutError::Disconnected) => {
            std::panic::resume_unwind(fil.join().expect_err("le fil de l'essai a paniqué"))
        }
    }
}

/// Un contenu qui agit sur les fenêtres pendant qu'il dessine, et pendant qu'il se ferme.
struct Agit<D: FnMut(&AutresFenetres) + Send + 'static> {
    autres: AutresFenetres,
    agir: D,
}

impl<D: FnMut(&AutresFenetres) + Send + 'static> Contenu for Agit<D> {
    fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
        (self.agir)(&self.autres);
    }
    fn peut_fermer(&mut self, _: bool) -> bool {
        (self.agir)(&self.autres);
        true
    }
    fn fermee(&mut self, _: Option<Place>) {
        (self.agir)(&self.autres);
    }
}

/// Un geste d'un logiciel sur les fenêtres.
type Geste = fn(&AutresFenetres);

fn petite(titre: &str) -> Ouverture {
    Ouverture::new(titre, [100.0, 100.0])
}

/// C-133, un seul fil : un contenu agit sur **sa propre** fenêtre pendant son dessin, quand
/// on lui demande de se fermer, et quand il est fermé. Avant : figé à coup sûr (sauf « cles »
/// et « redessiner »).
#[test]
fn un_contenu_agit_sur_sa_propre_fenetre() {
    let gestes: [(&str, Geste); 8] = [
        ("ouverte", |f| {
            let _ = f.ouverte("moi");
        }),
        ("devant", |f| f.devant("moi")),
        ("ouvrir", |f| {
            if f.ouverte("moi") {
                f.ouvrir("moi", petite("Moi"), Vide);
            }
        }),
        ("fermer", |f| f.fermer("moi")),
        ("tout_fermer", AutresFenetres::tout_fermer),
        ("a_faire", |f| {
            let _ = f.a_faire();
        }),
        ("cles", |f| {
            let _ = f.cles();
        }),
        ("redessiner", AutresFenetres::redessiner),
    ];
    for (nom, geste) in gestes {
        sans_se_figer(nom, move || {
            let ctx = contexte();
            let f = AutresFenetres::default();
            f.lier(Some(ctx.clone()));
            let contenu = Agit {
                autres: f.clone(),
                agir: geste,
            };
            f.ouvrir("moi", petite("Moi"), contenu);
            let _ = image(&ctx, &f);
            let _ = image(&ctx, &f);
            f.fermer("moi");
            let _ = image(&ctx, &f);
            let _ = image(&ctx, &f);
            assert!(!f.ouverte("moi"), "{nom} : pas fermée");
        });
    }
}

/// C-133, deux fils : un contenu ouvre une fenêtre pendant son dessin, un autre fil (l'icône,
/// le logiciel) agit sur la sienne au même moment. Avant : chacun tenait le verrou que
/// l'autre attendait.
#[test]
fn un_autre_fil_agit_pendant_le_dessin() {
    let gestes: [(&str, Geste); 6] = [
        ("ouverte", |f| {
            let _ = f.ouverte("moi");
        }),
        ("devant", |f| f.devant("moi")),
        ("ouvrir", |f| {
            f.ouvrir("moi", petite("Moi"), Vide);
        }),
        ("fermer", |f| f.fermer("moi")),
        ("tout_fermer", AutresFenetres::tout_fermer),
        ("a_faire", |f| {
            let _ = f.a_faire();
        }),
    ];
    for (nom, geste) in gestes {
        sans_se_figer(nom, move || {
            let ctx = contexte();
            let f = AutresFenetres::default();
            let (dessine, en_dessin) = channel();
            let (fait, geste_fait) = channel();
            let sans_attendre = Arc::new(AtomicBool::new(false));
            let s2 = sans_attendre.clone();
            let agir = move |f: &AutresFenetres| {
                if dessine.send(()).is_ok() && geste_fait.recv_timeout(GESTE).is_ok() {
                    // Le geste de l'autre fil a fini pendant ce dessin.
                    s2.store(true, Ordering::Release);
                }
                f.ouvrir("autre", petite("Autre"), Vide);
            };
            let contenu = Agit {
                autres: f.clone(),
                agir,
            };
            f.ouvrir("moi", petite("Moi"), contenu);
            let f2 = f.clone();
            let autre = std::thread::spawn(move || {
                en_dessin.recv().expect("le dessin a commencé");
                geste(&f2);
                ignorer(fait.send(()), "l'essai a déjà échoué : il n'attend plus");
            });
            let _ = image(&ctx, &f);
            autre.join().expect("l'autre fil");
            assert!(
                sans_attendre.load(Ordering::Acquire),
                "{nom} : a attendu la fin du dessin"
            );
        });
    }
}

/// C-133 : aucun verrou n'est tenu pendant qu'on appelle egui. Il demande une image au moteur
/// des fenêtres, qui peut prendre son temps : un autre fil n'attend pas.
#[test]
fn egui_est_appele_sans_verrou() {
    sans_se_figer("egui", || {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let (appele, en_appel) = channel();
        let (fait, geste_fait) = channel();
        let geste_fait = Mutex::new(geste_fait);
        let sans_attendre = Arc::new(AtomicBool::new(false));
        let (premiere, s2) = (AtomicBool::new(true), sans_attendre.clone());
        ctx.set_request_repaint_callback(move |_| {
            if premiere.swap(false, Ordering::AcqRel)
                && appele.send(()).is_ok()
                && verrou(&geste_fait).recv_timeout(GESTE).is_ok()
            {
                s2.store(true, Ordering::Release);
            }
        });
        let f2 = f.clone();
        let autre = std::thread::spawn(move || {
            en_appel.recv().expect("egui est appelé");
            f2.lier(None);
            ignorer(fait.send(()), "l'essai a déjà échoué : il n'attend plus");
        });
        f.lier(Some(ctx.clone()));
        autre.join().expect("l'autre fil");
        assert!(sans_attendre.load(Ordering::Acquire), "a attendu egui");
    });
}

/// Ce que voit un témoin, appelé par un contenu ou par egui : les verrous tenus à ce moment.
#[derive(Clone)]
struct Temoin {
    autres: AutresFenetres,
    /// La fenêtre du contenu, encore là une fois ôtée du registre.
    ouverte: Arc<Mutex<Option<Partagee>>>,
    tenus: Trace,
    appels: Arc<AtomicU32>,
}

impl Temoin {
    fn regarder(&self, ou: &str) {
        self.appels.fetch_add(1, Ordering::AcqRel);
        let a = &self.autres;
        let fenetre = verrou(&self.ouverte).clone();
        let libres = [
            ("registre", a.registre.try_lock().is_ok()),
            ("contexte", a.contexte.try_lock().is_ok()),
            ("destructions", a.destructions.try_lock().is_ok()),
            ("garage", a.garage.try_lock().is_ok()),
            ("boucle", a.boucle.try_lock().is_ok()),
            ("réveil", a.reveil_a.try_lock().is_ok()),
            ("fenêtre", fenetre.is_none_or(|f| Ouverte::libre(&f))),
        ];
        for (nom, _) in libres.iter().filter(|(_, libre)| !libre) {
            verrou(&self.tenus.0).push(format!("{nom}, pendant {ou}"));
        }
    }
}

impl Contenu for Temoin {
    fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
        self.regarder("le dessin");
    }
    fn prete(&self) -> bool {
        self.regarder("prete");
        true
    }
    fn peut_fermer(&mut self, _: bool) -> bool {
        self.regarder("peut_fermer");
        true
    }
    fn fermee(&mut self, _: Option<Place>) {
        self.regarder("fermee");
    }
}

impl Drop for Temoin {
    fn drop(&mut self) {
        self.regarder("sa destruction");
    }
}

/// C-133 : aucun verrou n'est tenu pendant qu'un contenu travaille (dessin, `prete`,
/// `peut_fermer`, `fermee`, sa destruction), ni pendant qu'egui demande une image ; fermée par
/// le logiciel comme par sa croix.
#[test]
fn aucun_verrou_pendant_un_contenu_ni_egui() {
    for croix in [false, true] {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let temoin = Temoin {
            autres: f.clone(),
            ouverte: Arc::default(),
            tenus: Trace::default(),
            appels: Arc::default(),
        };
        let pour_egui = temoin.clone();
        ctx.set_request_repaint_callback(move |_| pour_egui.regarder("une image demandée"));
        f.lier(Some(ctx.clone()));
        f.ouvrir("t", petite("Témoin"), temoin.clone());
        let partagee = verrou(&f.registre).fenetres.get("t").cloned();
        *verrou(&temoin.ouverte) = partagee;
        let _ = image(&ctx, &f);
        let _ = image(&ctx, &f);
        if croix {
            CROIX.with(|c| c.borrow_mut().push(id_de("t")));
        } else {
            f.fermer("t");
        }
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().clear());
        assert!(f.cles().is_empty(), "fermée");
        // Le contenu est détruit ici, par sa dernière poignée.
        let derniere = verrou(&temoin.ouverte).take();
        drop(derniere);
        assert!(temoin.appels.load(Ordering::Acquire) >= 7, "témoin pas appelé");
        let tenus = verrou(&temoin.tenus.0).clone();
        assert!(tenus.is_empty(), "verrous tenus : {tenus:?}");
    }
}

/// C-133 : fermer puis ouvrir la même clé avant que la fenêtre soit partie la garde ouverte ;
/// une fois ôtée, l'ouverture en fait une neuve. Jamais « déjà ouverte » pour une fenêtre
/// qui part.
#[test]
fn une_ouverture_pendant_la_fermeture_n_est_pas_perdue() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    f.ouvrir("x", petite("X"), Vide);
    let _ = image(&ctx, &f);
    let partagee = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
    let oter_si_voulu = || verrou(&f.registre).oter_si_voulu("x", &partagee);
    // Fermée, puis rouverte avant d'être ôtée : elle reste, et reste dessinée.
    f.fermer("x");
    assert!(!f.ouvrir("x", petite("X"), Vide), "encore là : pas neuve");
    assert!(!oter_si_voulu(), "ôtée malgré l'ouverture");
    let (dessinees, gardees) = image(&ctx, &f);
    assert_eq!(dessinees, vec![id_de("x")]);
    assert_eq!(gardees, vec![id_de("x")]);
    // Fermée et ôtée : l'ouverture suivante en fait une neuve.
    f.fermer("x");
    assert!(oter_si_voulu());
    assert!(f.ouvrir("x", petite("X"), Vide), "perdue : dite déjà ouverte");
    assert!(f.ouverte("x"));
    // Une fenêtre déjà remplacée n'emporte pas la neuve.
    verrou(&f.registre).oter("x", &partagee);
    assert!(f.ouverte("x"));
}

/// C-133 : une fenêtre en main (le fil des fenêtres la dessine) ne se prend pas deux fois, et
/// elle est rendue même si son contenu panique (la boucle relancée la retrouve).
#[test]
fn une_fenetre_en_main_est_rendue_meme_apres_une_panique() {
    sans_se_figer("en main", || {
        let f = Ouverte::neuve(petite("X"), Box::new(Vide), None);
        assert_eq!(f.avec(|_| f.avec(|_| ())), Some(None), "prise deux fois");
        let dessin = std::panic::AssertUnwindSafe(|| f.avec(|_| panic!("dessin (essai)")));
        assert!(std::panic::catch_unwind(dessin).is_err());
        assert_eq!(f.avec(|g| g.titre.clone()).as_deref(), Some("X"), "perdue");
    });
}
