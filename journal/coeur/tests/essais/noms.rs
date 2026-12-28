//! Les noms à cacher.

use journal_commun_coeur::nettoyage::NomRefuse;
use journal_commun_coeur::{Caches, nettoyer};

use super::{caches, propre, rien_ne_reste, sans_codes, sel, verifier};

#[test]
fn un_nom_cache_en_mot_entier() {
    verifier(&[
        ("Exemple", "<nom#*>"),
        ("session de EXEMPLE, ouverte", "session de <nom#*>, ouverte"),
        (
            "d'exemple et l’exemple ; exemple's",
            "d'<nom#*> et l’<nom#*> ; <nom#*>'s",
        ),
        (
            "exemple-pc exemple_x .exemple. «exemple»",
            "<nom#*>-pc <nom#*>_x .<nom#*>. «<nom#*>»",
        ),
        (r#""exemple""#, r#""<nom#*>""#),
        ("exemple\nExemple\texemple", "<nom#*>\n<nom#*>\t<nom#*>"),
        (r"cité \nExemple \tExemple", r"cité \n<nom#*> \t<nom#*>"),
        // Ni un bout de mot, ni un mot qui commence pareil.
        ("exemples exemple2 contrexemple", "exemples exemple2 contrexemple"),
        // Le plus long d'abord ; les jointures se valent.
        (
            "poste-invente POSTE_INVENTE Poste Invente poste",
            "<nom#*> <nom#*> <nom#*> <nom#*>",
        ),
        ("helene inventee, HÉLÈNE INVENTÉE", "<nom#*>, <nom#*>"),
        ("He\u{301}le\u{300}ne Invente\u{301}e", "<nom#*>"),
        ("Casque de Zoe branché", "<nom#*> branché"),
        (r"HELENE~1 est là", "<nom#*> est là"),
        // Derrière un signe codé d'adresse Web (`%20`, `%2C`), mais pas derrière une lettre codée.
        ("vu%20Exemple, a%2CExemple", "vu%20<nom#*>, a%2C<nom#*>"),
        (
            "a2CExemple %41Exemple %C3Exemple",
            "a2CExemple %41Exemple %C3Exemple",
        ),
    ]);
}

/// Une lettre qui ne s'affiche pas, ou un signe posé sur une lettre, glissés dans le nom : il
/// reste caché.
#[test]
fn un_signe_invisible_ne_coupe_pas_un_nom() {
    for signe in [
        '\u{200B}',
        '\u{FE0F}',
        '\u{3164}',
        '\u{115F}',
        '\u{FFA0}',
        '\u{17B4}',
        '\u{180B}',
        '\u{1D173}',
        '\u{E0100}',
        '\u{20D0}',
        '\u{1DC0}',
        '\u{1AB0}',
        '\u{FE20}',
        '\u{FFF9}',
    ] {
        let dit = format!("vu Hél{signe}ène Inventée et Exem{signe}ple");
        assert_eq!(sans_codes(&propre(&dit)), "vu <nom#*> et <nom#*>", "{signe:?}");
    }
}

/// Un accent mal lu (UTF-8 lu de travers, `?`, `�`) ou écrit autrement (`\u…`, `%…`) ne fait pas passer
/// le nom.
#[test]
fn un_nom_accentue_mal_lu_est_cache() {
    verifier(&[
        (r"H\u00e9l\u00e8ne Invent\u00e9e vue", "<nom#*> vue"),
        (r"H\\u00E9l\\u00E8ne Invent\\u00E9e vue", "<nom#*> vue"),
        (r"H\u{e9}l\u{e8}ne Invent\u{e9}e", "<nom#*>"),
        (r"He\u{301}le\u{300}ne Invente\u{301}e", "<nom#*>"),
        ("H%C3%A9l%c3%a8ne%20Invent%C3%A9e", "<nom#*>"),
        ("H%E9l%E8ne+Invent%E9e", "<nom#*>"),
        ("H%E9l%E8ne Invent%E9e", "<nom#*>"),
        (r"H\xc3\xa9l\xc3\xa8ne Invent\xc3\xa9e", "<nom#*>"),
        // De l'UTF-8 lu en 1252.
        ("HÃ©lÃ¨ne InventÃ©e", "<nom#*>"),
        ("HÃ‰LÃˆNE INVENTÃ‰E", "<nom#*>"),
        // Des lettres que personne n'a su lire.
        ("H�l�ne Invent�e", "<nom#*>"),
        ("H��l��ne Invent��e", "<nom#*>"),
        ("H��ène Inventée", "<nom#*>"),
        // Quatre barres au plus devant la lettre échappée.
        (r"H\\\\u00e9l\\\\u00e8ne Invent\\\\u00e9e", "<nom#*>"),
        // Une autre lettre à la place du blanc : un autre mot.
        (
            r"H\u00e9l\u00e8neXInvent\u00e9e",
            r"H\u00e9l\u00e8neXInvent\u00e9e",
        ),
        ("casque de zo�", "<nom#*>"),
        ("casque de zo�� vu", "<nom#*> vu"),
        // Une lettre illisible glissée en plus, sans en remplacer une.
        ("Hél�ène Inventée", "<nom#*>"),
        ("Exe�mple vu", "<nom#*> vu"),
        ("Hélène� Inventée", "<nom#*>"),
        ("Hél��ène Inventée", "<nom#*>"),
        ("He�l�e�ne Inventée", "<nom#*>"),
        // Le `?` que Windows met à la place d'une lettre que sa page de code n'a pas.
        ("H?l?ne Invent?e vu", "<nom#*> vu"),
        ("Exem?le vu", "<nom#*> vu"),
        ("Exemple? oui", "<nom#*>? oui"),
        // Trois lettres sur sept, deux signes chacune : la plus longue suite qu'un nom permet.
        ("??????mple vu", "<nom#*> vu"),
        ("???????mple vu", "?<nom#*> vu"),
        // Un signe de trop au début compte pour une lettre : avec trois autres, le nom commence après.
        ("?E?e?p?e vu", "?<nom#*> vu"),
    ]);
    // Le nom commence par la lettre mal lue.
    let mut c = Caches::default();
    c.nom("Élise").unwrap();
    c.nom("àbc").unwrap();
    c.nom("Mỹ Inventée").unwrap();
    // Un pseudonyme en lettres de fantaisie (quatre octets en UTF-8).
    c.nom("𝓩oé Lima").unwrap();
    let n = |t: &str| sans_codes(journal_commun_coeur::nettoyer(t, &c, &sel()).texte());
    for ecrit in [
        "Ã‰lise",
        "�lise",
        r"\u00c9lise",
        "%C3%89lise",
        "%c9lise",
        "Ãbc",
        "Ã\u{A0}bc",
        "��bc",
        "Ãlise",
        "M%E1%BB%B9 Invent%C3%A9e",
        "%F0%9D%93%A9o%C3%A9 Lima",
    ] {
        assert_eq!(n(&format!("vu {ecrit}, vu")), "vu <nom#*>, vu", "{ecrit}");
    }
    assert_eq!(n(r"\u00c9lise vu"), "<nom#*> vu", "au tout début");
    // Ce qui n'en est pas.
    assert_eq!(n(r"vu \u+0c9lise"), r"vu \u+0c9lise");
    for autre in ["��", "�� ��", "100 %, a%zz", r"\u \u{} \uzz", "Ã, Â", "�b�"] {
        assert_eq!(n(autre), autre);
    }
    assert_eq!(n("��� ����"), "�� ��", "une longue suite se ramène à deux");
    // Jamais long à chercher.
    let depart = std::time::Instant::now();
    n(&"�".repeat(30_000));
    n(&"�Ã%C3\\u00e9".repeat(5_000));
    assert!(depart.elapsed() < std::time::Duration::from_secs(20));
}

#[test]
fn un_nom_coupe_par_une_lettre_invisible_est_cache() {
    rien_ne_reste(
        "ex\u{200B}emple Ex\u{AD}emple\u{FEFF} e\u{7}xemple \u{202E}exemple",
        &["emple"],
    );
}

#[test]
fn deux_noms_restent_distincts() {
    let (un, deux) = (propre("exemple"), propre("poste"));
    assert_ne!(un, deux);
    assert_eq!(un, propre("EXEMPLE"));
}

#[test]
fn un_nom_qui_ressemble_a_une_marque_ne_boucle_pas() {
    let mut c = caches();
    for nom in ["nom", "adresse", "réseau", "userprofile", "numéro"] {
        c.nom(nom).unwrap();
    }
    let n = |t: &str| journal_commun_coeur::nettoyer(t, &c, &sel()).texte().to_string();
    let une = n(r"nom, adresse, \\nas\x : C:\Users\exemple : 192.0.2.1");
    assert_eq!(
        sans_codes(&une),
        "<nom#*>, <nom#*>, <réseau> : %USERPROFILE% : <adresse>"
    );
    assert_eq!(n(&une), une);
}

#[test]
fn les_noms_trop_courts_ou_trop_courants_ne_sont_pas_caches() {
    let mut c = Caches::default();
    for court in ["", "ab", "  a ", "1234", "12345", "12-34", "_-_"] {
        assert_eq!(c.nom(court), Err(NomRefuse::TropCourt), "{court}");
    }
    for courant in [
        "WORKGROUP",
        "lan",
        "user",
        "Admin",
        "UTILISATEUR",
        "invité",
        "Système",
    ] {
        assert_eq!(c.nom(courant), Err(NomRefuse::TropCourant), "{courant}");
    }
    assert_eq!(c.nom("zoé"), Ok(()));
    assert_eq!(c.nom("ZOE"), Ok(()), "déjà caché");
}

/// Un numéro de série tout en chiffres, donné par le logiciel.
#[test]
fn un_nombre_assez_long_se_cache() {
    let mut c = Caches::default();
    assert_eq!(c.nom("481516"), Ok(()));
    let n = |t: &str| journal_commun_coeur::nettoyer(t, &c, &sel()).texte().to_string();
    let une = n("le casque 481516 répond, 481516.");
    assert_eq!(sans_codes(&une), "le casque <nom#*> répond, <nom#*>.");
    assert_eq!(n(&une), une);
    // Un mot entier, comme les autres noms ; et jamais dans une marque de nom.
    for intact in ["4815162", "x481516", "<nom#481516>"] {
        assert_eq!(n(intact), intact);
    }
}

/// Un nom de six chiffres (ou lettres de a à f) ressemble à l'empreinte d'un numéro.
#[test]
fn un_nom_qui_ressemble_a_une_empreinte_se_cache() {
    let mut c = Caches::default();
    for nom in ["481516", "Facade"] {
        c.nom(nom).unwrap();
    }
    let n = |t: &str| journal_commun_coeur::nettoyer(t, &c, &sel()).texte().to_string();
    for (dit, attendu) in [
        ("casque #481516 branché", "casque #<nom#*> branché"),
        ("salon #facade", "salon #<nom#*>"),
        ("un autre, #1a2b3c", "un autre, #1a2b3c"),
    ] {
        let une = n(dit);
        assert_eq!(sans_codes(&une), sans_codes(attendu));
        assert_eq!(n(&une), une);
    }
}

#[test]
fn la_liste_des_noms_est_bornee() {
    let mut c = Caches::default();
    for n in 0..256 {
        assert_eq!(c.nom(&format!("appareil-{n}")), Ok(()));
    }
    assert_eq!(c.nom("un de trop"), Err(NomRefuse::TropNombreux));
    assert_eq!(c.nom("appareil-7"), Ok(()), "déjà là");
    // Ceux du PC ont leur place.
    assert_eq!(c.nom_du_pc("poste-invente"), Ok(()));
    assert_eq!(c.nom_du_pc("ab"), Err(NomRefuse::TropCourt));
    let lu = journal_commun_coeur::nettoyer("sur POSTE-INVENTE", &c, &sel());
    assert_eq!(sans_codes(lu.texte()), "sur <nom#*>");
    // Donnés d'abord, ils ne prennent pas celle du logiciel ; ni quand le logiciel donne aussi
    // le même, avant ou après.
    for pc_d_abord in [true, false] {
        let mut c = Caches::default();
        if pc_d_abord {
            c.nom_du_pc("poste-invente").unwrap();
            c.nom("poste-invente").unwrap();
        } else {
            c.nom("poste-invente").unwrap();
            c.nom_du_pc("poste-invente").unwrap();
        }
        for n in 0..256 {
            assert_eq!(c.nom(&format!("appareil-{n}")), Ok(()), "{pc_d_abord}");
        }
    }
}

/// Le nom court à l'ancienne (`EXEMPL~1`) d'un nom de plus de huit signes, ou qui a un blanc.
#[test]
fn le_nom_court_d_un_nom_long_ou_en_deux_mots() {
    let mut c = Caches::default();
    c.nom("Exemplaire").unwrap();
    c.nom("Zoé Lima").unwrap();
    let lu = journal_commun_coeur::nettoyer("EXEMPL~1 et ZOELIM~2", &c, &sel());
    assert_eq!(sans_codes(lu.texte()), "<nom#*> et <nom#*>");
    // Un tilde, au moins un chiffre, et rien de collé derrière.
    let dit = "EXEMPL12, EXEMPL~ et EXEMPL~1x";
    assert_eq!(journal_commun_coeur::nettoyer(dit, &c, &sel()).texte(), dit);
    // Huit lettres d'un seul mot : pas de nom court.
    c.nom("Inventée").unwrap();
    assert_eq!(
        journal_commun_coeur::nettoyer("INVENT~1", &c, &sel()).texte(),
        "INVENT~1"
    );
}

#[test]
fn une_racine_de_disque_n_est_pas_un_dossier_a_cacher() {
    let mut c = Caches::default();
    c.dossier(r"C:\", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    c.dossier("", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    let lu = journal_commun_coeur::nettoyer(r"C: et C:\ sont pleins", &c, &sel());
    assert_eq!(lu.texte(), r"C: et C:\ sont pleins");
    // Trois signes, c'est trop court pour un dossier ; quatre suffisent.
    c.dossier(r"\ab\", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    c.dossier(r"D:\a", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    let lu = journal_commun_coeur::nettoyer(r"lu \ab\x et D:\a\x", &c, &sel());
    assert_eq!(lu.texte(), r"lu <chemin>");
}

/// Une longue suite de lettres illisibles se ramène à deux : un nom n'y échappe pas pour autant.
#[test]
fn un_nom_au_bout_d_une_suite_illisible_est_cache() {
    let suite = "\u{FFFD}".repeat(40);
    let lu = propre(&format!("vu H{suite}l{suite}ne Inventée"));
    assert!(!lu.contains("Inventée"), "{lu}");
    assert_eq!(propre(&suite), "\u{FFFD}\u{FFFD}");
}

/// Plusieurs blancs ou tirets entre les mots d'un nom, de toutes sortes : le nom part quand même,
/// mal lu ou non, et garde le même code.
#[test]
fn un_nom_aux_jointures_doublees_est_cache() {
    verifier(&[
        ("vu Hélène  Inventée", "vu <nom#*>"),
        ("vu Hélène - Inventée", "vu <nom#*>"),
        ("vu Hélène\u{a0}\u{a0}Inventée", "vu <nom#*>"),
        ("vu Hélène\t_ Inventée", "vu <nom#*>"),
        ("vu H?l?ne  Invent?e", "vu <nom#*>"),
        ("vu H\\u00e9l\\u00e8ne -- Invent\\u00e9e", "vu <nom#*>"),
        ("vu poste  -  invente", "vu <nom#*>"),
    ]);
    assert_eq!(propre("Hélène - Inventée"), propre("Hélène Inventée"));
    // Donné avec des jointures doublées, c'est le même nom, sous toutes ses écritures.
    let mut c = Caches::default();
    c.nom("Zoé  -  Inventée").unwrap();
    for texte in ["vu Zoé Inventée", "vu Zoé-Inventée", "vu Zoé  -  Inventée"] {
        let lu = nettoyer(texte, &c, &sel());
        assert_eq!(sans_codes(lu.texte()), "vu <nom#*>", "{texte}");
    }
}
