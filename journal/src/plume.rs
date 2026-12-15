//! La plume : la seule chose qui écrit une ligne au journal, et elle n'accepte qu'un message
//! nettoyé. Elle tient le fichier ouvert le temps d'une rafale, et le fait tourner au besoin.

use std::io::{self, ErrorKind};
use std::sync::Arc;

use journal_commun_coeur::forme::{Heure, NiveauDeLigne, composer};
use journal_commun_coeur::nettoyage::Nettoye;
use journal_commun_coeur::tenue::{Ecriture, Noms, Operation, avant_d_ecrire, tourner, tourner_detaille};

use crate::bord::Bord;
use crate::disque::{Disque, Ouvert};

/// Les lignes écrites sans rouvrir le fichier. Si un autre programme l'a tourné entre-temps,
/// c'est ce qui part au plus dans la copie.
pub(crate) const RAFALE: u32 = 64;

/// Une ligne composée d'un message nettoyé, fin de ligne comprise. Le disque n'accepte rien
/// d'autre.
pub(crate) struct LignePrete(String);

impl LignePrete {
    fn new(note: &Note<'_>) -> Self {
        Self(composer(note.heure, note.niveau, note.auteur, note.message) + "\n")
    }

    /// Ce qui va sur le disque.
    pub(crate) fn octets(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

/// Lequel des deux journaux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cahier {
    /// Le journal.
    Ordinaire,
    /// Le journal détaillé.
    Detaille,
}

/// Une chose à écrire.
pub(crate) struct Note<'a> {
    pub(crate) heure: Heure,
    pub(crate) niveau: NiveauDeLigne,
    pub(crate) auteur: &'static str,
    pub(crate) message: &'a Nettoye,
}

/// Le fichier tenu ouvert.
struct EnMain {
    cahier: Cahier,
    fichier: Box<dyn Ouvert>,
    restent: u32,
}

/// Ce qui écrit.
pub(crate) struct Plume {
    disque: Arc<dyn Disque>,
    /// La date de ce qui est mis de côté.
    bord: Arc<dyn Bord>,
    logiciel: &'static str,
    noms: Noms,
    en_main: Option<EnMain>,
    /// Ceux dont la fin abîmée n'a pas pu être reprise (un autre programme les tient) : chaque
    /// essai peut attendre une seconde.
    tenus: Vec<Cahier>,
}

impl Plume {
    pub(crate) fn new(
        disque: Arc<dyn Disque>,
        bord: Arc<dyn Bord>,
        logiciel: &'static str,
        noms: Noms,
    ) -> Self {
        Self {
            disque,
            bord,
            logiciel,
            noms,
            en_main: None,
            tenus: Vec::new(),
        }
    }

    /// Écrit une ligne ; `false` : elle est perdue. `peut_tourner` : ce lancement a le droit de
    /// faire tourner le fichier.
    pub(crate) fn ecrire(&mut self, cahier: Cahier, peut_tourner: bool, note: &Note<'_>) -> bool {
        let ligne = LignePrete::new(note);
        let fait = self.ajouter(cahier, peut_tourner, &ligne);
        if fait.is_err() {
            self.lacher();
        }
        matches!(fait, Ok(true))
    }

    /// Ajoute la ligne, après avoir tourné au besoin ; `false` : le fichier est plein.
    fn ajouter(&mut self, cahier: Cahier, mut peut_tourner: bool, ligne: &LignePrete) -> io::Result<bool> {
        let ajout = u64::try_from(ligne.octets().len()).unwrap_or(u64::MAX);
        loop {
            let fichier = self.prendre(cahier)?;
            match avant_d_ecrire(fichier.taille()?, ajout, peut_tourner) {
                Ecriture::Ecrire => return fichier.ajouter(ligne).map(|()| true),
                Ecriture::Perdre => return Ok(false),
                Ecriture::Tourner => {
                    self.appliquer(match cahier {
                        Cahier::Ordinaire => tourner(&self.noms),
                        Cahier::Detaille => tourner_detaille(&self.noms),
                    });
                    // Refusé : la taille le redira, et on continue dedans.
                    peut_tourner = false;
                }
            }
        }
    }

    /// Le fichier, ouvert, et commencé s'il ne l'était pas.
    fn prendre(&mut self, cahier: Cahier) -> io::Result<&mut dyn Ouvert> {
        let garde = self
            .en_main
            .take()
            .filter(|m| m.cahier == cahier && m.restent > 0);
        let mut en_main = match garde {
            Some(m) => m,
            None => EnMain {
                cahier,
                fichier: self.ouvrir(cahier)?,
                restent: RAFALE,
            },
        };
        en_main.restent = en_main.restent.saturating_sub(1);
        Ok(self.en_main.insert(en_main).fichier.as_mut())
    }

    fn ouvrir(&mut self, cahier: Cahier) -> io::Result<Box<dyn Ouvert>> {
        let nom = match cahier {
            Cahier::Ordinaire => self.noms.journal().to_string(),
            Cahier::Detaille => self.noms.detaille(),
        };
        // Repris, il peut être vide : il reste alors à le commencer.
        for _ in 0..2 {
            match self.disque.ouvrir(&nom) {
                Ok(f) if f.taille()? > 0 => {
                    if f.bien_fini()? {
                        return Ok(f);
                    }
                    drop(f);
                    if self.tenus.contains(&cahier) {
                        return Err(ErrorKind::WouldBlock.into());
                    }
                    if let Err(e) = self.disque.reprendre(&nom, self.logiciel) {
                        self.tenus.push(cahier);
                        return Err(e);
                    }
                }
                Ok(f) => {
                    drop(f);
                    self.disque.commencer(&nom, self.logiciel)?;
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    self.disque.commencer(&nom, self.logiciel)?;
                }
                Err(e) => return Err(e),
            }
        }
        self.disque.ouvrir(&nom)
    }

    /// Referme le fichier : les autres programmes en font ce qu'ils veulent.
    pub(crate) fn lacher(&mut self) {
        self.en_main = None;
    }

    /// Les fichiers tenus ailleurs peuvent être essayés de nouveau.
    pub(crate) fn reessayer(&mut self) {
        self.tenus.clear();
    }

    /// Fait ces opérations, dans l'ordre ; `false` si l'une d'elles est refusée (les autres sont
    /// faites).
    pub(crate) fn appliquer(&mut self, operations: Vec<Operation>) -> bool {
        self.lacher();
        self.reessayer();
        let mut tout = true;
        for operation in operations {
            let fait = match operation {
                Operation::Effacer(nom) => self.disque.effacer(&nom),
                Operation::Renommer { de, vers } => self.renommer(&de, &vers),
                Operation::Commencer(nom) => self.disque.commencer(&nom, self.logiciel),
            };
            tout &= fait.is_ok();
        }
        tout
    }

    fn renommer(&self, de: &str, vers: &str) -> io::Result<()> {
        self.disque.renommer(de, vers)?;
        // Le journal mis de côté se garde 30 jours à partir d'aujourd'hui, pas de sa dernière
        // ligne.
        if vers == self.noms.ancien() {
            self.disque.dater(vers, self.bord.secondes())
        } else {
            Ok(())
        }
    }
}
