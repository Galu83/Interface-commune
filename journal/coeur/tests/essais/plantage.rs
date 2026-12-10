//! Le message d'un plantage, sans les textes qu'il cite.

use journal_commun_coeur::Nettoye;
use journal_commun_coeur::nettoyage::{plantage, sans_citations};

use super::{propre, sans_codes};

#[test]
fn un_plantage_dit_ou_sans_rien_citer() {
    for (avant, apres) in [
        (
            "nom \"Casque \\\"secret\\\" X\" vu `secret`\nfin",
            "nom \"…\" vu `…`\nfin",
        ),
        ("« secret » et “secret” et 'secret'", "«…» et “…” et '…'"),
        (
            "inside 'é' (bytes 4..6) of `secret`",
            "inside '…' (bytes 4..6) of `…`",
        ),
        ("l'icône n'est plus là", "l'icône n'est plus là"),
        ("'aujourd'hui' vu", "'…' vu"),
        // Le texte que Rust cite ainsi peut contenir le signe qui le ferme : tout ce qui suit part.
        (
            "byte index 4 is not a char boundary; it is inside 'é' (bytes 3..5) of `se`cret`[...]",
            "byte index 4 is not a char boundary; it is inside '…' (bytes 3..5) of …",
        ),
        (
            "end byte index 9 is out of bounds of `se`cret`",
            "end byte index 9 is out of bounds of …",
        ),
        (
            "byte index 4 is not a char boundary; it is inside '`' (bytes 3..5) of `se`cret`",
            "byte index 4 is not a char boundary; it is inside '…' (bytes 3..5) of …",
        ),
        (
            "begin <= end (4 <= 2) when slicing `se`cret`",
            "begin <= end (4 <= 2) when slicing …",
        ),
        // Une citation sans fin coupe le texte.
        ("suite et \"secret sans fin", "suite et \"…"),
        ("left: 5, right: 6", "left: 5, right: 6"),
    ] {
        let lu = sans_citations(avant);
        assert_eq!(lu, apres);
        assert_eq!(sans_citations(&lu), lu, "deux fois : {avant}");
    }
    assert_eq!(
        plantage(r"D:\code\crates\a\src\b.rs", 12, "nom \"secret\" absent"),
        "plantage, b.rs:12, nom \"…\" absent"
    );
}

/// Le texte d'un plantage passe au nettoyage comme un autre.
#[test]
fn un_plantage_se_nettoie() {
    let lu = propre(&plantage("src/b.rs", 3, r"lu C:\Users\exemple\x par exemple"));
    assert_eq!(lu, r"plantage, b.rs:3, lu %USERPROFILE%\…");
    let lu = propre(&plantage("src/b.rs", 3, "exemple de 192.0.2.1"));
    assert_eq!(sans_codes(&lu), "plantage, b.rs:3, <nom#*> de <adresse>");
}

/// Les noms à cacher pas obtenus : seulement le fichier du code et la ligne.
#[test]
fn un_plantage_seul_ne_dit_que_le_lieu() {
    let seul = |f: &str| Nettoye::plantage_seul(f, 7).texte().to_string();
    assert_eq!(seul(r"C:\Users\exemple\code\src\b.rs"), "plantage, b.rs:7");
    assert_eq!(seul("crates/a/src/c_d.rs"), "plantage, c_d.rs:7");
    for etrange in ["", "/", r"C:\Users\exemple", "x.txt", "src/b.rs\nmessage"] {
        assert_eq!(seul(etrange), "plantage, ?:7", "{etrange}");
    }
}
