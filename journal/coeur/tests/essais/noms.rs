//! Les noms à cacher.

use journal_commun_coeur::Caches;
use journal_commun_coeur::nettoyage::NomRefuse;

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
    ]);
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
    for nom in ["nom", "adresse", "réseau", "userprofile"] {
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
    for court in ["", "ab", "  a ", "1234", "_-_"] {
        assert_eq!(c.nom(court), Err(NomRefuse::TropCourt), "{court}");
    }
    for courant in ["user", "Admin", "UTILISATEUR", "invité", "Système"] {
        assert_eq!(c.nom(courant), Err(NomRefuse::TropCourant), "{courant}");
    }
    assert_eq!(c.nom("zoé"), Ok(()));
    assert_eq!(c.nom("ZOE"), Ok(()), "déjà caché");
}

#[test]
fn la_liste_des_noms_est_bornee() {
    let mut c = Caches::default();
    for n in 0..256 {
        assert_eq!(c.nom(&format!("appareil-{n}")), Ok(()));
    }
    assert_eq!(c.nom("un de trop"), Err(NomRefuse::TropNombreux));
    assert_eq!(c.nom("appareil-7"), Ok(()), "déjà là");
}

#[test]
fn une_racine_de_disque_n_est_pas_un_dossier_a_cacher() {
    let mut c = Caches::default();
    c.dossier(r"C:\", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    c.dossier("", journal_commun_coeur::nettoyage::DossierDuProfil::Profil);
    let lu = journal_commun_coeur::nettoyer(r"C: et C:\ sont pleins", &c, &sel());
    assert_eq!(lu.texte(), r"C: et C:\ sont pleins");
}
