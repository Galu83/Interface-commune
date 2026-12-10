//! Les répétitions : une même attention ou erreur n'est écrite qu'une fois ; les suivantes sont
//! comptées, puis dites en une ligne au bout de 10 min, puis 20, 40… jusqu'à 6 h, et à l'arrêt.
//!
//! Le temps est donné (une durée depuis un départ quelconque) ; s'il recule, il ne compte pas.

use std::time::Duration;

use crate::forme::Niveau;
use crate::nettoyage::Nettoye;

/// Le premier bilan d'une erreur répétée.
pub const PREMIER_BILAN: Duration = Duration::from_secs(10 * 60);
/// Le temps le plus long entre deux bilans ; aussi celui d'un silence qui fait oublier l'erreur.
pub const BILAN_LE_PLUS_ESPACE: Duration = Duration::from_secs(6 * 3600);
/// Les erreurs suivies à la fois.
pub const SUIVIES_MAX: usize = 64;

/// Ce qui est dit d'une erreur répétée : une ligne à écrire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bilan {
    /// L'importance du message répété.
    pub niveau: Niveau,
    /// Son auteur.
    pub auteur: &'static str,
    /// « répété 37 fois : … ».
    pub message: Nettoye,
}

/// Que faire d'un message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sort {
    /// L'écrire ; sinon, il est compté.
    pub ecrire: bool,
    /// Le bilan d'une autre erreur, oubliée pour faire de la place : à écrire avant.
    pub oubliee: Option<Bilan>,
}

/// Une erreur suivie.
#[derive(Debug, Clone)]
struct Suivie {
    niveau: Niveau,
    auteur: &'static str,
    message: Nettoye,
    fois: u64,
    derniere: Duration,
    pas: Duration,
    echeance: Duration,
}

impl Suivie {
    fn bilan(&self) -> Option<Bilan> {
        (self.fois > 0).then(|| Bilan {
            niveau: self.niveau,
            auteur: self.auteur,
            message: self.message.repete(self.fois),
        })
    }
}

/// Les erreurs répétées en cours.
#[derive(Debug, Clone, Default)]
pub struct Repetitions {
    suivies: Vec<Suivie>,
    maintenant: Duration,
}

impl Repetitions {
    /// Un message à noter. Une information s'écrit toujours ; deux messages qui diffèrent d'un
    /// chiffre sont deux messages.
    pub fn noter(
        &mut self,
        niveau: Niveau,
        auteur: &'static str,
        message: &Nettoye,
        maintenant: Duration,
    ) -> Sort {
        if niveau == Niveau::Info {
            return Sort {
                ecrire: true,
                oubliee: None,
            };
        }
        let maintenant = self.avancer(maintenant);
        let deja = |s: &&mut Suivie| s.niveau == niveau && s.auteur == auteur && s.message == *message;
        if let Some(s) = self.suivies.iter_mut().find(deja) {
            s.fois = s.fois.saturating_add(1);
            s.derniere = maintenant;
            return Sort {
                ecrire: false,
                oubliee: None,
            };
        }
        let oubliee = if self.suivies.len() >= SUIVIES_MAX {
            self.oublier_la_plus_vieille()
        } else {
            None
        };
        self.suivies.push(Suivie {
            niveau,
            auteur,
            message: message.clone(),
            fois: 0,
            derniere: maintenant,
            pas: PREMIER_BILAN,
            echeance: maintenant.saturating_add(PREMIER_BILAN),
        });
        Sort {
            ecrire: true,
            oubliee,
        }
    }

    /// Les bilans dont l'heure est venue (à demander chaque minute).
    pub fn bilans(&mut self, maintenant: Duration) -> Vec<Bilan> {
        let maintenant = self.avancer(maintenant);
        let mut dits = Vec::new();
        for s in self.suivies.iter_mut().filter(|s| maintenant >= s.echeance) {
            s.pas = match s.bilan() {
                Some(bilan) => {
                    dits.push(bilan);
                    s.pas.saturating_mul(2).min(BILAN_LE_PLUS_ESPACE)
                }
                // Rien depuis le dernier bilan : si elle revient, ce sera vite dit.
                None => PREMIER_BILAN,
            };
            s.fois = 0;
            s.echeance = maintenant.saturating_add(s.pas);
        }
        self.suivies
            .retain(|s| s.fois > 0 || maintenant.saturating_sub(s.derniere) < BILAN_LE_PLUS_ESPACE);
        dits
    }

    /// À l'arrêt : les derniers bilans ; tout est oublié.
    pub fn arreter(&mut self) -> Vec<Bilan> {
        self.suivies.drain(..).filter_map(|s| s.bilan()).collect()
    }

    /// Le temps, qui ne recule jamais.
    fn avancer(&mut self, maintenant: Duration) -> Duration {
        self.maintenant = self.maintenant.max(maintenant);
        self.maintenant
    }

    /// Oublie celle qu'on n'a plus vue depuis le plus longtemps, et rend son bilan.
    fn oublier_la_plus_vieille(&mut self) -> Option<Bilan> {
        let (n, _) = self.suivies.iter().enumerate().min_by_key(|(_, s)| s.derniere)?;
        self.suivies.remove(n).bilan()
    }
}
