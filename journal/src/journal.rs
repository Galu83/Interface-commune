//! Le journal, vu du logiciel.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use journal_commun_coeur::forme::{Heure, NiveauDeLigne};
use journal_commun_coeur::nettoyage::{Caches, NomRefuse, Sel, borner};
use journal_commun_coeur::rapport::Rapport;

use crate::bord::ACacher;
use crate::disque::{Disque, VraiDisque};
use crate::partage::{Ordre, Partage};
use crate::plume::Cahier;
use crate::reglages::{Refus, ReglagesDuJournal};
use crate::{ecrivain, plantage, relecture, sel};

/// Ce que l'arrêt attend, au plus.
pub(crate) const ARRET: Duration = Duration::from_millis(200);
/// Ce que le rapport attend que le fil « journal » ait écrit, au plus.
pub(crate) const RELECTURE: Duration = Duration::from_secs(1);

/// Le journal d'un logiciel. Il se copie (tous les exemplaires sont le même journal) et se donne
/// à qui en a besoin.
///
/// Rien ici n'attend le disque : chaque message est déposé, et un fil à part l'écrit. Rien n'est
/// fatal non plus : un disque qui refuse fait perdre des lignes, que le journal compte et dit dès
/// qu'il peut.
#[must_use = "le journal s'arrête quand son dernier exemplaire disparaît"]
#[derive(Clone)]
pub struct Journal {
    poignee: Arc<Poignee>,
}

/// Ce que tiennent tous les exemplaires ; le dernier qui part arrête le journal.
struct Poignee {
    partage: Arc<Partage>,
}

impl Drop for Poignee {
    fn drop(&mut self) {
        self.partage.arreter(ARRET);
    }
}

impl fmt::Debug for Journal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.partage().reglages.fmt(f)
    }
}

impl Journal {
    /// Ouvre le journal, toujours en « ajout seul », et pose son crochet de plantage : à faire
    /// avant d'ouvrir une fenêtre de l'interface commune, qui pose le sien.
    ///
    /// Refusé à un service de Windows et à un programme lancé en administrateur ([`Refus`]) : le
    /// logiciel continue sans journal. Un disque qui refuse n'est pas une erreur.
    pub fn ouvrir(reglages: ReglagesDuJournal) -> Result<Self, Refus> {
        let noms = reglages.accepter()?;
        let declaration = reglages
            .declaration
            .and_then(|d| Some(reglages.bord.declarations()?.join(format!("{}.json", d.nom))));
        let disque = VraiDisque::new(reglages.dossier.clone(), &noms, declaration);
        let journal = Self::monter(reglages, Arc::new(disque))?;
        plantage::poser(journal.partage());
        Ok(journal)
    }

    /// Le journal sur ce disque, sans crochet de plantage.
    pub(crate) fn monter(reglages: ReglagesDuJournal, disque: Arc<dyn Disque>) -> Result<Self, Refus> {
        let noms = reglages.accepter()?;
        let partage = Arc::new(Partage::new(reglages, noms, disque));
        ecrivain::lancer(&partage);
        Ok(Self {
            poignee: Arc::new(Poignee { partage }),
        })
    }

    pub(crate) fn partage(&self) -> &Arc<Partage> {
        &self.poignee.partage
    }

    /// Ce lancement est le seul : il a le droit de tourner le journal, de mettre de côté celui
    /// d'une ancienne version et de le déclarer. À appeler une fois le contrôle de la seconde copie
    /// passé ; jamais d'un programme d'appoint.
    pub fn devenir_principal(&self) {
        self.partage().ordonner(Ordre::Principal);
    }

    /// Note ce qui arrive d'ordinaire. `auteur` : la partie du logiciel qui note, un nom fixe.
    ///
    /// Le message est nettoyé, mais le nettoyage ne devine pas tout : jamais un titre de fenêtre,
    /// un texte de l'utilisateur ni un mot de passe.
    pub fn info(&self, auteur: &'static str, message: impl AsRef<str>) {
        self.deposer(Cahier::Ordinaire, NiveauDeLigne::Info, auteur, message.as_ref());
    }

    /// Note quelque chose d'anormal, sans gravité. Le même message, encore, est compté et non
    /// réécrit.
    pub fn attention(&self, auteur: &'static str, message: impl AsRef<str>) {
        self.deposer(
            Cahier::Ordinaire,
            NiveauDeLigne::Attention,
            auteur,
            message.as_ref(),
        );
    }

    /// Note quelque chose qui n'a pas marché. Le même message, encore, est compté et non réécrit.
    pub fn erreur(&self, auteur: &'static str, message: impl AsRef<str>) {
        self.deposer(Cahier::Ordinaire, NiveauDeLigne::Erreur, auteur, message.as_ref());
    }

    /// Note une ligne qui vient d'ailleurs (un autre programme), à l'heure qu'elle porte.
    pub fn noter_a(
        &self,
        heure: Heure,
        niveau: NiveauDeLigne,
        auteur: &'static str,
        message: impl AsRef<str>,
    ) {
        self.partage()
            .deposer(Cahier::Ordinaire, heure, niveau, auteur, message.as_ref());
    }

    /// Note au journal détaillé, si le mode est allumé : un fichier à part, jamais déclaré, jamais
    /// dans un rapport.
    pub fn detaille(&self, auteur: &'static str, message: impl AsRef<str>) {
        if self.detaille_allume() {
            self.deposer(Cahier::Detaille, NiveauDeLigne::Info, auteur, message.as_ref());
        }
    }

    /// Le mode détaillé est-il allumé ? Pour ne pas préparer un message qui ne s'écrirait pas.
    pub fn detaille_allume(&self) -> bool {
        self.partage().detaille()
    }

    /// Allume le mode détaillé. `depuis` : l'heure d'allumage (secondes depuis 1970), que le
    /// logiciel garde dans ses réglages ; il s'éteint seul 24 h après
    /// ([`DETAILLE_SECONDES`](crate::DETAILLE_SECONDES)).
    pub fn allumer_detaille(&self, depuis: u64) {
        self.partage().ordonner(Ordre::Detaille(Some(depuis)));
    }

    /// Éteint le mode détaillé : son fichier est effacé.
    pub fn eteindre_detaille(&self) {
        self.partage().ordonner(Ordre::Detaille(None));
    }

    /// Cache un nom de plus (un appareil, un réseau…) : il est remplacé dans tout ce qui n'est pas
    /// encore écrit. Un nom refusé parce que trop court ou trop courant n'est pas une panne ; de
    /// trop (256 sont déjà cachés), il ne l'est pas, et le journal le dit lui-même.
    pub fn cacher(&self, nom: &str) -> Result<(), NomRefuse> {
        let cache = self.partage().cacher(nom);
        if cache == Err(NomRefuse::TropNombreux) {
            self.attention(ecrivain::AUTEUR, "trop de noms à cacher : un nom ne l'est pas");
        }
        cache
    }

    /// Efface tout : le journal, ses copies, l'ancien mis de côté, le détaillé. `false` : rien ne
    /// le sera, le journal ne tourne pas (Windows a refusé de le lancer, ou il est arrêté) ; un
    /// fichier qui refuse de s'effacer, lui, est dit dans le journal.
    #[must_use = "l'utilisateur croirait son journal effacé"]
    pub fn effacer(&self) -> bool {
        self.partage().ordonner(Ordre::Effacer)
    }

    /// Le texte de « Signaler un problème », que l'utilisateur relit en entier. `description` : ce
    /// qu'il a écrit. Les 200 dernières lignes sont relues dans le journal à ce moment.
    ///
    /// Jamais sur le fil des fenêtres : le disque, ou Windows quand le logiciel vient de démarrer,
    /// peuvent se faire attendre.
    pub fn rapport(&self, description: &str) -> String {
        let partage = self.partage();
        self.vider(RELECTURE);
        let (caches, sel) = partage.secrets().unwrap_or_else(|| {
            // Le journal s'ouvre encore : on va demander nous-mêmes ce qu'il faut cacher.
            let mut caches = Caches::clone(&partage.caches());
            ACacher::rassembler(partage.bord()).verser(&mut caches);
            ACacher::lents(partage.bord()).verser(&mut caches);
            (Arc::new(caches), Sel::new(sel::neuf(partage.bord())))
        });
        let logiciel = partage.reglages.logiciel;
        let lignes = relecture::dernieres(partage.disque.as_ref(), &partage.noms, logiciel);
        let rapport = Rapport {
            logiciel,
            version: partage.reglages.version,
            windows: partage.bord().windows(),
            description: borner(description),
            lignes: lignes.as_deref(),
        };
        rapport.texte(&caches, &sel)
    }

    /// Attend, `au_plus` ce temps, que plus rien n'attende d'être écrit ; est-ce fait ? Ce que le
    /// disque a refusé est compté perdu, et n'attend plus.
    pub fn vider(&self, au_plus: Duration) -> bool {
        self.partage().vider(au_plus)
    }

    /// Arrête le journal : ce qui attend et les derniers bilans sont écrits, en 200 ms au plus. Les
    /// messages d'après sont perdus. Le dernier exemplaire qui disparaît le fait aussi ; mais
    /// `process::exit` n'en laisse pas le temps.
    pub fn arreter(&self) {
        self.partage().arreter(ARRET);
    }

    fn deposer(&self, cahier: Cahier, niveau: NiveauDeLigne, auteur: &'static str, message: &str) {
        let heure = self.partage().bord().heure();
        self.partage().deposer(cahier, heure, niveau, auteur, message);
    }
}
