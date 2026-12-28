//! La garantie du nettoyage : ce qu'une règle reconnaît, seule, dans le texte d'origine est caché
//! dans le résultat, à trois exceptions près (`morceau_d_un_nom`). Aucune ne peut découvrir ce qu'une
//! autre cachait.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "des essais : un plantage est justement ce qui les fait échouer"
)]

#[path = "../../tests/essais/formes.rs"]
#[allow(dead_code, reason = "la liste commune ; tout ne sert pas ici")]
mod formes;
mod options;

use formes::{COLLES, DEBUTS, RESEAU, SEULES, TROUVEES};
use proptest::prelude::*;

use super::*;
use crate::texte::{a, ecrit, lettre};

fn caches() -> Caches {
    let mut c = Caches::default();
    c.dossier(r"C:\Users\exemple", DossierDuProfil::Profil);
    c.dossier(r"D:\Comptes\Hélène Inventée", DossierDuProfil::Profil);
    for nom in ["Exemple", "POSTE-INVENTE", "Hélène Inventée", "Casque de Zoé"] {
        c.nom(nom).unwrap();
    }
    c
}

/// Les mots d'un texte, même d'une lettre : les paires d'une adresse matérielle en sont.
fn mots(texte: &str) -> impl Iterator<Item = &str> {
    texte.split(|x| !lettre(x)).filter(|m| !m.is_empty())
}

/// La seconde exception, telle que `docs/SECURITE.md` la déclare, et pas plus large : derrière quelle
/// marque, écrite de `debut` à `fin`, et suivie de quoi, une donnée peut se lire.
fn exception_declaree(c: &[char], debut: usize, fin: usize) -> bool {
    let blanc = a(c, fin).is_whitespace();
    match (a(c, debut), a(c, fin - 1)) {
        // `#numéro-…`, et un dossier du profil (`%TEMP%`) : ce qui leur est collé, jamais un blanc.
        ('#', _) | ('%', '%') => fin < c.len() && !blanc,
        // `C:\…`, `%TEMP%\…` : un blanc ou un signe (une lettre ou un séparateur
        // derrière eux, et ce n'est plus une marque).
        (_, '…') => fin < c.len(),
        // `<adresse>`, `<nom#…>` : rien.
        _ => false,
    }
}

/// Où le texte d'origine écrit déjà une marque, derrière laquelle une donnée peut se lire.
fn dans_une_marque(c: &[char]) -> Vec<bool> {
    let (mut dedans, mut i) = (vec![false; c.len()], 0);
    while i < c.len() {
        let fin = i + marques::longueur(c, i).unwrap_or(0);
        if fin > i {
            dedans[i..fin].fill(exception_declaree(c, i, fin));
        }
        i = fin.max(i + 1);
    }
    dedans
}

/// Ce qu'une règle reconnaît seule et qui se lit pourtant dans le résultat ; hors de ce que
/// l'exception des marques déclare si `sauf_les_marques`.
fn se_lit_encore(texte: &str, sauf_les_marques: bool) -> Vec<String> {
    let (caches, sel) = (caches(), Sel::new([7; 16]));
    let c: Vec<char> = visibles(texte).chars().collect();
    let texte_de = |debut, fin| entre(&c, debut, fin).iter().collect::<String>();
    let (mut pris, mut neufs, mut reconnus) = (vec![false; c.len()], String::new(), Vec::new());
    let mut trouves = Vec::new();
    let passe = dans_une_marque(&c);
    for regle in REGLES {
        // La règle seule, essayée à chaque lettre : sans `reperer`, qui en saute pour aller vite, et
        // que cet essai doit donc pouvoir prendre en faute. `trouves` ne sert qu'à l'exception.
        let seule: Vec<Morceau> = (0..c.len())
            .filter(|i| !(sauf_les_marques && passe[*i]))
            .filter_map(|i| regle(&c, i, &caches, &sel, &trouves).filter(|m| m.fin > i))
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
        // Une empreinte aussi, et le `1B1C:0A51` d'un appareil : avec la lettre collée, ils feraient un
        // mot (`…44c` et `clé`).
        let empreinte = [(0, 14), (9, 23)]
            .into_iter()
            .find(|(devant, _)| ecrit(&lu, i + devant, "#numéro-") && (*devant == 0 || a(&lu, i + 4) == ':'));
        let marque = marques::longueur(&lu, i)
            .or(lecteur.then_some(4))
            .or(empreinte.map(|(_, longueur)| longueur));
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
        .map(|(texte, _)| (texte, se_lit_encore(texte, true)))
        .filter(|(_, mots)| !mots.is_empty())
        .collect();
    assert!(fautes.is_empty(), "{} fautes : {fautes:#?}", fautes.len());
}

/// Une règle oubliée dans `SEULES` (ou `RESEAU`) ne serait jamais essayée collée à autre chose :
/// chacune doit y être la première à reconnaître une donnée au moins, à la première lettre où l'une
/// d'elles reconnaît. La première, car la règle des chemins rend aussi ce que reconnaît celle des
/// appareils, et celle du réseau reconnaît aussi le milieu d'un chemin aux `\\` doublés.
#[test]
fn chaque_regle_a_sa_donnee_dans_la_liste() {
    let (caches, sel) = (caches(), Sel::new([7; 16]));
    let premiere = |donnee: &str| {
        let c: Vec<char> = donnee.chars().collect();
        (0..c.len()).find_map(|i| {
            REGLES
                .iter()
                .position(|regle| regle(&c, i, &caches, &sel, &[]).is_some())
        })
    };
    let servies: Vec<usize> = SEULES
        .iter()
        .chain(RESEAU)
        .filter_map(|d| premiere(d.0))
        .collect();
    for rang in 0..REGLES.len() {
        assert!(
            servies.contains(&rang),
            "la règle n° {} de `REGLES` n'a aucune donnée dans `SEULES` (tests/essais/formes.rs)",
            rang + 1
        );
    }
}

/// La seconde exception : une marque écrite dans le texte d'origine. Derrière un
/// chemin abrégé et un blanc ou un signe, une donnée se lit ; collée par un séparateur, elle est cachée,
/// sauf derrière `#numéro-…`. Chaque forme déclarée sert encore.
#[test]
fn une_marque_du_texte_d_origine_laisse_lire_ce_qui_la_suit() {
    let propre = |texte: &str| nettoyer(texte, &caches(), &Sel::new([7; 16])).texte().to_string();
    for texte in [
        r"C:\… Zorglub\plan.txt",
        r"%TEMP%\… Zorglub\plan.txt",
        r"C:\…:8080\Zorglub",
        r"C:\…-Zorglub\plan.txt",
        r"#numéro-1a2b3c\Zorg\lub\plan.txt",
        r"#numéro-1a2b3c\\zorglub\commun",
    ] {
        assert_eq!(propre(texte), texte);
        assert!(se_lit_encore(texte, true).is_empty(), "{texte}");
        assert!(!se_lit_encore(texte, false).is_empty(), "{texte}");
    }
    // Collée à un dossier du profil, une donnée se lit en partie.
    let colle = "%USERPROFILE%zorglub@example.com";
    assert_eq!(propre(colle), "%USERPROFILE%zorglub@<adresse>");
    assert!(se_lit_encore(colle, true).is_empty());
    assert!(!se_lit_encore(colle, false).is_empty());
    for texte in [
        r"#numéro-1a2b3c Zorg\lub\plan.txt",
        r"%USERPROFILE% Zorg\lub\plan.txt",
        "%USERPROFILE% zorglub@example.com",
        r"C:\…\Zorglub\plan.txt",
        r"%APPDATA%\…\Zorglub.txt",
        r"%USERPROFILE%\Zorglub\plan.txt",
        r"<réseau>\Zorglub\plan.txt",
        r"<chemin>\Zorglub\plan.txt",
        r"<adresse>\Zorglub\plan.txt",
        r"<nom#1a2b3c>\Zorglub\plan.txt",
    ] {
        assert!(
            !propre(texte).to_lowercase().contains("zorg"),
            "{texte} → {}",
            propre(texte)
        );
    }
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

/// Toutes les marques, comme un texte d'origine peut en écrire : collées à la suite, devant un blanc,
/// un signe ou un port.
fn deja_posees() -> Vec<String> {
    let fixes = marques::MARQUES.into_iter();
    let dossiers = DossierDuProfil::TOUS.into_iter().map(DossierDuProfil::marque);
    let autres = [r"C:\…", r"%TEMP%\…", "#numéro-1a2b3c", "<nom#1a2b3c>"];
    fixes
        .chain(dossiers)
        .chain(autres)
        .flat_map(|marque| ["", " ", "-", ".", ":8080", ":8080/"].map(|suite| format!("{marque}{suite}")))
        .collect()
}

/// Des données de la liste, collées bout à bout, derrière une marque parfois.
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
    let debuts: Vec<String> = DEBUTS
        .iter()
        .map(|d| d.to_string())
        .chain(deja_posees())
        .collect();
    let une = (
        prop::sample::select(debuts),
        prop::sample::select(COLLES),
        prop::sample::select(donnees),
        prop::sample::select(fins),
    );
    prop::collection::vec(une.prop_map(|(a, b, c, d)| [a.as_str(), b, c, d].concat()), 1..5)
        .prop_map(|m| m.concat())
}

/// Les tirages par propriété : `PROPTEST_CASES` en demande davantage, jamais moins de 4 096.
fn tirages() -> ProptestConfig {
    let defaut = ProptestConfig::default();
    ProptestConfig {
        cases: defaut.cases.max(4096),
        ..defaut
    }
}

proptest! {
    #![proptest_config(tirages())]

    #[test]
    fn tout_ce_qu_une_regle_reconnait_est_cache_au_hasard(texte in collees()) {
        let restes = se_lit_encore(&texte, true);
        prop_assert!(restes.is_empty(), "{:?} : {:?} → {:?}", restes, texte,
            nettoyer(&texte, &caches(), &Sel::new([7; 16])).texte());
    }
}
