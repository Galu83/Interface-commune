//! Le chien de garde de la sonde : l'unique fil de surveillance des fils inscrits, et celui
//! des créations de fenêtre. Chacun lit l'heure et l'état, demande au cœur
//! (`ic_coeur::gestes::sonde`) ce qu'il faut en dire, et l'écrit au journal.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use ic_coeur::gestes::sonde as coeur;

use crate::bords::ignorer::ignorer;
use crate::bords::lanceur::lancer;
use crate::bords::verrou::verrou;

use super::{FILS, Fil, delais, noter};

// ---------------------------------------------------------------------------------------
// La surveillance des fils

/// La surveillance des fils : la décision « bloqué » du cœur, nourrie des compteurs des
/// [`Fil`]s. L'heure est donnée à chaque tour.
pub(crate) struct SurveillanceDesFils {
    decision: coeur::Surveillance<usize, Instant>,
}

impl SurveillanceDesFils {
    /// Une surveillance sans pas connu : un grand écart entre deux tours reste un blocage.
    #[cfg(test)]
    pub(crate) fn new(blocage: Duration) -> SurveillanceDesFils {
        SurveillanceDesFils {
            decision: coeur::Surveillance::new(blocage),
        }
    }

    /// Comme [`SurveillanceDesFils::new`], pour une boucle qui tourne tous les `pas` : un écart bien
    /// plus long entre deux tours est une veille du PC ([`coeur::est_une_veille`]) ; les repères
    /// de tous les fils repartent de zéro, sans alerte, avec une seule ligne au journal.
    pub(crate) fn avec_pas(blocage: Duration, pas: Duration) -> SurveillanceDesFils {
        SurveillanceDesFils {
            decision: coeur::Surveillance::avec_pas(blocage, pas),
        }
    }

    /// Lit les compteurs de `fils` à `maintenant` ; `ecrire` reçoit les lignes à journaliser.
    pub(super) fn tour(&mut self, maintenant: Instant, fils: &[Arc<Fil>], ecrire: &mut dyn FnMut(String)) {
        let releves: Vec<_> = fils.iter().map(Fil::releve).collect();
        for c in self.decision.tour(maintenant, &releves) {
            ecrire(c.ligne());
        }
    }

    /// Un tour, puis le signal de réveil de chaque fil qui n'est pas au repos (il a un pas
    /// entier pour battre avant le tour suivant). Un fil au repos ([`super::au_repos`]) n'est
    /// jamais réveillé : il attend un message, il n'est pas bloqué. Rend le nombre de signaux
    /// envoyés. Le signal n'attend jamais : un réveil bloqué n'arrête que lui.
    pub(super) fn tour_et_reveils(
        &mut self,
        maintenant: Instant,
        fils: &[Arc<Fil>],
        ecrire: &mut dyn FnMut(String),
    ) -> usize {
        self.tour(maintenant, fils, ecrire);
        let mut signaux = 0;
        for f in fils.iter().filter(|f| !f.est_au_repos()) {
            if let Some(r) = &f.reveil {
                ignorer(
                    r.try_send(()),
                    "un signal attend déjà d'être lu, ou le fil est fini",
                );
                signaux += 1;
            }
        }
        signaux
    }
}

/// Lance l'unique fil de surveillance (une seule fois pour le programme).
pub(super) fn demarrer_la_surveillance() {
    // ÉTAT GLOBAL : un seul fil de surveillance pour tout le programme, quel que soit le fil
    // inscrit le premier.
    static UNE_FOIS: OnceLock<()> = OnceLock::new();
    UNE_FOIS.get_or_init(|| {
        let d = delais();
        // Sans ce fil (lancement refusé, déjà noté), rien n'est surveillé, le logiciel marche.
        lancer("sonde", move || {
            let mut s = SurveillanceDesFils::avec_pas(d.blocage, d.pas);
            let mut avant = Instant::now();
            loop {
                std::thread::sleep(d.pas);
                let maintenant = Instant::now();
                if coeur::est_une_veille(maintenant.saturating_duration_since(avant), d.pas) {
                    // Une reprise que Windows n'aurait pas signalée (WM_POWERBROADCAST) : le
                    // dessin des fenêtres attend aussi la fin du réveil.
                    crate::bords::reprise::reveil();
                }
                avant = maintenant;
                let fils: Vec<Arc<Fil>> = verrou(&FILS).clone();
                // Le nombre de signaux ne sert qu'aux essais.
                s.tour_et_reveils(maintenant, &fils, &mut noter);
            }
        });
    });
}

// ---------------------------------------------------------------------------------------
// Le chien de garde des créations de fenêtre

/// Le seuil en millisecondes : celui du cœur ([`coeur::SEUIL_DE_CREATION`], 3 s, qui tient
/// dans un `u64`), que les essais raccourcissent.
// ÉTAT GLOBAL : lu par le fil du chien des créations, qui n'a pas d'autre entrée ; seuls les
// essais le changent.
static SEUIL_CREATION_MS: AtomicU64 = AtomicU64::new(coeur::SEUIL_DE_CREATION.as_millis() as u64);

#[cfg(test)]
pub(super) fn regler_le_seuil_de_creation(seuil: Duration) {
    SEUIL_CREATION_MS.store(
        u64::try_from(seuil.as_millis()).unwrap_or(u64::MAX),
        Ordering::Release,
    );
}

fn seuil_de_creation() -> Duration {
    Duration::from_millis(SEUIL_CREATION_MS.load(Ordering::Acquire))
}

// ÉTAT GLOBAL : les créations en cours, posées par le fil qui crée la fenêtre et lues par le
// chien des créations (un autre fil) ; `creation` est appelée sans poignée.
static CREATIONS: Mutex<Vec<coeur::EnCreation<Instant>>> = Mutex::new(Vec::new());
// ÉTAT GLOBAL : le numéro de la prochaine création, même raison que `CREATIONS`.
static PROCHAINE_CREATION: AtomicU64 = AtomicU64::new(1);

/// Une création de fenêtre en cours : à garder pendant tout l'appel qui crée la fenêtre.
/// Si l'appel dure plus que le seuil ([`SEUIL_CREATION_MS`] : le [`coeur::SEUIL_DE_CREATION`],
/// que seuls les essais raccourcissent), sans doute parce qu'il ne rend jamais la main (un
/// blocage dans la création de la fenêtre ou de son contexte OpenGL, sans panique ni erreur),
/// un fil à part écrit au journal le nom de la fenêtre et depuis quand elle dure ; puis une ligne
/// quand l'appel finit, avec la durée. Le nom est la clé de la fenêtre, jamais son titre.
pub(crate) struct Creation {
    id: u64,
}

/// Commence la surveillance de la création de la fenêtre `nom`.
pub(crate) fn creation(nom: &str) -> Creation {
    let id = PROCHAINE_CREATION.fetch_add(1, Ordering::AcqRel);
    verrou(&CREATIONS).push(coeur::EnCreation {
        id,
        nom: nom.to_string(),
        debut: Instant::now(),
        signalee: false,
    });
    demarrer_le_chien_des_creations();
    Creation { id }
}

impl Drop for Creation {
    fn drop(&mut self) {
        let fini = {
            let mut l = verrou(&CREATIONS);
            l.iter().position(|c| c.id == self.id).map(|i| l.remove(i))
        };
        if let Some(ligne) = fini.and_then(|c| coeur::fin_de_creation(&c, Instant::now())) {
            noter(ligne);
        }
    }
}

/// Lance l'unique fil du chien de garde des créations (une seule fois pour le programme). Il
/// regarde souvent ([`coeur::pas_des_creations`]) et ne fait rien d'autre.
fn demarrer_le_chien_des_creations() {
    // ÉTAT GLOBAL : un seul chien des créations pour tout le programme.
    static UNE_FOIS: OnceLock<()> = OnceLock::new();
    UNE_FOIS.get_or_init(|| {
        // Sans ce fil (lancement refusé, déjà noté), rien n'est surveillé, le logiciel marche.
        lancer("chien-des-creations", || {
            let mut dernier = Instant::now();
            loop {
                let seuil = seuil_de_creation();
                let pas = coeur::pas_des_creations(seuil);
                std::thread::sleep(pas);
                let lignes = {
                    let mut l = verrou(&CREATIONS);
                    coeur::tour_des_creations(&mut l, Instant::now(), &mut dernier, pas, seuil)
                };
                for ligne in lignes {
                    noter(ligne);
                }
            }
        });
    });
}
