//! Les essais du cœur du journal, par la seule façade publique. Toutes les données sont
//! inventées : utilisateur `exemple`, PC `POSTE-INVENTE`, adresses réservées aux documentations.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "des essais : un plantage est justement ce qui les fait échouer"
)]

mod adresses;
mod bornes;
mod chemins;
mod declaration;
mod forme;
mod intact;
mod lecteur_kvmsoft;
mod noms;
mod numeros;
mod plantage;
mod proprietes;
mod rapport;
mod repetitions;
mod tenue;

use journal_commun_coeur::nettoyage::DossierDuProfil;
use journal_commun_coeur::{Caches, Sel, nettoyer};

/// Le sel des essais.
pub fn sel() -> Sel {
    Sel::new(*b"un sel d'essai !")
}

/// Ce que le PC inventé cache.
pub fn caches() -> Caches {
    let mut c = Caches::default();
    c.dossier(r"C:\Users\exemple", DossierDuProfil::Profil);
    c.dossier(r"C:\Users\exemple\AppData\Local\", DossierDuProfil::Local);
    c.dossier(r"C:\Users\exemple\AppData\Roaming", DossierDuProfil::Itinerant);
    c.dossier(
        r"C:\Users\exemple\AppData\Local\Temp",
        DossierDuProfil::Provisoire,
    );
    c.dossier(r"D:\Comptes\Hélène Inventée", DossierDuProfil::Profil);
    for nom in [
        "Exemple",
        "POSTE-INVENTE",
        "POSTE",
        "Hélène Inventée",
        "Casque de Zoé",
    ] {
        c.nom(nom).unwrap();
    }
    c
}

/// Le message nettoyé sur le PC inventé.
pub fn propre(texte: &str) -> String {
    nettoyer(texte, &caches(), &sel()).texte().to_string()
}

/// Le texte, chaque empreinte (`#` et six chiffres) ramenée à `#*`.
pub fn sans_codes(texte: &str) -> String {
    let c: Vec<char> = texte.chars().collect();
    let mut sortie = String::new();
    let mut i = 0;
    while i < c.len() {
        sortie.push(c[i]);
        let code = c
            .iter()
            .skip(i + 1)
            .take(6)
            .filter(|x| x.is_ascii_hexdigit())
            .count()
            == 6;
        if c[i] == '#' && code {
            sortie.push('*');
            i += 6;
        }
        i += 1;
    }
    sortie
}

/// Chaque ligne du tableau : le message, et ce qu'il devient (les codes ramenés à `#*`) ; un
/// second nettoyage n'y change plus rien.
pub fn verifier(tableau: &[(&str, &str)]) {
    for (avant, apres) in tableau {
        let lu = propre(avant);
        assert_eq!(sans_codes(&lu), *apres, "{avant}");
        assert_eq!(propre(&lu), lu, "nettoyé deux fois : {avant}");
    }
}

/// Rien de `secrets` ne reste dans ce que devient `texte` (ni casse ni accents ne comptent).
pub fn rien_ne_reste(texte: &str, secrets: &[&str]) {
    let lu = propre(texte);
    let bas = lu.to_lowercase();
    for s in secrets {
        assert!(
            !bas.contains(&s.to_lowercase()),
            "« {s} » reste : {texte:?} → {lu:?}"
        );
    }
    assert_eq!(propre(&lu), lu, "nettoyé deux fois : {texte:?}");
}
