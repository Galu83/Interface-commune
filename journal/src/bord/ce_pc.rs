//! Le vrai PC : des questions posées à Windows.

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use journal_commun_coeur::forme::Heure;
use journal_commun_coeur::nettoyage::DossierDuProfil;
use journal_commun_coeur::rapport::Windows;
use journal_commun_coeur::tenue::declaration;

use super::{Bord, Compte, appels, avec_ses_domaines, avec_ses_mots};

/// Les dossiers du profil, tels que les variables d'environnement les donnent.
const VARIABLES: [(&str, DossierDuProfil); 5] = [
    ("USERPROFILE", DossierDuProfil::Profil),
    ("LOCALAPPDATA", DossierDuProfil::Local),
    ("APPDATA", DossierDuProfil::Itinerant),
    ("TEMP", DossierDuProfil::Provisoire),
    ("TMP", DossierDuProfil::Provisoire),
];

/// Le domaine du PC, tel que les variables d'environnement le donnent.
const DOMAINES: [&str; 2] = ["USERDOMAIN", "USERDNSDOMAIN"];

/// Le premier Windows 10 (son numéro de construction).
const DIX: u32 = 10_240;
/// Le premier Windows 11.
const ONZE: u32 = 22_000;

/// Ce PC, tel que Windows le décrit.
pub struct BordWindows {
    depart: Instant,
}

impl BordWindows {
    /// Ce PC.
    pub fn new() -> Self {
        Self {
            depart: Instant::now(),
        }
    }
}

impl Default for BordWindows {
    fn default() -> Self {
        Self::new()
    }
}

impl Bord for BordWindows {
    fn heure(&self) -> Heure {
        appels::heure().unwrap_or(Heure::INCONNUE)
    }

    fn secondes(&self) -> u64 {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    fn ecoule(&self) -> Duration {
        self.depart.elapsed()
    }

    fn dossiers(&self) -> Vec<(PathBuf, DossierDuProfil)> {
        let variables = VARIABLES
            .iter()
            .filter_map(|(nom, quoi)| Some((PathBuf::from(std::env::var_os(nom)?), *quoi)));
        let connus = [
            DossierDuProfil::Profil,
            DossierDuProfil::Local,
            DossierDuProfil::Itinerant,
        ]
        .into_iter()
        .filter_map(|quoi| Some((appels::dossier(quoi)?, quoi)));
        variables.chain(connus).collect()
    }

    fn noms(&self) -> Vec<String> {
        let session = appels::session();
        // Le dossier du profil ne porte pas toujours le nom de la session.
        let profils = self
            .dossiers()
            .into_iter()
            .filter(|(_, quoi)| *quoi == DossierDuProfil::Profil)
            .filter_map(|(chemin, _)| Some(chemin.file_name()?.to_str()?.to_string()));
        let personnes = session.into_iter().chain(profils).chain(appels::noms_affiches());
        let mut noms: Vec<String> = personnes.flat_map(|n| avec_ses_mots(&n)).collect();
        noms.extend(appels::noms_du_pc());
        let variables = DOMAINES.iter().filter_map(|d| std::env::var(d).ok());
        let domaines = variables.chain(appels::domaine_du_pc());
        noms.extend(domaines.flat_map(|d| avec_ses_domaines(&d)));
        noms
    }

    fn noms_lents(&self) -> Vec<String> {
        // JAMAIS EN PRODUCTION : aucun nom ne se fait attendre, tout se lit sur ce PC (plus rien
        // n'est demandé au réseau). L'attente des noms lents (`noms.rs`, `Savoir::Rapides`) ne
        // sert donc qu'aux essais. Elle reste : `Bord` est public, les essais des projets
        // l'implémentent ; et un nom lent, s'il revenait, ne doit pas retenir le journal
        // (`docs/DECISIONS.md`).
        Vec::new()
    }

    fn compte(&self) -> Compte {
        // Windows ne le dit pas : on ne prend pas le risque.
        appels::compte().unwrap_or(Compte::Service)
    }

    fn windows(&self) -> Windows {
        match appels::construction() {
            Some(n) if n >= ONZE => Windows::Onze,
            Some(n) if n >= DIX => Windows::Dix,
            Some(_) | None => Windows::Autre,
        }
    }

    fn hasard(&self) -> Option<[u8; 16]> {
        appels::hasard()
    }

    fn declarations(&self) -> Option<PathBuf> {
        Some(appels::dossier(DossierDuProfil::Local)?.join(declaration::DOSSIER))
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Windows répond. Rien de ce qu'il dit ne s'affiche, même si l'essai échoue.
    #[test]
    fn windows_repond_a_chaque_question() {
        let pc = BordWindows::new();
        assert!(pc.heure() > Heure::new(2026, 1, 1, 0, 0, 0, 0).unwrap());
        assert!(pc.secondes() > 1_700_000_000);
        assert!(pc.ecoule() <= pc.ecoule());
        assert_ne!(pc.windows(), Windows::Autre);
        assert!(pc.hasard().is_some() && pc.hasard() != pc.hasard());
        let dossiers = pc.dossiers();
        for quoi in [
            DossierDuProfil::Profil,
            DossierDuProfil::Local,
            DossierDuProfil::Itinerant,
            DossierDuProfil::Provisoire,
        ] {
            let trouve = dossiers.iter().any(|(c, q)| *q == quoi && c.is_absolute());
            assert!(trouve, "{quoi:?}");
        }
        assert!(pc.declarations().is_some_and(|d| d.is_absolute()));
        assert!(appels::session().is_some_and(|s| !s.is_empty()));
        assert!(!appels::noms_du_pc().is_empty());
        assert!(appels::compte().is_some());
        let mal_finis = pc.noms().iter().filter(|n| n.contains('\0')).count();
        assert_eq!(mal_finis, 0, "un nom garde la fin de son tampon");
    }

    /// Les noms à cacher sont ceux de la session, du dossier du profil et du PC, et seulement eux ;
    /// les variables d'environnement disent les mêmes. Aucune valeur ne s'affiche si l'essai échoue.
    #[test]
    fn les_noms_sont_ceux_de_ce_pc() {
        let pc = BordWindows::new();
        // Le temps écoulé avance : lu encore et encore, sans attendre, il finit par changer. Lu un
        // nombre borné de fois (bien plus qu'il n'en faut à l'horloge du PC, qui change toutes les
        // 100 ns au plus) : une horloge arrêtée fait échouer l'essai, sans le bloquer.
        const LECTURES_MAX: u32 = 10_000_000;
        let avant = pc.ecoule();
        let apres = (0..LECTURES_MAX).map(|_| pc.ecoule()).find(|e| *e != avant);
        assert!(apres > Some(avant), "le temps écoulé n'avance pas");
        let noms = pc.noms();
        let a = |nom: &str| noms.iter().any(|n| n.eq_ignore_ascii_case(nom));
        let variable = |nom| std::env::var(nom).unwrap_or_default();
        let session = appels::session().unwrap_or_default();
        assert!(session.eq_ignore_ascii_case(&variable("USERNAME")));
        assert!(a(&session));
        // Le nom du PC vient de Windows, pas seulement de la variable du domaine, qui le répète.
        let du_pc = appels::noms_du_pc();
        assert!(
            du_pc
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&variable("COMPUTERNAME")))
        );
        assert!(du_pc.iter().all(|n| !n.is_empty()));
        let profil = PathBuf::from(variable("USERPROFILE"));
        assert!(a(profil.file_name().and_then(|n| n.to_str()).unwrap_or("?")));
        // Les autres dossiers du profil n'y mettent pas leur nom (« Roaming », « Local »).
        assert!(!a("Roaming") && !a("Local"));
        assert!(pc.noms_lents().is_empty());
        let ici = std::env::current_dir().unwrap();
        assert!(appels::chemin_court(&ici).is_some_and(|c| c.is_dir()));
    }
}
