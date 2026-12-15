//! La garantie du nettoyage : tout ce qu'une règle reconnaît, seule, dans le texte d'origine est
//! caché dans le résultat. Aucune ne peut découvrir ce qu'une autre cachait.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "des essais : un plantage est justement ce qui les fait échouer"
)]

#[path = "../../tests/essais/formes.rs"]
#[allow(dead_code, reason = "la liste commune ; tout ne sert pas ici")]
mod formes;

use formes::{COLLES, DEBUTS, RESEAU, SEULES, TROUVEES};
use proptest::prelude::*;

use super::*;
use crate::texte::lettre;

fn caches() -> Caches {
    let mut c = Caches::default();
    c.dossier(r"C:\Users\exemple", DossierDuProfil::Profil);
    c.dossier(r"D:\Comptes\Hélène Inventée", DossierDuProfil::Profil);
    for nom in ["Exemple", "POSTE-INVENTE", "Hélène Inventée", "Casque de Zoé"] {
        c.nom(nom).unwrap();
    }
    c
}

/// Les mots d'un texte, de trois lettres au moins.
fn mots(texte: &str) -> impl Iterator<Item = &str> {
    texte.split(|x| !lettre(x)).filter(|m| m.chars().count() >= 3)
}

/// Ce qu'une règle reconnaît seule et qui se lit pourtant dans le résultat.
fn se_lit_encore(texte: &str) -> Vec<String> {
    let (caches, sel) = (caches(), Sel::new([7; 16]));
    let c: Vec<char> = visibles(texte).chars().collect();
    let texte_de = |debut, fin| entre(&c, debut, fin).iter().collect::<String>();
    let (mut pris, mut neufs, mut reconnus) = (vec![false; c.len()], String::new(), Vec::new());
    let mut trouves = Vec::new();
    for regle in REGLES {
        // La règle seule ; `trouves` ne sert qu'à l'exception.
        let seule = reperer(&c, |c, i| {
            regle(c, i, &caches, &sel).filter(|m| !morceau_d_un_nom(c, i, m, &trouves))
        });
        for m in &seule {
            pris[m.debut..m.fin].fill(true);
            reconnus.push(texte_de(m.debut, m.fin));
            neufs += &m.neuf;
            neufs.push('\0');
        }
        trouves.extend(seule);
        trouves = reunir(trouves);
    }
    let ailleurs: String = c
        .iter()
        .zip(&pris)
        .map(|(x, pris)| if *pris { '\0' } else { *x })
        .collect();
    let lu: Vec<char> = nettoyer(texte, &caches, &sel).texte().chars().collect();
    let (mut reste, mut i) = (String::new(), 0);
    while let Some(x) = lu.get(i) {
        // `C:\…` aussi quand elle suit une lettre : `vu\\?\C:\x` devient `vuC:\…`.
        let lecteur = entre(&lu, i + 1, i + 4) == [':', '\\', '…'];
        let marque = marques::longueur(&lu, i).or(lecteur.then_some(4));
        reste.push(if marque.is_some() { '\0' } else { *x });
        i += marque.unwrap_or(1);
    }
    let combien = |dans: &str, mot: &str| dans.matches(mot).count();
    reconnus
        .iter()
        .flat_map(|r| mots(r))
        .filter(|m| combien(&reste, m) > combien(&ailleurs, m) + combien(&neufs, m))
        .map(String::from)
        .collect()
}

#[test]
fn tout_ce_qu_une_regle_reconnait_est_cache() {
    let fautes: Vec<_> = TROUVEES
        .iter()
        .map(|(texte, _)| (texte, se_lit_encore(texte)))
        .filter(|(_, mots)| !mots.is_empty())
        .collect();
    assert!(fautes.is_empty(), "{} fautes : {fautes:#?}", fautes.len());
}

/// L'exception, des deux côtés : l'erreur derrière un dossier « Série » se lit, une donnée au même
/// endroit est cachée ; et elle ne vaut que dans un nom déjà repéré.
#[test]
fn un_mot_qui_annonce_dans_un_nom_laisse_lire_l_erreur() {
    let sel = Sel::new([7; 16]);
    let propre = |texte: &str| nettoyer(texte, &caches(), &sel).texte().to_string();
    for (texte, lu) in [
        (r"D:\Série : accès refusé", r"D:\… : accès refusé"),
        (
            r"lu C:\Users\exemple\Série : absent",
            r"lu %USERPROFILE%\… : absent",
        ),
        (r"\\nas\Série : absent", "<réseau> : absent"),
        ("nas-serial.example.com : absent", "<adresse> : absent"),
        (r"%NOM%\S/N AB12 (os error 5)", r"%NOM%\… (os error 5)"),
    ] {
        assert_eq!(propre(texte), lu);
    }
    for (texte, cache) in [
        (r"D:\Série : AB12 3456", "AB12"),
        (r"D:\Série : Hélène Inventée", "Inventée"),
        (r"D:\Série : D:\Zorglub\x", "Zorglub"),
        (r"D:\x, série : ABCDEF", "ABCDEF"),
        (r"\\nas\Série : AB12 3456", "AB12"),
        (r"\\Série : ABCDEF", "ABCDEF"),
        ("nas-serial.example.com : AB12 3456", "AB12"),
        (r"a\b\Série : ABCDEF", "ABCDEF"),
    ] {
        assert!(!propre(texte).contains(cache), "{texte} → {}", propre(texte));
    }
}

/// Des données de la liste, collées bout à bout.
fn collees() -> impl Strategy<Value = String> {
    let donnees: Vec<&str> = SEULES.iter().chain(RESEAU).map(|d| d.0).collect();
    let fins = vec![
        "",
        " : lu",
        ", vu",
        "\n",
        "\"",
        " »",
        ")",
        "\\",
        " (os error 5)",
        ";fin",
        " puis ",
    ];
    let une = (
        prop::sample::select(DEBUTS),
        prop::sample::select(COLLES),
        prop::sample::select(donnees),
        prop::sample::select(fins),
    );
    prop::collection::vec(une.prop_map(|(a, b, c, d)| [a, b, c, d].concat()), 1..5).prop_map(|m| m.concat())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: ProptestConfig::default().cases.max(4096), ..ProptestConfig::default() })]

    #[test]
    fn tout_ce_qu_une_regle_reconnait_est_cache_au_hasard(texte in collees()) {
        let restes = se_lit_encore(&texte);
        prop_assert!(restes.is_empty(), "{:?} : {:?} → {:?}", restes, texte,
            nettoyer(&texte, &caches(), &Sel::new([7; 16])).texte());
    }
}
