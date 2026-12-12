//! La tenue des fichiers : un cas par ligne de tableau.

use std::time::Duration;

use journal_commun_coeur::nettoyage::Nettoye;
use journal_commun_coeur::tenue::{
    ANCIEN_GARDE, ContenuLu, DETAILLE_SECONDES, Ecriture, Noms, Operation, OuvertureDuJournal,
    PertesDuJournal, Raccord, TAILLE_LIMITE, TAILLE_MAX, avant_d_ecrire, detaille, effacer,
    eteindre_detaille, ouvrir, reconnaitre, reprendre, sans_tourner, tourner, tourner_detaille,
};

fn noms() -> Noms {
    Noms::new("a.log", &["a.log.1", "a.log.2"])
}

/// Les gestes, en abrégé : `-a` efface, `a>b` renomme, `+a` commence.
fn abrege(gestes: &[Operation]) -> String {
    let dits: Vec<String> = gestes
        .iter()
        .map(|g| match g {
            Operation::Effacer(f) => format!("-{f}"),
            Operation::Renommer { de, vers } => format!("{de}>{vers}"),
            Operation::Commencer(f) => format!("+{f}"),
        })
        .collect();
    dits.join(" ")
}

const A_JOUR: OuvertureDuJournal = OuvertureDuJournal {
    principal: true,
    journal: ContenuLu::ANous,
    premiere: false,
    ancien: None,
    detaille: false,
};

#[test]
fn que_faire_a_l_ouverture() {
    let vieux = Some(ANCIEN_GARDE);
    let presque = Some(ANCIEN_GARDE - Duration::from_secs(1));
    for (etat, attendu) in [
        (A_JOUR, "-a.log-detaille"),
        (
            OuvertureDuJournal {
                detaille: true,
                ..A_JOUR
            },
            "",
        ),
        (
            OuvertureDuJournal {
                journal: ContenuLu::Rien,
                ..A_JOUR
            },
            "-a.log-detaille +a.log",
        ),
        // Première fois : les copies d'avant partent.
        (
            OuvertureDuJournal {
                journal: ContenuLu::Rien,
                premiere: true,
                ..A_JOUR
            },
            "-a.log.1 -a.log.2 -a.log-detaille +a.log",
        ),
        // Un fichier qui n'est pas à nous : de côté, et ses copies partent.
        (
            OuvertureDuJournal {
                journal: ContenuLu::Inconnu,
                ..A_JOUR
            },
            "-a.log.1 -a.log.2 a.log>a.log-ancien -a.log-detaille +a.log",
        ),
        // Tenu par un autre programme : ni mis de côté, ni ses copies effacées.
        (
            OuvertureDuJournal {
                journal: ContenuLu::Illisible,
                premiere: true,
                ..A_JOUR
            },
            "-a.log-detaille",
        ),
        // Celui de côté : 30 jours ; celui qui arrive le remplace de toute façon.
        (
            OuvertureDuJournal {
                ancien: vieux,
                ..A_JOUR
            },
            "-a.log-ancien -a.log-detaille",
        ),
        (
            OuvertureDuJournal {
                ancien: presque,
                ..A_JOUR
            },
            "-a.log-detaille",
        ),
        (
            OuvertureDuJournal {
                journal: ContenuLu::Inconnu,
                ancien: vieux,
                detaille: true,
                ..A_JOUR
            },
            "-a.log.1 -a.log.2 a.log>a.log-ancien +a.log",
        ),
    ] {
        assert_eq!(abrege(&ouvrir(&noms(), etat)), attendu, "{etat:?}");
    }
}

#[test]
fn un_second_lancement_ne_fait_qu_ajouter() {
    for journal in [ContenuLu::ANous, ContenuLu::Inconnu, ContenuLu::Illisible] {
        let etat = OuvertureDuJournal {
            principal: false,
            journal,
            premiere: true,
            ancien: Some(ANCIEN_GARDE),
            detaille: false,
        };
        assert_eq!(ouvrir(&noms(), etat), [], "{etat:?}");
    }
    // Pas encore de journal : il commence par sa première ligne, sinon il serait inconnu ensuite.
    let etat = OuvertureDuJournal {
        principal: false,
        journal: ContenuLu::Rien,
        ..A_JOUR
    };
    assert_eq!(abrege(&ouvrir(&noms(), etat)), "+a.log");
}

#[test]
fn reconnaitre_un_journal() {
    let a_nous = "Journal de Invente, format 1\n2031-02-03 04:05:06,007 [INFO] essai : x\n";
    let juge = |t: &str| reconnaitre(t, "Invente");
    assert_eq!(juge(""), ContenuLu::Rien);
    assert_eq!(juge(a_nous), ContenuLu::ANous);
    assert_eq!(juge(&a_nous.replace('\n', "\r\n")), ContenuLu::ANous);
    assert_eq!(juge("Journal de Invente, format 1\n"), ContenuLu::ANous);
    // La dernière ligne, coupée net ou remplie de zéros par une coupure de courant : ignorée.
    for fin in ["x", "2031-02-03 04:0", "\0\0\0\0", "2031-02-03 04\0\0"] {
        assert_eq!(juge(&format!("{a_nous}{fin}")), ContenuLu::ANous, "{fin:?}");
    }
    for debut in [
        "\0\0\0",
        "Journal de Inv",
        "Journal de Invente, format 1",
        "Journal\0\0",
    ] {
        assert_eq!(juge(debut), ContenuLu::Rien, "{debut:?}");
    }
    for inconnu in [
        // Une ancienne version a ajouté une ligne à elle.
        format!("{a_nous}2031-02-03 04:05:07 [INFO] ancienne\n"),
        format!("{a_nous}\n"),
        format!("{a_nous}x\n"),
        format!("{a_nous}\0\0\n"),
        // La première ligne : d'un autre logiciel, d'un autre format, absente.
        a_nous.replace("Invente", "Autre"),
        a_nous.replace("format 1", "format 2"),
        "2031-02-03 04:05:06,007 [INFO] essai : x\n".to_string(),
        "\n".to_string(),
        "x".to_string(),
    ] {
        assert_eq!(juge(&inconnu), ContenuLu::Inconnu, "{inconnu:?}");
    }
}

/// Une dernière ligne sans fin : retirée d'un fichier à nous, finie dans celui d'un autre.
#[test]
fn reprendre_un_fichier_mal_fini() {
    let juge = |t: &[u8]| reprendre(t, "Invente");
    let a_nous = b"Journal de Invente, format 1\nx\n";
    assert_eq!(juge(b""), Raccord::Continuer);
    assert_eq!(juge(a_nous), Raccord::Continuer);
    for fin in [&b"2031-02"[..], b"\0\0\0", b"\xC3", b"x\0"] {
        let abime = [a_nous, fin].concat();
        assert_eq!(juge(&abime), Raccord::Couper(a_nous.len() as u64), "{fin:?}");
    }
    assert_eq!(juge(b"Journal de Invente, format 1\r\nx"), Raccord::Couper(30));
    for debut in [&b"\0\0\0"[..], b"Journal de", b"Journal\0\0"] {
        assert_eq!(juge(debut), Raccord::Couper(0), "{debut:?}");
    }
    for autre in [
        &b"une autre\nligne"[..],
        b"une ligne",
        b"Journal de Autre, format 1\nx",
        // Sa dernière lettre compte aussi.
        b"Journal de X",
        b"Journal de X\0",
    ] {
        assert_eq!(juge(autre), Raccord::Finir, "{autre:?}");
    }
}

#[test]
fn que_faire_d_une_ligne() {
    for (taille, ajout, principal, attendu) in [
        (0, 100, true, Ecriture::Ecrire),
        (TAILLE_MAX - 100, 100, true, Ecriture::Ecrire),
        (TAILLE_MAX - 100, 101, true, Ecriture::Tourner),
        (TAILLE_LIMITE, 1, true, Ecriture::Tourner),
        // Un second lancement ne tourne jamais.
        (TAILLE_MAX, 1, false, Ecriture::Ecrire),
        (TAILLE_LIMITE - 1, 1, false, Ecriture::Ecrire),
        (TAILLE_LIMITE, 1, false, Ecriture::Perdre),
        (u64::MAX, u64::MAX, false, Ecriture::Perdre),
    ] {
        assert_eq!(
            avant_d_ecrire(taille, ajout, principal),
            attendu,
            "{taille} + {ajout}, {principal}"
        );
    }
    // Tourner a été refusé.
    assert_eq!(sans_tourner(TAILLE_LIMITE - 1, 1), Ecriture::Ecrire);
    assert_eq!(sans_tourner(TAILLE_LIMITE, 1), Ecriture::Perdre);
}

/// Les bornes que l'organigramme annonce, en nombres : 1 Mio avant de tourner, 2 Mio sans tourner,
/// 30 jours pour le journal mis de côté.
#[test]
fn les_bornes_annoncees() {
    assert_eq!(avant_d_ecrire(1_048_000, 576, true), Ecriture::Ecrire);
    assert_eq!(avant_d_ecrire(1_048_000, 577, true), Ecriture::Tourner);
    assert_eq!(sans_tourner(2_097_000, 152), Ecriture::Ecrire);
    assert_eq!(sans_tourner(2_097_000, 153), Ecriture::Perdre);
    let jours = |n: u64| {
        let ancien = Some(Duration::from_secs(n * 24 * 3600));
        abrege(&ouvrir(&noms(), OuvertureDuJournal { ancien, ..A_JOUR }))
    };
    assert_eq!(jours(29), "-a.log-detaille");
    assert_eq!(jours(30), "-a.log-ancien -a.log-detaille");
    // Le mode détaillé : 24 h.
    assert!(detaille(Some(0), 23 * 3600));
    assert!(!detaille(Some(0), 24 * 3600));
}

#[test]
fn les_noms_des_fichiers() {
    let n = noms();
    assert_eq!(n.journal(), "a.log");
    assert_eq!(n.copies(), ["a.log.1", "a.log.2"]);
    assert_eq!(
        (n.ancien(), n.detaille()),
        ("a.log-ancien".into(), "a.log-detaille".into())
    );
}

#[test]
fn tourner_garde_les_copies_dans_l_ordre() {
    assert_eq!(abrege(&tourner(&noms())), "a.log.1>a.log.2 a.log>a.log.1 +a.log");
    assert_eq!(
        abrege(&tourner(&Noms::new("a.log", &["a.old"]))),
        "a.log>a.old +a.log"
    );
    assert_eq!(abrege(&tourner(&Noms::new("a.log", &[]))), "-a.log +a.log");
    assert_eq!(
        abrege(&tourner_detaille(&noms())),
        "-a.log-detaille +a.log-detaille"
    );
}

#[test]
fn effacer_emporte_tout() {
    assert_eq!(
        abrege(&effacer(&noms())),
        "-a.log -a.log.1 -a.log.2 -a.log-ancien -a.log-detaille +a.log"
    );
    assert_eq!(abrege(&eteindre_detaille(&noms())), "-a.log-detaille");
}

#[test]
fn le_mode_detaille_dure_un_jour() {
    let debut = 1_000_000;
    for (depuis, maintenant, attendu) in [
        (None, debut, false),
        (Some(debut), debut, true),
        (Some(debut), debut + DETAILLE_SECONDES - 1, true),
        (Some(debut), debut + DETAILLE_SECONDES, false),
        // L'horloge a reculé : une minute au plus.
        (Some(debut + 60), debut, true),
        (Some(debut + 61), debut, false),
        (Some(u64::MAX), debut, false),
    ] {
        assert_eq!(detaille(depuis, maintenant), attendu, "{depuis:?} {maintenant}");
    }
}

#[test]
fn les_lignes_perdues_se_disent_une_fois() {
    let mut p = PertesDuJournal::default();
    let dit = |p: &PertesDuJournal| p.a_dire().map(|n: Nettoye| n.texte().to_string());
    assert_eq!(dit(&p), None);
    p.perdre(1);
    assert_eq!(dit(&p).as_deref(), Some("1 ligne perdue"));
    p.perdre(36);
    assert_eq!(dit(&p).as_deref(), Some("37 lignes perdues"));
    assert_eq!(p.reste(), 37);
    p.dites();
    assert_eq!((dit(&p), p.reste()), (None, 0));
    p.perdre(u64::MAX);
    p.perdre(u64::MAX);
    assert!(dit(&p).is_some());
}
