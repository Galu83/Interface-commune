//! Le plantage, vu de près : ce que fait le crochet quand un verrou est pris, quand les noms à
//! cacher manquent, quand le fil « journal » est mort. Les vrais plantages, d'un vrai programme,
//! sont dans `tests/`.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use journal_commun_coeur::forme::NiveauDeLigne;

use super::outils::*;
use crate::journal::ARRET;
use crate::partage::{Depot, Ordre, Partage, Tour, attendre, verrou};
use crate::plantage::{ATTENTE, Accident, Fil, a_noter, ce_fil, secourir};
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
    let secours = lancer(move || secourir(&partage, &dit));
    // Le secours a repris ce qui attendait, et l'écrit : il arrive à la porte, après le fil.
    b.disque.porte.attendre_les(2);
    assert!(j.partage().vide());
    b.disque.porte.ouvrir();
    secours.finir("le secours");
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
    let secours = lancer(move || partage.secrets_patients(false, LONGTEMPS).is_some());
    b.bord.0.noms.ouvrir();
    assert!(secours.finir("le secours"));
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
    let secours = lancer(move || secourir(&partage, &accident(false)));
    b.bord.0.heure.attendre();
    j.cacher("Casque inventé").unwrap();
    // À son heure : `info` la demanderait, et attendrait derrière lui.
    j.noter_a(
        heure_du_pc(),
        NiveauDeLigne::Info,
        "essai",
        "Casque inventé branché",
    );
    b.bord.0.heure.ouvrir();
    // Le plantage écrit à son tour.
    b.disque.porte.attendre_les(2);
    b.disque.porte.ouvrir();
    secours.finir("le secours");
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
        NiveauDeLigne::Info,
        "essai",
        "après",
    );
    assert_eq!(reprises(), 0);
    // L'ordre fini, un message qui traîne n'empêche rien.
    assert!(matches!(p.prendre(LONGTEMPS), Tour::Depot(Depot::Message(_))));
    p.deposer(
        Cahier::Ordinaire,
        p.bord().heure(),
        NiveauDeLigne::Info,
        "essai",
        "encore",
    );
    assert_eq!(reprises(), 1);
}

/// Pendant qu'un plantage écrit ce qu'il a repris : le journal n'est pas vidé, et un ordre attend,
/// au plus [`ATTENTE`]. Le temps est arrêté : rien ne finit que l'essai ne l'ait voulu.
#[test]
fn le_secours_s_attend() {
    let b = Banc::new();
    b.bord.arreter_le_temps();
    let j = b.ouvrir();
    j.info("essai", "avant");
    vider(&j);
    let reprise = j.partage().reprendre(true, false, LONGTEMPS);
    assert!(!j.vider(Duration::ZERO), "le secours en cours");
    let lu = b.bord.lectures();
    assert!(j.effacer());
    // Deux lectures de l'heure au moins : le fil a pris l'ordre, et commencé d'attendre.
    b.bord.attendre_les_lectures(lu + 2);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[INFO] essai : avant"],
        "l'ordre n'a pas attendu"
    );
    // Au bout de son attente, il n'attend plus, même si le secours n'a pas fini.
    b.bord
        .avancer_jusqu_a(ATTENTE, "l'effacement", || b.lignes(JOURNAL).is_empty());
    drop(reprise);
    vider(&j);
    assert_eq!(b.lignes(JOURNAL), [""; 0]);
}

/// Sans plantage en cours, un ordre n'attend rien : le temps arrêté, il est suivi quand même.
#[test]
fn sans_secours_un_ordre_n_attend_pas() {
    let b = Banc::new();
    b.bord.arreter_le_temps();
    let j = b.ouvrir();
    j.info("essai", "avant");
    vider(&j);
    assert!(j.effacer());
    b.attendre("l'effacement", |b| b.lignes(JOURNAL).is_empty());
}

/// L'arrêt aussi attend, son instant ([`ARRET`]), qu'un plantage ait fini d'écrire.
#[test]
fn l_arret_attend_le_secours() {
    let b = Banc::new();
    b.bord.arreter_le_temps();
    let j = b.ouvrir();
    vider(&j);
    let reprise = j.partage().reprendre(true, false, LONGTEMPS);
    let autre = j.clone();
    let arret = lancer(move || autre.arreter());
    // Le fil a fini : l'arrêt, qui tenait la file en le demandant, a déjà lu l'heure ; il attend
    // le secours, et le temps arrêté ne le libère pas.
    attendre_la_fin(&j);
    assert!(!arret.fini(), "l'arrêt n'a pas attendu le secours");
    b.bord.avancer_de(ARRET);
    arret.finir("l'arrêt");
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
    let fil = lancer(move || {
        let _tenue = autre.partage().file.lock().unwrap();
        panic!("en tenant la file (voulu par l'essai)");
    });
    assert!(fil.issue("le fil qui plante").is_err());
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
    let fil = lancer(move || {
        let _tenu = autre.0.lock().unwrap();
        panic!("en tenant le verrou (voulu par l'essai)");
    });
    assert!(fil.issue("le fil qui plante").is_err());

    // Le temps arrêté : l'attente ne finit qu'à son terme, quand l'essai avance l'heure.
    let peu = Duration::from_millis(30);
    let montre = BordImpose::new();
    montre.arreter_le_temps();
    let (autre, sienne) = (Arc::clone(&m), montre.clone());
    let attente = lancer(move || *attendre(&autre.1, verrou(&autre.0), peu, &sienne, |fini| !*fini));
    // Elle lit l'heure avant chaque attente : un réveil pour rien, et elle se remet à attendre.
    for reveil in 0..5 {
        montre.attendre_les_lectures(2 + reveil);
        let _tenu = verrou(&m.0);
        m.1.notify_all();
    }
    montre.attendre_les_lectures(2 + 5);
    assert!(!attente.fini(), "l'attente s'est arrêtée trop tôt");
    montre.avancer_de(peu);
    assert!(!attente.finir("l'attente"), "rien ne l'a finie, sinon son terme");

    // Le signal attendu la finit, elle.
    let autre = Arc::clone(&m);
    let fil = lancer(move || {
        *verrou(&autre.0) = true;
        autre.1.notify_all();
    });
    let fini = *attendre(&m.1, verrou(&m.0), LONGTEMPS, &montre, |fini| !*fini);
    assert!(fini, "l'attente s'est arrêtée trop tôt");
    fil.finir("le signal");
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
    // La file tenue ici ; le secours l'essaie sur un autre fil.
    let file = verrou(&j.partage().file);
    let lu = b.bord.lectures();
    let partage = Arc::clone(j.partage());
    let secours = lancer(move || partage.reprendre(true, true, LONGTEMPS).messages.len());
    // Deux lectures de l'heure au moins (il la lit en commençant, puis après chaque essai) : il a
    // essayé la file. Elle tenue, il ne rend pas la main : il n'a pas renoncé.
    b.bord.attendre_les_lectures(lu + 2);
    assert!(!secours.fini(), "le secours a renoncé");
    drop(file);
    assert_eq!(secours.finir("le secours"), 1);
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

/// Le fil « journal » se fait connaître du crochet de plantage dès son début : c'est ainsi que le
/// crochet sait que c'est lui qui plante, et ne l'attend pas. Un autre fil, non.
#[test]
fn le_fil_journal_se_fait_connaitre_du_crochet() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "un");
    vider(&j);
    assert_eq!(*b.bord.0.fil_journal.lock().unwrap(), Some(Fil::Journal));
    assert_eq!(ce_fil(), Fil::Autre);
}

/// Ce que le crochet fait du plantage de chaque fil : celui du fil « journal » est le sien (il ne
/// s'attend pas lui-même), celui d'un autre fil non ; celui du fil de secours n'est pas noté.
#[test]
fn le_crochet_sait_qui_plante() {
    assert_eq!(a_noter(Fil::Journal), Some(true));
    assert_eq!(a_noter(Fil::Autre), Some(false));
    assert_eq!(a_noter(Fil::Secours), None);
}
