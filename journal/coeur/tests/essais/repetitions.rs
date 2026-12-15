//! Les répétitions, à des temps inventés.

use std::time::Duration;

use journal_commun_coeur::repetitions::{BILAN_LE_PLUS_ESPACE, Bilan, PREMIER_BILAN, Rafale, SUIVIES_MAX};
use journal_commun_coeur::{Nettoye, NiveauDeLigne, Repetitions, nettoyer};

use super::{caches, sel};

fn n(texte: &str) -> Nettoye {
    nettoyer(texte, &caches(), &sel())
}

fn minutes(m: u64) -> Duration {
    Duration::from_secs(60 * m)
}

fn textes(bilans: &[Bilan]) -> Vec<&str> {
    bilans.iter().map(|b| b.message.texte()).collect()
}

/// Note une erreur : est-elle écrite ?
fn erreur(r: &mut Repetitions, texte: &str, quand: Duration) -> bool {
    r.noter(NiveauDeLigne::Erreur, "essai", &n(texte), quand).ecrire
}

#[test]
fn une_information_s_ecrit_toujours() {
    let mut r = Repetitions::default();
    for _ in 0..3 {
        assert!(
            r.noter(NiveauDeLigne::Info, "essai", &n("x"), Duration::ZERO)
                .ecrire
        );
    }
    assert_eq!(r.arreter(), []);
}

#[test]
fn une_erreur_en_boucle_ne_remplit_pas_le_journal() {
    let mut r = Repetitions::default();
    let mut dits = Vec::new();
    // Toutes les 5 secondes pendant 24 heures ; les bilans, chaque minute.
    for seconde in (0..24 * 3600).step_by(5) {
        let quand = Duration::from_secs(seconde);
        assert_eq!(erreur(&mut r, "panne", quand), seconde == 0);
        if seconde % 60 == 0 {
            dits.extend(
                r.bilans(quand)
                    .into_iter()
                    .map(|b| (seconde / 60, b.message.texte().to_string())),
            );
        }
    }
    let quand: Vec<u64> = dits.iter().map(|(m, _)| *m).collect();
    // 10 min, puis 20, 40, 80, 160 et 320 de plus, puis toutes les 6 h.
    assert_eq!(quand, [10, 30, 70, 150, 310, 630, 990, 1350]);
    assert_eq!(dits[0].1, "répété 120 fois : panne");
    assert_eq!(r.arreter().len(), 1);
    assert_eq!(r.arreter(), [], "déjà dit");
}

#[test]
fn le_bilan_garde_le_niveau_et_l_auteur() {
    let mut r = Repetitions::default();
    for _ in 0..38 {
        r.noter(
            NiveauDeLigne::Attention,
            "essai.x",
            &n("lu C:\\Users\\exemple\\a"),
            Duration::ZERO,
        );
    }
    let bilans = r.bilans(PREMIER_BILAN);
    assert_eq!(textes(&bilans), [r"répété 37 fois : lu %USERPROFILE%\…"]);
    assert_eq!(
        (bilans[0].niveau, bilans[0].auteur),
        (NiveauDeLigne::Attention, "essai.x")
    );
    assert_eq!(r.bilans(PREMIER_BILAN), []);
}

#[test]
fn deux_messages_differents_sont_deux_messages() {
    let mut r = Repetitions::default();
    assert!(erreur(&mut r, "erreur 5", Duration::ZERO));
    assert!(erreur(&mut r, "erreur 6", Duration::ZERO));
    assert!(
        r.noter(NiveauDeLigne::Attention, "essai", &n("erreur 5"), Duration::ZERO)
            .ecrire,
        "un autre niveau"
    );
    assert!(
        r.noter(NiveauDeLigne::Erreur, "autre", &n("erreur 5"), Duration::ZERO)
            .ecrire,
        "un autre auteur"
    );
    assert!(!erreur(&mut r, "erreur 5", Duration::ZERO));
}

#[test]
fn une_erreur_vue_une_seule_fois_n_a_pas_de_bilan() {
    let mut r = Repetitions::default();
    erreur(&mut r, "panne", Duration::ZERO);
    for m in 0..1000 {
        assert_eq!(r.bilans(minutes(m)), [], "minute {m}");
    }
    assert_eq!(r.arreter(), []);
}

#[test]
fn une_erreur_revenue_apres_un_silence() {
    let mut r = Repetitions::default();
    erreur(&mut r, "panne", Duration::ZERO);
    // Moins de 6 h après : comptée, et dite en 10 min au plus.
    for m in 0..300 {
        r.bilans(minutes(m));
    }
    assert!(!erreur(&mut r, "panne", minutes(300)));
    let dits = (300..=310).filter(|m| !r.bilans(minutes(*m)).is_empty()).count();
    assert_eq!(dits, 1);
    // Plus de 6 h de silence : oubliée, donc écrite de nouveau.
    let apres = minutes(300) + BILAN_LE_PLUS_ESPACE;
    r.bilans(apres);
    assert!(erreur(&mut r, "panne", apres));
}

#[test]
fn la_plus_vieille_dit_son_compte_avant_d_etre_oubliee() {
    let mut r = Repetitions::default();
    let toutes = SUIVIES_MAX as u64;
    for k in 0..toutes {
        assert!(erreur(&mut r, &format!("panne {k}"), Duration::from_secs(k)));
    }
    // La première revient : la plus vieille est maintenant la deuxième, qui n'a rien à dire.
    assert!(!erreur(&mut r, "panne 0", Duration::from_secs(100)));
    let sort = r.noter(
        NiveauDeLigne::Erreur,
        "essai",
        &n("de trop"),
        Duration::from_secs(101),
    );
    assert!(sort.ecrire && sort.oubliee.is_none());
    assert!(
        erreur(&mut r, "panne 1", Duration::from_secs(101)),
        "oubliée : écrite de nouveau"
    );
    // Les autres reviennent : la plus vieille est la première, qui dit son compte.
    for k in 3..toutes {
        assert!(!erreur(&mut r, &format!("panne {k}"), Duration::from_secs(102)));
    }
    let sort = r.noter(
        NiveauDeLigne::Erreur,
        "essai",
        &n("encore"),
        Duration::from_secs(103),
    );
    assert!(sort.ecrire);
    assert_eq!(sort.oubliee.unwrap().message.texte(), "répété 1 fois : panne 0");
}

#[test]
fn une_heure_qui_recule_ne_trouble_rien() {
    let mut r = Repetitions::default();
    erreur(&mut r, "panne", minutes(60));
    assert!(!erreur(&mut r, "panne", Duration::ZERO));
    assert_eq!(r.bilans(minutes(5)), []);
    assert_eq!(r.bilans(minutes(69)), []);
    assert_eq!(textes(&r.bilans(minutes(70))), ["répété 1 fois : panne"]);
    // Une autre, notée pendant que l'heure recule : son bilan n'est pas en avance.
    for _ in 0..2 {
        erreur(&mut r, "autre", Duration::ZERO);
    }
    assert_eq!(r.bilans(minutes(79)), []);
    assert_eq!(textes(&r.bilans(minutes(80))), ["répété 1 fois : autre"]);
    // Ni l'heure la plus lointaine.
    assert!(!erreur(&mut r, "panne", Duration::MAX));
    let _ = r.bilans(Duration::MAX);
}

/// Un logiciel qui plante sans cesse : dix plantages notés par minute, les autres comptés.
#[test]
fn les_plantages_en_rafale_se_comptent() {
    let (s, mut r) = (Duration::from_secs, Rafale::default());
    let dit = |n: Option<Nettoye>| n.map(|n| n.texte().to_string());
    assert!((0..10).all(|n| r.admettre(s(n))));
    assert_eq!(dit(r.a_dire(s(70))), None);
    let mut r = Rafale::default();
    let notes = (0..47).filter(|_| r.admettre(s(5))).count();
    assert_eq!(notes, 10);
    assert_eq!(dit(r.a_dire(s(64))), None, "pas avant une minute");
    assert_eq!(
        dit(r.a_dire(s(65))).as_deref(),
        Some("37 autres plantages, non notés")
    );
    assert_eq!(dit(r.a_dire(s(66))), None, "une seule fois");
    // La minute passée, on note de nouveau.
    assert_eq!((0..11).filter(|_| r.admettre(s(70))).count(), 10);
    assert_eq!(dit(r.arreter()).as_deref(), Some("1 autre plantage, non noté"));
    // Le temps qui recule ne fait rien de mal.
    assert!(!r.admettre(s(1)));
}
