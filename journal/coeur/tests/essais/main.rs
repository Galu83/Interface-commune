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
mod apres_ouverture;
mod bornes;
mod chemins;
mod compiles;
mod coupees;
mod declaration;
mod entourage;
mod forme;
mod formes;
mod groupes;
mod intact;
mod lecteur_kvmsoft;
mod limites;
mod noms;
mod numeros;
mod options;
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

/// Le texte, chaque empreinte (`#numéro-` ou `<nom#`, et six chiffres) ramenée à `#*`.
pub fn sans_codes(texte: &str) -> String {
    let code = |t: &str| {
        let code: String = t.chars().take(6).collect();
        let chiffres = code
            .chars()
            .all(|x| x.is_ascii_hexdigit() && !x.is_ascii_uppercase());
        (code.len() == 6 && chiffres).then_some(6)
    };
    let mut sortie = String::new();
    let mut reste = texte;
    while let Some((avant, apres)) = reste.split_once('#') {
        sortie.push_str(avant);
        sortie.push('#');
        reste = apres;
        let numero = apres.strip_prefix("numéro-");
        if let Some(fin) = numero.and_then(|t| Some(&t[code(t)?..])) {
            sortie.push('*');
            reste = fin;
        } else if avant.ends_with("<nom")
            && let Some(n) = code(apres)
        {
            sortie.push('*');
            reste = &apres[n..];
        }
    }
    sortie + reste
}

/// Chaque ligne du tableau : le message, et ce qu'il devient (les codes ramenés à `#*`) ; un
/// second nettoyage n'y change plus rien.
pub fn verifier(tableau: &[(&str, &str)]) {
    for (avant, apres) in tableau {
        let lu = propre(avant);
        assert_eq!(sans_codes(&lu), *apres, "{avant}");
        assert_eq!(propre(&lu), lu, "nettoyé deux fois : {avant}");
        marques_tenues(avant, &lu);
    }
}

/// Les marques que le nettoyage a posées (`<…>`, absentes du message de départ) tiennent : leurs
/// mots cachés comme des noms, un second nettoyage les laisse telles quelles. Une marque neuve
/// qu'une règle poserait sans la déclarer dans `marques.rs` serait reprise, et l'essai le dirait.
fn marques_tenues(avant: &str, lu: &str) {
    let mut c = caches();
    let mut posees = Vec::new();
    let mut reste = lu;
    while let Some((_, apres)) = reste.split_once('<') {
        reste = apres;
        let Some((dedans, _)) = apres.split_once('>') else {
            break;
        };
        let marque = format!("<{dedans}>");
        if dedans.is_empty() || dedans.contains('<') || avant.contains(&marque) {
            continue;
        }
        for mot in dedans.split(|x: char| !x.is_alphanumeric()) {
            // Un mot trop court ou trop courant n'est pas caché : il ne reprendrait rien.
            c.nom(mot).unwrap_or_default();
        }
        posees.push(marque);
    }
    let texte = posees.join(" ");
    let relu = nettoyer(&texte, &c, &sel());
    assert_eq!(
        relu.texte(),
        texte,
        "une marque reprise au second nettoyage : {avant}"
    );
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
