//! Le plantage, vu de près : ce que fait le crochet quand un verrou est pris, quand les noms à
//! cacher manquent, quand le fil « journal » est mort. Les vrais plantages, d'un vrai programme,
//! sont dans `tests/`.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use journal_commun_coeur::forme::Niveau;

use super::outils::*;
use crate::partage::{Depot, Ordre, Partage, Tour, attendre, verrou};
use crate::plantage::{ATTENTE, Accident, secourir};
use crate::plume::Cahier;

fn accident(le_sien: bool) -> Accident {
    Accident {
        fichier: r"crates\essai\src\moteur.rs".into(),
        ligne: 12,
        message: "index 3 de `le mot dicté` refusé à POSTE-INVENTE".into(),
        le_sien,
    }
}

/// La ligne entière, sans le texte cité ni les noms.
fn entiere(ligne: &str) -> bool {
    ligne.starts_with("[ERREUR] journal : plantage, moteur.rs:12, index 3 de `…` refusé à <nom#")
}

/// Le disque ne répond plus, le fil « journal » est bloqué dessus : ce qui attendait est repris,
/// et part avant le plantage.
#[test]
fn ce_qui_attend_s_ecrit_avant_le_plantage() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.info("essai", "qui attend, un");
    j.info("essai", "qui attend, deux");
    let partage = Arc::clone(j.partage());
    let dit = accident(false);
    let secours = spawn(move || secourir(&partage, &dit));
    attendre_la_file(&j);
    b.disque.porte.ouvrir();
    secours.join().unwrap();
    vider(&j);
    let lignes = b.lignes(JOURNAL);
    let place = |quoi: &dyn Fn(&str) -> bool| lignes.iter().position(|l| quoi(l)).unwrap();
    let un = place(&|l| l.ends_with("un"));
    let deux = place(&|l| l.ends_with("deux"));
    assert!(un < deux && deux < place(&entiere), "{lignes:?}");
    // « Signaler » le montrera.
    assert!(j.rapport("").contains("plantage, moteur.rs:12"));
}

/// Les noms à cacher pas encore connus : son lieu seulement, et rien de ce qui attendait.
#[test]
fn sans_les_noms_a_cacher_le_lieu_seulement() {
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    b.bord.0.noms.attendre();
    j.info("essai", "qui attend");
    j.info("essai", "qui attend aussi");
    secourir(j.partage(), &accident(false));
    assert_eq!(
        b.lignes(JOURNAL),
        [
            "[ATTENTION] journal : 2 lignes attendent encore d'être écrites",
            "[ERREUR] journal : plantage, moteur.rs:12",
        ]
    );
    // Le plantage était rattrapé : rien n'est perdu, ni l'ordre changé.
    b.bord.0.noms.ouvrir();
    j.info("essai", "la suite");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL)[2..],
        [
            "[INFO] essai : qui attend",
            "[INFO] essai : qui attend aussi",
            "[INFO] essai : la suite",
        ]
    );
}

/// Les noms arrivent pendant le plantage : il les attend un instant, et dit tout.
#[test]
fn les_noms_a_cacher_s_attendent_un_instant() {
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    b.bord.0.noms.attendre();
    j.info("essai", "qui attend");
    let partage = Arc::clone(j.partage());
    let secours = spawn(move || partage.secrets_patients(false, LONGTEMPS).is_some());
    b.bord.0.noms.ouvrir();
    assert!(secours.join().unwrap());
    // Le fil « journal » qui plante, lui, n'attend que le verrou : c'est lui qui les apprend.
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    assert!(j.partage().secrets_patients(true, LONGTEMPS).is_none());
    b.bord.0.noms.ouvrir();
}

/// Un nom caché pendant que le plantage attend le fil « journal », puis une ligne qui le contient :
/// ce nom n'est pas écrit en clair.
#[test]
fn un_nom_cache_pendant_le_plantage_est_cache() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    let partage = Arc::clone(j.partage());
    // Le plantage s'arrête à l'heure, qu'il lit une fois su ce qu'il faut cacher, et avant de
    // reprendre la file.
    b.bord.0.heure.fermer();
    let secours = spawn(move || secourir(&partage, &accident(false)));
    b.bord.0.heure.attendre();
    j.cacher("Casque inventé").unwrap();
    // À son heure : `info` la demanderait, et attendrait derrière lui.
    j.noter_a(heure_du_pc(), Niveau::Info, "essai", "Casque inventé branché");
    b.bord.0.heure.ouvrir();
    // Le plantage écrit à son tour.
    b.disque.porte.attendre_les(2);
    b.disque.porte.ouvrir();
    secours.join().unwrap();
    vider(&j);
    let lignes = b.lignes(JOURNAL);
    assert!(lignes.iter().any(|l| l.ends_with("> branché")), "{lignes:?}");
    assert!(!b.disque.tout().contains("Casque"), "{lignes:?}");
}

/// Rien ne passe devant un ordre : une ligne notée après « Effacer » ne part pas avec le plantage,
/// pour être effacée ensuite.
#[test]
fn rien_ne_passe_devant_un_ordre() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.allumer_detaille(ALLUME);
    j.info("essai", "après un ordre");
    let reprise = j.partage().reprendre(true, true, LONGTEMPS);
    assert!(reprise.messages.is_empty());
    assert_eq!(reprise.restent, 1);
    drop(reprise);
    assert!(j.effacer());
    j.info("essai", "après l'effacement");
    assert!(j.partage().reprendre(true, true, LONGTEMPS).messages.is_empty());
    b.disque.porte.ouvrir();
    vider(&j);
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : après l'effacement"]);
}

/// Ni devant un ordre déjà commencé, qui traîne.
#[test]
fn rien_ne_passe_devant_un_ordre_commence() {
    let b = Banc::new();
    let reglages = b.reglages();
    let noms = reglages.accepter().unwrap();
    // Sans fil « journal » : c'est l'essai qui tient son rôle.
    let p = Partage::new(reglages, noms, Arc::new(Le(Arc::clone(&b.disque))));
    let reprises = || p.reprendre(true, false, Duration::ZERO).messages.len();
    assert!(p.ordonner(Ordre::Effacer));
    assert!(matches!(p.prendre(LONGTEMPS), Tour::Depot(Depot::Ordre(_))));
    p.deposer(
        Cahier::Ordinaire,
        p.bord().heure(),
        Niveau::Info,
        "essai",
        "après",
    );
    assert_eq!(reprises(), 0);
    // L'ordre fini, un message qui traîne n'empêche rien.
    assert!(matches!(p.prendre(LONGTEMPS), Tour::Depot(Depot::Message(_))));
    p.deposer(
        Cahier::Ordinaire,
        p.bord().heure(),
        Niveau::Info,
        "essai",
        "encore",
    );
    assert_eq!(reprises(), 1);
}

/// Pendant qu'un plantage écrit ce qu'il a repris : le journal n'est pas vidé, et un ordre attend.
#[test]
fn le_secours_s_attend() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "avant");
    vider(&j);
    let reprise = j.partage().reprendre(true, false, LONGTEMPS);
    let depart = Instant::now();
    assert!(!j.vider(Duration::from_millis(20)));
    assert!(depart.elapsed() >= Duration::from_millis(20), "vider a attendu");
    let depart = Instant::now();
    assert!(j.effacer());
    assert!(!j.vider(Duration::from_millis(100)));
    // Au bout d'une seconde, il n'attend plus : un PC trop lent n'est pas un défaut.
    let attendu = b.lignes(JOURNAL).len() == 1;
    assert!(attendu || depart.elapsed() >= ATTENTE, "l'ordre n'a pas attendu");
    drop(reprise);
    vider(&j);
    assert_eq!(b.lignes(JOURNAL), [""; 0]);
}

/// Sans plantage en cours, un ordre n'attend rien.
#[test]
fn sans_secours_un_ordre_n_attend_pas() {
    let b = Banc::new();
    let j = b.ouvrir();
    vider(&j);
    let depart = Instant::now();
    assert!(j.effacer());
    vider(&j);
    assert!(depart.elapsed() < ATTENTE, "l'ordre a attendu un secours absent");
}

/// L'arrêt aussi attend, son instant, qu'un plantage ait fini d'écrire.
#[test]
fn l_arret_attend_le_secours() {
    let b = Banc::new();
    let j = b.ouvrir();
    let reprise = j.partage().reprendre(true, false, LONGTEMPS);
    let depart = Instant::now();
    j.arreter();
    assert!(depart.elapsed() >= Duration::from_millis(150));
    drop(reprise);
}

/// Le disque refuse ce qu'un plantage écrit : c'est compté, et dit plus tard.
#[test]
fn ce_que_le_disque_refuse_au_plantage_se_compte() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.partage().file.lock().unwrap().perdus = 3;
    b.disque.refuser(Action::Ajouter);
    secourir(j.partage(), &accident(false));
    b.disque.accepter(Action::Ajouter);
    j.info("essai", "enfin");
    vider(&j);
    // Le plantage lui-même compte.
    assert_eq!(
        b.lignes(JOURNAL),
        ["[INFO] essai : enfin", "[ATTENTION] journal : 4 lignes perdues"]
    );
}

/// La file est prise par le fil qui plante : on n'attend pas sans fin, et le plantage s'écrit.
#[test]
fn la_file_prise_n_empeche_pas_d_ecrire_le_plantage() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "avant");
    vider(&j);
    let tenue = j.partage().file.lock().unwrap();
    secourir(j.partage(), &accident(false));
    drop(tenue);
    let lignes = b.lignes(JOURNAL);
    assert_eq!(lignes.len(), 2);
    assert!(entiere(&lignes[1]), "{lignes:?}");
}

/// Un fil a planté en tenant la file : elle sert encore.
#[test]
fn une_file_empoisonnee_sert_encore() {
    let b = Banc::new();
    let j = b.ouvrir();
    let autre = j.clone();
    let fil = spawn(move || {
        let _tenue = autre.partage().file.lock().unwrap();
        panic!("en tenant la file (voulu par l'essai)");
    });
    assert!(fil.join().is_err());
    j.info("essai", "la suite");
    vider(&j);
    secourir(j.partage(), &accident(false));
    assert_eq!(b.lignes(JOURNAL).len(), 2);
}

/// Un verrou empoisonné n'écourte aucune attente : un réveil pour rien, et elle reprend ; sans
/// réveil, elle va jusqu'au bout de son temps.
#[test]
fn un_verrou_empoisonne_s_attend_jusqu_au_bout() {
    let m = Arc::new((Mutex::new(false), Condvar::new()));
    let autre = Arc::clone(&m);
    let fil = spawn(move || {
        let _tenu = autre.0.lock().unwrap();
        panic!("en tenant le verrou (voulu par l'essai)");
    });
    assert!(fil.join().is_err());

    let peu = Duration::from_millis(30);
    let depart = Instant::now();
    let montre = BordImpose::new();
    drop(attendre(&m.1, verrou(&m.0), peu, &montre, |fini| !*fini));
    assert!(depart.elapsed() >= peu);

    let autre = Arc::clone(&m);
    let fil = spawn(move || {
        for _ in 0..5 {
            sleep(peu);
            autre.1.notify_all();
        }
        *verrou(&autre.0) = true;
        autre.1.notify_all();
    });
    let fini = *attendre(&m.1, verrou(&m.0), LONGTEMPS, &montre, |fini| !*fini);
    assert!(fini, "l'attente s'est arrêtée trop tôt");
    fil.join().unwrap();
}

/// Le fil « journal » est mort pour de bon : ce qui a été perdu est dit, et le plantage écrit.
#[test]
fn le_fil_mort_n_empeche_pas_d_ecrire_le_plantage() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.plante.store(2, Ordering::SeqCst);
    for quoi in ["un", "deux", "trois"] {
        j.info("essai", quoi);
    }
    attendre_la_fin(&j);
    secourir(j.partage(), &accident(true));
    let lignes = b.lignes(JOURNAL);
    assert_eq!(lignes[0], "[ATTENTION] journal : 3 lignes perdues");
    assert!(entiere(&lignes[1]), "{lignes:?}");
}

/// Le fil « journal » plante : son propre crochet ne l'attend pas, lui.
#[test]
fn le_fil_journal_qui_plante_ne_s_attend_pas_lui_meme() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui pendant lequel il plante");
    b.disque.porte.attendre();
    j.info("essai", "qui attend");
    // L'attendre serait sans fin : il est retenu par la porte.
    let depart = Instant::now();
    let reprise = j.partage().reprendre(true, true, LONGTEMPS);
    assert!(depart.elapsed() < LONGTEMPS);
    assert_eq!(reprise.messages.len(), 1);
    b.disque.porte.ouvrir();
}

/// La file tenue un instant par un autre fil : le secours attend son tour, sans renoncer aussitôt.
#[test]
fn le_secours_attend_une_file_tenue_un_instant() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.info("essai", "qui attend");
    let partage = Arc::clone(j.partage());
    let (pris, est_pris) = std::sync::mpsc::channel();
    let tient = spawn(move || {
        let _file = verrou(&partage.file);
        pris.send(()).unwrap();
        sleep(Duration::from_millis(50));
    });
    est_pris.recv().unwrap();
    let reprise = j.partage().reprendre(true, true, LONGTEMPS);
    assert_eq!(reprise.messages.len(), 1);
    drop(reprise);
    tient.join().unwrap();
    b.disque.porte.ouvrir();
}

/// Un logiciel qui plante sans cesse : dix plantages notés, les autres comptés, et dits.
#[test]
fn des_plantages_en_rafale_se_comptent() {
    let b = Banc::new();
    let j = b.ouvrir();
    let admis = || j.partage().admettre_un_plantage(LONGTEMPS);
    assert_eq!((0..47).filter(|_| admis()).count(), 10);
    j.info("essai", "un");
    vider(&j);
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : un"]);
    b.bord.avancer(2);
    j.info("essai", "deux");
    vider(&j);
    let dit = "[ERREUR] journal : 37 autres plantages, non notés";
    assert_eq!(b.lignes(JOURNAL)[1..], [dit, "[INFO] essai : deux"]);
    // À l'arrêt aussi.
    assert_eq!((0..11).filter(|_| admis()).count(), 10);
    j.arreter();
    attendre_la_fin(&j);
    assert_eq!(
        b.lignes(JOURNAL)[3..],
        ["[ERREUR] journal : 1 autre plantage, non noté"]
    );
}
