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

#![allow(clippy::expect_used)]

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use interface_commune::fenetres::{DEMANDE_OUBLIEE, Demande, Liens, canal};
use interface_commune::sonde;

fn volet() -> Demande {
    Demande::Volet {
        icone: [10, 10, 34, 34],
        clic: Instant::now(),
    }
}

#[test]
fn une_demande_pas_lue_est_notee() {
    // Une surveillance rapide : un tour toutes les 100 ms, bloqué après 500 ms.
    sonde::regler(sonde::Delais {
        pas: Duration::from_millis(100),
        blocage: Duration::from_millis(500),
    });
    let journal: Arc<Mutex<Vec<String>>> = Arc::default();
    let j = journal.clone();
    sonde::brancher_le_journal(move |l| j.lock().expect("verrou").push(l));
    let lignes = || journal.lock().expect("verrou").clone();

    let (demandes, reception) = canal();
    // Le faux fil des fenêtres : inscrit, au repos, il ne lit jamais ses demandes.
    let (pret, est_pret) = mpsc::channel();
    let (fin, finir) = mpsc::channel::<()>();
    let fil = std::thread::spawn(move || {
        let _surveille = sonde::inscrire("fenêtres", Some(Box::new(|| {})));
        sonde::etape("volet : début de l'image");
        sonde::au_repos();
        let _ = pret.send(());
        let _ = finir.recv();
        drop(reception);
    });
    est_pret.recv().expect("fil prêt");
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(true));

    // Au repos, rien n'est dit, même longtemps.
    std::thread::sleep(Duration::from_millis(1_000));
    assert!(
        !lignes().iter().any(|l| l.contains("« fenêtres »")),
        "{:?}",
        lignes()
    );

    // C-133 : une fenêtre à ouvrir, fermer ou redessiner est aussi du travail (avant : si ce
    // réveil se perdait, la sonde ne demandait plus qu'un signe de vie, C-132).
    Liens::default().autres.redessiner();
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(false));

    // Un clic : la demande part, et n'est jamais lue.
    let envoi = Instant::now();
    demandes.send(volet()).expect("envoi");
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(false));
    let debut = Instant::now();
    while !lignes().iter().any(|l| l.contains("« fenêtres » ne répond plus")) {
        assert!(
            debut.elapsed() < Duration::from_secs(5),
            "le fil qui ne lit pas sa demande n'est pas dit bloqué : {:?}",
            lignes()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let bloque = lignes()
        .into_iter()
        .find(|l| l.contains("« fenêtres » ne répond plus"))
        .expect("ligne");
    assert!(bloque.contains("volet : début de l'image"), "{bloque}");

    // Le clic suivant, plus de 3 s après : la demande pas lue est notée, une fois.
    std::thread::sleep(DEMANDE_OUBLIEE.saturating_sub(envoi.elapsed()) + Duration::from_millis(50));
    demandes.send(volet()).expect("envoi");
    demandes.send(volet()).expect("envoi");
    let pas_lues: Vec<String> = lignes()
        .into_iter()
        .filter(|l| l.contains("pas lue(s) par la fenêtre du volet"))
        .collect();
    assert_eq!(pas_lues.len(), 1, "{pas_lues:?}");
    assert!(
        pas_lues[0].starts_with("Fenêtres : 1 demande(s) d'ouverture pas lue(s)")
            && pas_lues[0].contains("fil des fenêtres au travail")
            && pas_lues[0].contains("« volet : début de l'image »"),
        "{pas_lues:?}"
    );

    let _ = fin.send(());
    fil.join().expect("fil");
}
