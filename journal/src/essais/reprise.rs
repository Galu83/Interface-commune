//! Reprendre un journal abîmé ou tenu par un autre programme, et le relire pour un rapport.

use std::sync::atomic::Ordering;

use super::outils::*;
use crate::journal::RELECTURE;

/// Une ligne à nous, et une fin de ligne.
const LIGNE: &str = "2001-02-03 04:05:06,007 [INFO] essai : d'avant\n";

/// Une coupure de courant a abîmé la dernière ligne : le journal n'est pas perdu pour autant, et
/// la suite s'écrit proprement.
#[test]
fn une_derniere_ligne_abimee_ne_perd_pas_le_journal() {
    for fin in [
        "2001-02",
        "\0\0\0\0",
        "2001-02-03 04:05:06,007 [INFO] essai : cou",
    ] {
        let b = Banc::new();
        b.disque.poser(JOURNAL, &format!("{EN_TETE}{LIGNE}{fin}"));
        b.disque.poser(COPIES[0], EN_TETE);
        *b.disque.adopte.lock().unwrap() = true;
        let j = b.principal();
        j.info("essai", "la suite");
        vider(&j);
        let suite = LIGNE.replace("d'avant", "la suite");
        assert_eq!(
            b.disque.texte(JOURNAL),
            Some(format!("{EN_TETE}{LIGNE}{suite}")),
            "{fin:?}"
        );
        assert_eq!(b.disque.noms(), [JOURNAL, COPIES[0]]);
        assert!(b.declare().is_some());
    }
    // La première ligne n'a pas eu le temps de s'écrire.
    for debut in ["\0\0\0", "Journal de E"] {
        let b = Banc::new();
        b.disque.poser(JOURNAL, debut);
        let j = b.principal();
        j.info("essai", "la suite");
        vider(&j);
        assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : la suite"], "{debut:?}");
        assert_eq!(b.disque.noms(), [JOURNAL]);
    }
}

/// Un autre programme tient la fin abîmée : on n'y revient (une seconde d'attente chaque fois)
/// qu'une fois par minute, ou quand le fichier est effacé.
#[test]
fn une_fin_abimee_tenue_ailleurs_ne_retient_pas_chaque_ligne() {
    let b = Banc::new();
    // Le temps arrêté : la minute ne passe que quand l'essai l'avance.
    b.bord.arreter_le_temps();
    b.disque.poser(JOURNAL, &format!("{EN_TETE}2001-02"));
    b.disque.refuser(Action::Reprendre);
    let j = b.ouvrir();
    let reprises = || b.disque.reprises.load(Ordering::SeqCst);
    for attendues in [1, 2] {
        for _ in 0..4 {
            j.info("essai", "perdu");
            vider(&j);
        }
        assert_eq!(reprises(), attendues);
        b.bord.avancer(2);
    }
    b.disque.accepter(Action::Reprendre);
    j.info("essai", "enfin");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[ATTENTION] journal : 8 lignes perdues", "[INFO] essai : enfin"]
    );

    // Effacé : la perte se dit dans le journal neuf, dès l'effacement fini, avant la suite.
    b.disque.poser(JOURNAL, &format!("{EN_TETE}2001-02"));
    b.disque.refuser(Action::Reprendre);
    j.info("essai", "perdu");
    vider(&j);
    assert!(j.effacer());
    vider(&j);
    j.info("essai", "neuf");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[ATTENTION] journal : 1 ligne perdue", "[INFO] essai : neuf"]
    );
}

/// Le fichier d'une ancienne version, sans fin de ligne : rien n'en est retiré.
#[test]
fn la_fin_d_un_fichier_etranger_reste() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, "une ligne d'avant");
    let j = b.ouvrir();
    j.info("essai", "la suite");
    vider(&j);
    let texte = b.disque.texte(JOURNAL).unwrap();
    assert!(texte.starts_with("une ligne d'avant\n2001-"), "{texte}");
}

/// Un antivirus tient le journal : on ajoute ses lignes, sans rien effacer, mettre de côté, tourner
/// ni déclarer ; et on réessaie.
#[test]
fn un_journal_tenu_ailleurs_n_est_pas_un_journal_inconnu() {
    let b = Banc::new();
    let plein = format!("{EN_TETE}{}", LIGNE.repeat(1024 * 1024 / LIGNE.len() + 1));
    b.disque.poser(JOURNAL, &plein);
    b.disque.poser(COPIES[0], "une copie d'avant");
    b.disque.tenus.lock().unwrap().insert(JOURNAL);
    let j = b.principal();
    j.info("essai", "ajoutée");
    vider(&j);
    assert!(b.disque.texte(JOURNAL).unwrap().ends_with("ajoutée\n"));
    assert_eq!(b.disque.noms(), [JOURNAL, COPIES[0]]);
    assert_eq!(b.disque.texte(COPIES[0]).as_deref(), Some("une copie d'avant"));
    assert_eq!(b.declare(), None);
    assert!(!*b.disque.adopte.lock().unwrap());
    assert!(j.rapport("").ends_with("(le journal n'a pas pu être relu)\n"));

    b.disque.tenus.lock().unwrap().clear();
    b.bord.avancer(2);
    j.info("essai", "réveil");
    vider(&j);
    assert!(b.declare().is_some());
    assert!(*b.disque.adopte.lock().unwrap());
    // La copie d'avant est partie, celle-ci est le journal plein.
    assert!(b.disque.texte(COPIES[0]).unwrap().starts_with(EN_TETE));
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : réveil"]);
}

/// Effacé, le journal tenu ailleurs est de nouveau à nous : il se déclare, et ne se rouvre plus.
#[test]
fn un_journal_tenu_ailleurs_puis_efface_est_a_nous() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, "une ligne d'avant");
    b.disque.tenus.lock().unwrap().insert(JOURNAL);
    let j = b.principal();
    vider(&j);
    assert_eq!(b.declare(), None);
    assert!(j.effacer());
    vider(&j);
    assert!(b.declare().is_some());
    // Toujours tenu : le rouvrir le dirait illisible, et retirerait la déclaration.
    b.bord.avancer(2);
    j.info("essai", "réveil");
    vider(&j);
    assert!(b.declare().is_some());
}

/// Un sel neuf vient du hasard de Windows ; à défaut, de Rust, sur ses seize octets.
#[test]
fn un_sel_neuf_vient_du_hasard() {
    let bord = BordImpose::new();
    assert_eq!(crate::sel::neuf(&bord), *b"un sel d'essai !");
    bord.0
        .sans_hasard
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let (un, deux) = (crate::sel::neuf(&bord), crate::sel::neuf(&bord));
    assert_ne!(un, deux);
    assert!(un[..8] != [0; 8] && un[8..] != [0; 8], "{un:?}");
}

/// Le sel tenu par un antivirus n'est pas remplacé.
#[test]
fn un_sel_tenu_ailleurs_est_garde() {
    let b = Banc::new();
    let sel = Some(crate::sel::ecrire([7; 16]));
    b.disque.sel.lock().unwrap().clone_from(&sel);
    b.disque.tenus.lock().unwrap().insert("journal-sel");
    let j = b.ouvrir();
    j.info("essai", "un");
    vider(&j);
    assert_eq!(*b.disque.sel.lock().unwrap(), sel);
}

/// Le rapport relit les fichiers : ce qu'un autre programme vient d'effacer n'y est plus, ce qu'il
/// vient d'écrire y est.
#[test]
fn le_rapport_suit_ce_que_fait_un_autre_programme() {
    let b = Banc::new();
    let (un, deux) = (b.principal(), b.ouvrir());
    un.info("essai", "de un");
    deux.info("essai", "de deux");
    vider(&deux);
    assert!(un.rapport("").contains("de deux"));
    assert!(un.effacer());
    vider(&un);
    let rapport = deux.rapport("");
    assert!(rapport.ends_with("(aucune)\n"), "{rapport}");
    un.info("essai", "de nouveau");
    vider(&un);
    assert!(deux.rapport("").contains("de nouveau"));
}

/// Le rapport attend un instant ([`RELECTURE`]) ce qui n'est pas encore écrit, et n'attend pas sans
/// fin. Le temps est arrêté : l'attente ne finit que quand l'essai le veut.
#[test]
fn le_rapport_attend_un_instant() {
    let b = Banc::new();
    b.bord.arreter_le_temps();
    let j = b.ouvrir();
    vider(&j);
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    // Le rapport commence d'attendre (il lit l'heure au moins une fois, la file tenue) ; puis le
    // disque répond.
    let lu = b.bord.lectures();
    let autre = j.clone();
    let rapport = lancer(move || autre.rapport(""));
    b.bord.attendre_les_lectures(lu + 1);
    b.disque.porte.ouvrir();
    assert!(rapport.finir("le rapport").contains("celui qui bloque"));

    // Le disque ne répond plus : à son terme, il rend la main sans la ligne. Le fil du rapport se
    // dit fini, puis lit l'heure : l'essai l'apprend sans délai.
    b.disque.porte.fermer();
    j.info("essai", "le second qui bloque");
    b.disque.porte.attendre();
    let autre = j.clone();
    let rapport = b.bord.lancer(move || autre.rapport(""));
    b.bord
        .avancer_jusqu_a(RELECTURE, "la fin du rapport", || rapport.fini());
    let texte = rapport.finir("le second rapport");
    assert!(
        texte.contains("celui qui bloque") && !texte.contains("le second"),
        "{texte}"
    );
    b.disque.porte.ouvrir();
}

/// Un fil de l'essai se dit fini avant de lire l'heure en finissant : qui avance le temps jusqu'à
/// sa fin ne voit jamais la lecture sans la fin, et n'attend pas une lecture qui ne viendra plus.
#[test]
fn un_fil_d_essai_se_dit_fini_avant_de_lire_l_heure() {
    let montre = BordImpose::new();
    montre.arreter_le_temps();
    let porte = std::sync::Arc::new(Porte::ouverte());
    porte.fermer();
    let sienne = std::sync::Arc::clone(&porte);
    let fil = montre.lancer(move || sienne.passer());
    porte.attendre();
    let lu = montre.lectures();
    assert!(!fil.fini(), "fini avant d'avoir passé la porte");
    porte.ouvrir();
    montre.attendre_les_lectures(lu + 1);
    assert!(fil.fini(), "l'heure lue avant la fin dite");
    fil.finir("le fil");
}

/// Le journal vient de tourner : la copie complète le rapport.
#[test]
fn le_rapport_relit_la_copie_au_besoin() {
    let b = Banc::new();
    *b.disque.adopte.lock().unwrap() = true;
    let mut copie = EN_TETE.to_string();
    for n in 0..250 {
        copie.push_str(&LIGNE.replace("d'avant", &format!("ligne {n}")));
    }
    b.disque.poser(COPIES[0], &copie);
    let j = b.principal();
    j.info("essai", "la dernière");
    vider(&j);
    let relues = b.relues();
    assert_eq!(relues.len(), 200);
    assert!(relues[0].ends_with("ligne 51") && relues[199].ends_with("la dernière"));
    // Une copie qui n'est pas à nous, non.
    b.disque.poser(COPIES[0], "une ligne d'avant\n");
    assert_eq!(b.relues().len(), 1);
}
