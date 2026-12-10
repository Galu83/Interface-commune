//! Le fichier du sel (`journal-sel`) : `sel 1 <32 chiffres hexadécimaux>`.

use std::hash::{BuildHasher, RandomState};

use crate::bord::Bord;

/// Son nom.
pub(crate) const FICHIER: &str = "journal-sel";
/// Celui du fichier provisoire qui le remplace d'un coup.
pub(crate) const PROVISOIRE: &str = "journal-sel-neuf";
/// Ce qui le commence : sa version.
const DEBUT: &str = "sel 1 ";
/// Le sel, en chiffres hexadécimaux.
const CHIFFRES: usize = 32;

/// Le contenu du fichier.
pub(crate) fn ecrire(octets: [u8; 16]) -> String {
    format!("{DEBUT}{:032x}\n", u128::from_be_bytes(octets))
}

/// Le sel, ou `None` si le fichier est abîmé ou d'une autre version.
pub(crate) fn lire(texte: &str) -> Option<[u8; 16]> {
    let chiffres = texte.strip_prefix(DEBUT)?.strip_suffix('\n')?;
    let bons = chiffres.len() == CHIFFRES && chiffres.bytes().all(|b| b.is_ascii_hexdigit());
    let nombre = bons.then(|| u128::from_str_radix(chiffres, 16).ok()).flatten()?;
    Some(nombre.to_be_bytes())
}

/// Un sel neuf, tiré au hasard par Windows ; à défaut, par Rust.
pub(crate) fn neuf(bord: &dyn Bord) -> [u8; 16] {
    bord.hasard().unwrap_or_else(|| {
        let tirage = || u128::from(RandomState::new().hash_one(()));
        (tirage() << 64 | tirage()).to_be_bytes()
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn aller_et_retour_et_refus_d_un_fichier_abime() {
        let sel = *b"un sel d'essai !";
        assert_eq!(lire(&ecrire(sel)), Some(sel));
        assert_eq!(lire(&ecrire([0; 16])), Some([0; 16]));
        let bon = ecrire(sel);
        for abime in [
            String::new(),
            bon.trim_end().to_string(),
            bon.replace("sel 1", "sel 2"),
            bon.replace('\n', "0\n"),
            bon.replacen(char::is_numeric, "g", 2),
            format!("sel 1 +{:031x}\n", 7),
        ] {
            assert_eq!(lire(&abime), None);
        }
    }
}
