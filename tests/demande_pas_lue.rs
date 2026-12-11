//! C-130 : une demande d'ouverture que le fil des fenêtres ne lit pas laisse une trace au
//! journal (sans fenêtre : le canal des demandes et la sonde seulement).
//!
//! Le défaut vu sur un PC : après des heures de marche, les clics sur l'icône étaient notés par
//! la sonde, puis plus rien ne s'ouvrait et le journal ne disait plus rien. Le fil des fenêtres,
//! au repos (C-126), n'était plus surveillé : une demande qu'il ne lisait pas restait invisible.
//! Ici, un faux fil des fenêtres se dit au repos et ne lit jamais ses demandes :
//! - la sonde le surveille de nouveau dès qu'une demande lui est envoyée, et le dit bloqué
//!   avec sa dernière étape (avant : aucune ligne, jamais) ;
//! - le clic suivant, plus de [`DEMANDE_OUBLIEE`] après, note la demande pas lue, une fois.

use std::time::{Duration, Instant};

use interface_commune::fenetres::{DEMANDE_OUBLIEE, canal};
use interface_commune::sonde;

mod faux_fil;

use faux_fil::{ETAPE, FauxFil, volet};

#[test]
fn une_demande_pas_lue_est_notee() {
    let (demandes, reception) = canal();
    let fil = FauxFil::lancer();

    // Au repos, rien n'est dit, même longtemps.
    std::thread::sleep(Duration::from_millis(1_000));
    assert_eq!(fil.lignes("« fenêtres »"), Vec::<String>::new());

    // Un clic : la demande part, et n'est jamais lue.
    let envoi = Instant::now();
    demandes.send(volet()).expect("envoi");
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(false));
    let bloque = loop {
        if let Some(l) = fil.lignes("« fenêtres » ne répond plus").pop() {
            break l;
        }
        assert!(
            envoi.elapsed() < Duration::from_secs(5),
            "le fil qui ne lit pas sa demande n'est pas dit bloqué : {:?}",
            fil.lignes("")
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(bloque.contains(ETAPE), "{bloque}");

    // Le clic suivant, plus de 3 s après : la demande pas lue est notée, une fois.
    std::thread::sleep(DEMANDE_OUBLIEE.saturating_sub(envoi.elapsed()) + Duration::from_millis(50));
    demandes.send(volet()).expect("envoi");
    demandes.send(volet()).expect("envoi");
    let pas_lues = fil.lignes("pas lue(s) par la fenêtre du volet");
    assert_eq!(pas_lues.len(), 1, "{pas_lues:?}");
    assert!(
        pas_lues[0].starts_with("Fenêtres : 1 demande(s) d'ouverture pas lue(s)")
            && pas_lues[0].contains("fil des fenêtres au travail")
            && pas_lues[0].contains(&format!("« {ETAPE} »")),
        "{pas_lues:?}"
    );
    assert!(reception.attente().is_some_and(|a| a >= DEMANDE_OUBLIEE));
}
