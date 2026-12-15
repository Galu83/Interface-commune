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
        // La règle seule, essayée à chaque lettre : sans `reperer`, qui en saute pour aller vite, et
        // que cet essai doit donc pouvoir prendre en faute. `trouves` ne sert qu'à l'exception.
        let seule: Vec<Morceau> = (0..c.len())
            .filter_map(|i| {
                regle(&c, i, &caches, &sel).filter(|m| m.fin > i && !morceau_d_un_nom(&c, i, m, &trouves))
            })
            .collect();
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
        // Le nom commence au mot qui annonce : il n'en est pas un morceau.
        ("\"serial.example.com : ABCDEF", "ABCDEF"),
    ] {
        assert!(!propre(texte).contains(cache), "{texte} → {}", propre(texte));
    }
}

/// Des données longues : leur fin est loin de leur début, plus loin que 64 lettres.
const LONGUES: [&str; 6] = [
    r"C:\Zorglub\un dossier au nom vraiment tres long pour un simple essai de relecture\puis un autre encore plus long que le premier\plan.txt",
    r"zorglub\un_dossier_au_nom_vraiment_tres_long_pour_un_simple_essai_de_relecture\puis_un_autre_encore_plus_long_que_le_premier\plan.txt",
    "https://zorglub.example.com/un/chemin/vraiment/tres/long/pour/un/simple/essai/de/relecture/puis/un/autre/encore/plus/long?clef=commun",
    r"\\nas-zorglub\commun\un dossier au nom vraiment tres long pour un simple essai de relecture\puis un autre encore plus long\plan.txt",
    "série : AB12 3456 CD78 9012 EF34 5678 AB90 1234 CD56 7890 EF12 3456 AB78 9012 CD34 5678 EF90 1234",
    r"\\?\hid#vid_1b1c&pid_0a51&mi_01&col02#7&1a2b3c4d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}\zorglub-commun-plan",
];

/// Des données de la liste, collées bout à bout.
fn collees() -> impl Strategy<Value = String> {
    // Des données plus longues que ce que `reperer` relit, aussi.
    let donnees: Vec<&str> = SEULES.iter().chain(RESEAU).map(|d| d.0).chain(LONGUES).collect();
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
