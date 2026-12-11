//! C-135, C-143 : la boucle des fenêtres perdue puis relancée (un contexte egui neuf). Quand une
//! fenêtre fautive est fermée : `ic_coeur::gestes::secours` ; en vraies fenêtres :
//! `tests/boucle_relancee.rs`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::AtomicBool;

use super::garage::garer;
use super::verrous::sans_se_figer;
use super::*;

fn petite(titre: &str) -> Ouverture {
    Ouverture::new(titre, [100.0, 100.0])
}

fn sain(nom: &'static str, trace: &Trace) -> Essai {
    Essai {
        nom,
        trace: trace.clone(),
        fermer_a: None,
    }
}

/// Une image dans une boucle neuve, qu'un dessin fait perdre ou non ; vrai : elle est perdue.
fn boucle_neuve(f: &AutresFenetres) -> bool {
    let ctx = contexte();
    catch_unwind(AssertUnwindSafe(|| image(&ctx, f))).is_err()
}

/// C-135 : les fenêtres ouvertes sont refaites dans la boucle neuve comme à leur ouverture,
/// cachées, puis montrées, avec leur contenu ; les fenêtres gardées sont oubliées, sans être
/// montrées à egui.
#[test]
fn les_fenetres_ouvertes_sont_remontrees_les_gardees_oubliees() {
    let trace = Trace::default();
    let f = AutresFenetres::default();
    f.ouvrir("ouverte", petite("Ouverte"), sain("ouverte", &trace));
    let ctx = contexte();
    for _ in 0..3 {
        let _ = image(&ctx, &f);
    }
    assert!(!f.a_faire(), "montrée");
    verrou(&trace.0).clear();
    garer(&f, petite("X"));
    // La boucle relancée. La fenêtre gardée part : la création attend son départ.
    let ctx = contexte();
    let (dessinees, _) = image(&ctx, &f);
    assert!(dessinees.is_empty(), "{dessinees:?}");
    assert_eq!(f.gardees(), 0, "une fenêtre morte est encore gardée");
    assert!(f.ouverte("ouverte") && f.a_faire());
    std::thread::sleep(APRES_DESTRUCTION + std::time::Duration::from_millis(50));
    for _ in 0..2 {
        let (dessinees, _) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("ouverte")]);
    }
    assert!(!f.a_faire(), "remontrée");
    assert_eq!(
        *verrou(&trace.0),
        ["ouverte image 1 montrée false", "ouverte image 2 montrée true"]
    );
}

/// C-135 : recréée sous le titre que son contenu lui avait donné.
#[test]
fn une_fenetre_relancee_garde_son_titre() {
    struct Retitre;
    impl Contenu for Retitre {
        fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            if cadre.image == 1 && !cadre.montree {
                cadre.titre("Retitrée");
            }
        }
    }
    let f = AutresFenetres::default();
    f.ouvrir("x", petite("Avant"), Retitre);
    assert!(!boucle_neuve(&f));
    f.suivre_la_boucle(&contexte());
    let x = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
    let titres = x.avec(|g| (g.titre.clone(), g.ouverture.titre.clone(), g.images));
    assert_eq!(titres, Some(("Retitrée".into(), "Retitrée".into(), 0)));
}

/// Un contenu qui panique quand on le lui dit, et qui agit sur les fenêtres à chaque appel (figé
/// si un verrou était tenu). `toujours` : il panique aussi quand il se ferme et quand il est
/// détruit.
struct Fautif {
    autres: AutresFenetres,
    trace: Trace,
    en_faute: Arc<AtomicBool>,
    toujours: bool,
}

impl Fautif {
    fn appele(&self, ou: &str) {
        let _ = (self.autres.cles(), self.autres.ouverte("fautive"));
        verrou(&self.trace.0).push(ou.into());
        assert!(!self.toujours, "{ou} (essai)");
    }
}

impl Contenu for Fautif {
    fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
        assert!(!self.en_faute.load(Ordering::Acquire), "dessin (essai)");
    }
    fn peut_fermer(&mut self, _: bool) -> bool {
        self.appele("peut_fermer");
        true
    }
    fn fermee(&mut self, _: Option<Place>) {
        self.appele("fermee");
    }
}

impl Drop for Fautif {
    fn drop(&mut self) {
        self.appele("détruit");
    }
}

/// Ouvre une fenêtre fautive ; rend de quoi la guérir, et ce qui lui arrive.
fn ouvrir_fautive(f: &AutresFenetres, cle: &str, toujours: bool) -> (Arc<AtomicBool>, Trace) {
    let (en_faute, trace) = (Arc::new(AtomicBool::new(true)), Trace::default());
    let contenu = Fautif {
        autres: f.clone(),
        trace: trace.clone(),
        en_faute: en_faute.clone(),
        toujours,
    };
    assert!(f.ouvrir(cle, petite(cle), contenu));
    (en_faute, trace)
}

/// C-143 : la fenêtre qui fait perdre la boucle deux fois de suite est remontrée une fois, puis
/// fermée : son contenu l'apprend et il est détruit, hors de tout verrou ; ses paniques n'emportent
/// pas la boucle relancée ; les autres fenêtres restent.
#[test]
fn une_fenetre_fautive_est_fermee_a_la_deuxieme_perte() {
    sans_se_figer("fenêtre fautive", || {
        let f = AutresFenetres::default();
        let autre = Trace::default();
        f.ouvrir("autre", petite("Autre"), sain("autre", &autre));
        let (_, trace) = ouvrir_fautive(&f, "fautive", true);
        assert!(boucle_neuve(&f), "première perte");
        assert!(boucle_neuve(&f), "remontrée, deuxième perte");
        assert!(verrou(&trace.0).is_empty(), "encore ouverte");
        assert!(!boucle_neuve(&f), "fermée : la boucle tient");
        assert_eq!(f.cles(), ["autre"]);
        assert_eq!(*verrou(&trace.0), ["peut_fermer", "fermee", "détruit"]);
        assert_eq!(verrou(&autre.0).last().unwrap(), "autre image 1 montrée false");
    });
}

/// C-143 : une ouverture de la même clé, demandée avant que la fenêtre fautive soit fermée, prend
/// sa place (C-134).
#[test]
fn une_fenetre_fautive_laisse_la_place_a_celle_demandee() {
    sans_se_figer("fenêtre fautive, et une demande", || {
        let f = AutresFenetres::default();
        ouvrir_fautive(&f, "x", false);
        assert!(boucle_neuve(&f));
        let neuve = Trace::default();
        assert!(!f.ouvrir("x", petite("X"), sain("neuve", &neuve)), "déjà ouverte");
        assert!(boucle_neuve(&f));
        assert!(!boucle_neuve(&f));
        assert_eq!(*verrou(&neuve.0), ["neuve image 1 montrée false"]);
    });
}

/// C-143, « de suite » : le compte retombe quand une autre cause fait perdre la boucle, et quand
/// la fenêtre est rouverte.
#[test]
fn le_compte_d_une_fenetre_fautive_retombe() {
    sans_se_figer("compte d'une fenêtre fautive", || {
        // Une autre fenêtre fait perdre la boucle entre les deux.
        let f = AutresFenetres::default();
        let (a, _) = ouvrir_fautive(&f, "a", false);
        let (b, _) = ouvrir_fautive(&f, "b", false);
        assert!(boucle_neuve(&f), "a");
        a.store(false, Ordering::Release);
        assert!(boucle_neuve(&f), "b");
        a.store(true, Ordering::Release);
        assert!(boucle_neuve(&f), "a");
        b.store(false, Ordering::Release);
        a.store(false, Ordering::Release);
        assert!(!boucle_neuve(&f));
        assert_eq!(f.cles(), ["a", "b"], "ni l'une ni l'autre deux fois de suite");
        // Fermée, puis rouverte.
        a.store(true, Ordering::Release);
        assert!(boucle_neuve(&f), "a");
        f.fermer("a");
        a.store(false, Ordering::Release);
        assert!(!boucle_neuve(&f));
        ouvrir_fautive(&f, "a", false);
        assert!(boucle_neuve(&f), "a, rouverte");
        assert!(boucle_neuve(&f), "une perte : remontrée");
        assert_eq!(f.cles(), ["a", "b"]);
    });
}
