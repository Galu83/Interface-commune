//! C-144 : le journal ne reçoit jamais le message d'une panique composé pendant la marche : il peut
//! contenir un texte de l'utilisateur (une phrase affichée, une tranche de texte mal coupée). Son
//! lieu et l'étape y restent ; un message fixe, écrit d'avance dans le code, aussi.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;
use std::time::Instant;

use ic_coeur::gestes::secours::{EvenementPerte, Fin, PANIQUE_SIGNES, Perte, message_de_panique};

use crate::bords::fenetres::boucle::{Ouvreur, boucle_des_fenetres};
use crate::bords::fenetres::canal::{Reception, canal};
use crate::bords::fenetres::liens::{Demande, Liens};
use crate::bords::fenetres::supervision::{Supervise, cause_de_panique, superviser_les_fenetres};
use crate::sonde::retenir_les_paniques;

/// Ce que l'utilisateur a dicté.
const DICTE: &str = "éléphant tournesol";

/// Une fenêtre qui panique en citant ce qu'elle affiche.
fn dessiner(texte: &str) -> ! {
    panic!("phrase refusée : {texte}")
}

/// Rien de ce qui est dicté, mais de quoi trouver la panique.
#[track_caller]
fn sans_le_texte(ligne: &str) {
    for mot in ["phrase", "éléphant", "tournesol"] {
        assert!(!ligne.contains(mot), "« {mot} » est sorti : {ligne}");
    }
    assert!(ligne.contains("panique : message non noté, à "), "{ligne}");
    assert!(ligne.contains(".rs:"), "{ligne}");
}

#[derive(Default)]
struct Faux {
    notes: Vec<String>,
    secours: usize,
}

impl Ouvreur for Faux {
    fn surface(
        &mut self,
        _: &Reception,
        _: Option<Demande>,
    ) -> Result<Option<Demande>, (String, Option<Demande>)> {
        dessiner(DICTE)
    }

    fn parametres(&mut self, _: Option<String>) -> Result<(), String> {
        dessiner(DICTE)
    }

    fn secours(&mut self, _: &Demande) {
        self.secours += 1;
    }

    fn noter(&mut self, ligne: String) {
        self.notes.push(ligne);
    }
}

/// Ce que la boucle note quand elle reçoit cette demande, puis « Quitter ».
fn notes(d: Demande, impossible: bool) -> Vec<String> {
    retenir_les_paniques();
    let liens = Liens::default();
    liens.egui_impossible.store(impossible, Ordering::Release);
    let (envoi, reception) = canal();
    for d in [d, Demande::Quitter] {
        assert!(envoi.send(d).is_ok(), "demande perdue");
    }
    let mut faux = Faux::default();
    boucle_des_fenetres(&liens, &mut faux, &reception, Instant::now);
    faux.notes
}

/// « Fenêtre du volet et du petit menu perdue (…) ».
#[test]
fn la_fenetre_perdue() {
    let menu = Demande::Menu {
        icone: [0, 0, 16, 16],
        ancre: [8, 8],
        clic: Instant::now(),
    };
    // Le menu est redemandé à chaque recréation, jusqu'à la rafale.
    let notes = notes(menu, false);
    assert!(!notes.is_empty());
    for note in &notes {
        assert!(note.contains("perdue"), "{note}");
        sans_le_texte(note);
    }
}

/// « Fenêtre impossible à ouvrir (…) ».
#[test]
fn la_fenetre_impossible_a_ouvrir() {
    let notes = notes(Demande::Parametres(None), true);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("impossible à ouvrir"), "{notes:?}");
    sans_le_texte(&notes[0]);
}

/// « Fenêtres perdues (…) », pour un logiciel qui tient sa propre boucle.
#[test]
fn les_fenetres_supervisees() {
    #[derive(Default)]
    struct Logiciel(Vec<EvenementPerte>);
    impl Supervise for Logiciel {
        fn boucle(&mut self) -> Result<(), String> {
            dessiner(DICTE)
        }
        fn perdues(&mut self, e: &EvenementPerte) {
            self.0.push(e.clone());
        }
        fn attendre_un_clic(&mut self) -> bool {
            false
        }
        fn quitter(&self) -> bool {
            !self.0.is_empty()
        }
    }
    let mut logiciel = Logiciel::default();
    assert_eq!(superviser_les_fenetres(&mut logiciel, Instant::now), Fin::Quitter);
    let [e] = &logiciel.0[..] else {
        panic!("{:?}", logiciel.0)
    };
    sans_le_texte(&e.phrase());
    assert!(matches!(&e.perte, Perte::Panique(_)));
}

/// Rust cite lui-même le texte qu'une tranche coupe mal.
#[test]
#[expect(clippy::string_slice, reason = "la coupe ratée est l'objet de l'essai")]
fn une_tranche_mal_coupee() {
    retenir_les_paniques();
    let p = catch_unwind(AssertUnwindSafe(|| DICTE[..1].len())).expect_err("une lettre coupée");
    sans_le_texte(&cause_de_panique(&*p));
}

/// Un message fixe reste : il dit ce qui ne va pas, et ne contient que notre code.
#[test]
fn un_message_fixe_est_note() {
    retenir_les_paniques();
    let p = catch_unwind(|| panic!("contexte OpenGL perdu (essai)")).expect_err("une panique");
    let cause = cause_de_panique(&*p);
    assert!(
        cause.starts_with("panique : contexte OpenGL perdu (essai), à "),
        "{cause}"
    );
}

/// Un message fixe trop long, ou sur plusieurs lignes, est coupé et mis sur une ligne par le cœur
/// (`message_de_panique`) : la bibliothèque n'a pas sa propre longueur.
#[test]
fn un_message_fixe_long_est_coupe_par_le_coeur() {
    retenir_les_paniques();
    let long: &'static str = String::leak("fenêtre perdue (essai)\n".repeat(PANIQUE_SIGNES));
    let p = catch_unwind(|| std::panic::panic_any(long)).expect_err("une panique");
    let cause = cause_de_panique(&*p);
    let attendu = format!("panique : {}, à ", message_de_panique(long));
    assert!(cause.starts_with(&attendu), "{cause}");
    assert!(!cause.contains('\n'), "{cause}");
}
