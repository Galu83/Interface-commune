//! Ce que le nettoyage doit cacher sur ce PC : les dossiers du profil et les noms, donnés par
//! l'appelant ; et le sel des empreintes.

use std::cmp::Reverse;
use std::fmt;
use std::hash::Hasher;
// Le remplaçant proposé (`DefaultHasher`) n'a pas de clé : sans elle, un nom se devinerait en
// l'essayant. Celui-ci est SipHash 2-4, dont le résultat ne changera pas.
#[allow(deprecated, reason = "le seul de la bibliothèque standard qui prend une clé")]
use std::hash::SipHasher;

use crate::texte::{modele_de_dossier, modele_de_nom, plier};

/// Les noms donnés par le logiciel, au plus ; ceux du PC ont leur place à part.
pub const NOMS_MAX: usize = 256;

/// Un nombre (un numéro de série) se cache à partir de tant de chiffres : plus court, ce serait
/// aussi bien une taille ou une durée.
const CHIFFRES_MIN: usize = 6;

/// Trop courants pour désigner quelqu'un (pliés, sans blanc) : les cacher rendrait le journal
/// illisible.
const COURANTS: [&str; 34] = [
    "admin",
    "administrateur",
    "administrator",
    "compte",
    "corp",
    "default",
    "defaultuser",
    "defaultuser0",
    "desktop",
    "domain",
    "domaine",
    "guest",
    "home",
    "internal",
    "intra",
    "intranet",
    "invite",
    "lan",
    "laptop",
    "local",
    "localhost",
    "microsoft",
    "ordinateur",
    "owner",
    "proprietaire",
    "public",
    "root",
    "system",
    "systeme",
    "test",
    "user",
    "utilisateur",
    "windows",
    "workgroup",
];

/// Le sel : un nombre tiré au hasard à l'installation, qui entre dans chaque empreinte. Un nom ne
/// se devine pas en l'essayant, et le même appareil n'a pas le même code sur deux PC.
#[derive(Clone, PartialEq, Eq)]
pub struct Sel(u64, u64);

impl Sel {
    /// Le sel fait de ces seize octets, tirés au hasard par l'appelant.
    pub fn new(octets: [u8; 16]) -> Self {
        let tout = u128::from_le_bytes(octets);
        Self((tout & u128::from(u64::MAX)) as u64, (tout >> 64) as u64)
    }

    /// Le code à la place d'une valeur : six chiffres hexadécimaux, les mêmes quelle que soit
    /// l'écriture (casse, accents).
    #[allow(deprecated, reason = "voir l'import de SipHasher")]
    pub(crate) fn empreinte(&self, valeur: impl IntoIterator<Item = char>) -> String {
        let plie: String = valeur.into_iter().flat_map(plier).collect();
        let mut h = SipHasher::new_with_keys(self.0, self.1);
        h.write(plie.as_bytes());
        format!("{:06x}", h.finish() & 0x00FF_FFFF)
    }
}

/// Le sel ne s'affiche jamais, pas même dans un essai raté. Il n'est écrit que dans son fichier.
impl fmt::Debug for Sel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sel(…)")
    }
}

/// Un dossier du profil, et ce qui le remplace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DossierDuProfil {
    /// Le profil lui-même.
    Profil,
    /// Les données locales des logiciels.
    Local,
    /// Les données des logiciels qui suivent l'utilisateur.
    Itinerant,
    /// Les fichiers provisoires.
    Provisoire,
}

impl DossierDuProfil {
    pub(crate) const TOUS: [Self; 4] = [Self::Profil, Self::Local, Self::Itinerant, Self::Provisoire];

    /// Ce qui s'écrit à sa place.
    pub const fn marque(self) -> &'static str {
        match self {
            Self::Profil => "%USERPROFILE%",
            Self::Local => "%LOCALAPPDATA%",
            Self::Itinerant => "%APPDATA%",
            Self::Provisoire => "%TEMP%",
        }
    }
}

/// Pourquoi un nom n'est pas caché.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NomRefuse {
    /// Moins de trois lettres ou chiffres ; moins de six, s'il n'y a que des chiffres.
    TropCourt,
    /// Un mot trop courant (`user`, `admin`…).
    TropCourant,
    /// [`NOMS_MAX`] noms sont déjà retenus : celui-ci n'est pas caché.
    TropNombreux,
}

/// Un nom à cacher, plié.
#[derive(Clone)]
pub(crate) struct Nom {
    pub(crate) modele: Vec<char>,
    /// Son nom court à l'ancienne (`EXEMPL~1`), sans le `~1`.
    pub(crate) court: Option<Vec<char>>,
    /// Donné par Windows, et non par le logiciel : il ne compte pas dans [`NOMS_MAX`].
    du_pc: bool,
}

/// Les dossiers et les noms à cacher. La liste ne fait que s'allonger.
#[derive(Clone, Default)]
pub struct Caches {
    pub(crate) dossiers: Vec<(Vec<char>, DossierDuProfil)>,
    pub(crate) noms: Vec<Nom>,
}

/// Le contenu est privé : seulement les nombres.
impl fmt::Debug for Caches {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Caches({} dossiers, {} noms)",
            self.dossiers.len(),
            self.noms.len()
        )
    }
}

impl Caches {
    /// Cache un dossier du profil et tout ce qui le suit. Un même dossier peut être donné sous
    /// plusieurs écritures (son chemin court, par exemple) ; une racine de disque est ignorée.
    pub fn dossier(&mut self, chemin: &str, quoi: DossierDuProfil) {
        let modele = modele_de_dossier(chemin);
        if modele.len() > 3 && !self.dossiers.iter().any(|(m, _)| *m == modele) {
            self.dossiers.push((modele, quoi));
            // Le plus précis d'abord : le dossier local est sous le profil.
            self.dossiers.sort_by_key(|(m, _)| Reverse(m.len()));
        }
    }

    /// Cache un nom (session, PC, appareil…) partout où il est un mot entier, dès trois lettres.
    /// Un nom en plusieurs mots est cherché entier : pour cacher aussi chaque mot, les donner un
    /// par un.
    pub fn nom(&mut self, nom: &str) -> Result<(), NomRefuse> {
        self.ajouter(nom, false)
    }

    /// Cache un nom de ce PC (session, compte, PC) : même quand le logiciel en a donné
    /// [`NOMS_MAX`], il a sa place.
    pub fn nom_du_pc(&mut self, nom: &str) -> Result<(), NomRefuse> {
        self.ajouter(nom, true)
    }

    fn ajouter(&mut self, nom: &str, du_pc: bool) -> Result<(), NomRefuse> {
        let modele = modele_de_nom(nom);
        let signes = modele.iter().filter(|x| x.is_alphanumeric()).count();
        let des_lettres = modele.iter().any(|x| x.is_alphabetic());
        if signes < if des_lettres { 3 } else { CHIFFRES_MIN } {
            return Err(NomRefuse::TropCourt);
        }
        let colle: String = modele.iter().filter(|x| x.is_alphanumeric()).collect();
        if COURANTS.contains(&colle.as_str()) {
            return Err(NomRefuse::TropCourant);
        }
        if let Some(deja) = self.noms.iter_mut().find(|n| n.modele == modele) {
            deja.du_pc |= du_pc;
            return Ok(());
        }
        if !du_pc && self.noms.iter().filter(|n| !n.du_pc).count() >= NOMS_MAX {
            return Err(NomRefuse::TropNombreux);
        }
        let court = (modele.len() > 8 || colle.chars().count() < modele.len())
            .then(|| colle.chars().take(6).collect());
        self.noms.push(Nom { modele, court, du_pc });
        // Le plus long d'abord : « poste-invente » avant « poste ».
        self.noms.sort_by_key(|n| Reverse(n.modele.len()));
        Ok(())
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le calcul de l'empreinte est bien SipHash 2-4, le sel pour clé : l'exemple de ses auteurs
    /// (la clé 00 à 0f, le message 00 à 0e, `a129ca6149be45e5`) donne ses six derniers chiffres.
    /// Les codes ne changeront pas d'une version à l'autre de Rust.
    #[test]
    fn le_calcul_est_siphash() {
        let sel = Sel::new(std::array::from_fn(|n| n as u8));
        assert_eq!(sel.empreinte((0..15u8).map(char::from)), "be45e5");
        // Un mot, plié avant d'être compté (« exemple ») : calculé une fois, hors de Rust, son code ne
        // change plus.
        assert_eq!(sel.empreinte("Éxemple".chars()), "f41a31");
    }

    /// Le sel change le code ; la casse et les accents, non.
    #[test]
    fn une_empreinte_depend_du_sel_et_pas_de_l_ecriture() {
        let (un, deux) = (Sel::new([1; 16]), Sel::new([2; 16]));
        let e = |s: &Sel, t: &str| s.empreinte(t.chars());
        assert_eq!(e(&un, "Éxemple"), e(&un, "eXEMPLE"));
        assert_ne!(e(&un, "exemple"), e(&deux, "exemple"));
        assert_ne!(e(&un, "exemple"), e(&un, "exempla"));
        assert_eq!(e(&un, "x").len(), 6);
    }

    /// Rien de privé dans ce qu'un essai raté afficherait.
    #[test]
    fn l_affichage_de_mise_au_point_ne_dit_rien() {
        let mut caches = Caches::default();
        caches.dossier(r"C:\Users\exemple", DossierDuProfil::Profil);
        caches.nom("Exemple").unwrap();
        let vu = format!("{caches:?} {:?}", Sel::new([7; 16]));
        assert_eq!(vu, "Caches(1 dossiers, 1 noms) Sel(…)");
    }
}
