//! Le fil « journal » : il prend les messages un par un, les nettoie et les écrit ; il tient les
//! fichiers et la déclaration comme `tenue` le décide.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use journal_commun_coeur::forme::{Heure, NiveauDeLigne};
use journal_commun_coeur::nettoyage::{Caches, Nettoye, Sel, nettoyer};
use journal_commun_coeur::repetitions::{Bilan, Repetitions};
use journal_commun_coeur::tenue::declaration::{Decision, Presente, Situation, decider};
use journal_commun_coeur::tenue::{self, ContenuLu, EtatDuJournal, OuvertureDuJournal, PertesDuJournal};

use crate::disque::Lu;
use crate::partage::{Depot, MINUTE, Message, Ordre, Partage, Tour};
use crate::plume::{Cahier, Note, Plume};
use crate::{fil, noms, plantage, sel};

/// L'auteur des lignes que le journal note lui-même.
pub(crate) const AUTEUR: &str = "journal";
/// Le fil tourne, et peut être relancé une fois.
const VIES: u32 = 2;
/// Ce qu'il note quand le sel neuf n'a pas pu être gardé.
pub(crate) const SEL_REFUSE: &str =
    "le sel n'a pas pu être gardé : les codes des noms changeront au prochain lancement";

/// Lance le fil « journal ». S'il ne peut pas l'être, les messages sont comptés perdus.
pub(crate) fn lancer(partage: &Arc<Partage>) {
    let sien = Arc::clone(partage);
    let lance = fil::lancer("journal", move || {
        plantage::ce_fil_est_le_journal();
        let mut ecrivain = Ecrivain::new(Arc::clone(&sien));
        for _ in 0..VIES {
            // Ce qu'il laisse en plantant reste valable : ses champs changent un à un.
            if catch_unwind(AssertUnwindSafe(|| ecrivain.tourner())).is_ok() {
                break;
            }
            sien.tombe();
        }
        sien.finir();
    });
    if lance.is_err() {
        partage.finir();
    }
}

/// Le fil « journal », et ce qu'il est seul à savoir.
struct Ecrivain {
    partage: Arc<Partage>,
    plume: Plume,
    repetitions: Repetitions,
    pertes: PertesDuJournal,
    /// Les fichiers sont ouverts.
    pret: bool,
    /// Les copies d'avant l'adoption n'ont pas encore été effacées.
    premiere: bool,
    principal: bool,
    /// Ce que `tenue` a dit du journal à la dernière ouverture, ou au dernier effacement.
    journal: EtatDuJournal,
    detaille: Option<u64>,
    /// L'effacement du journal détaillé a été refusé : à refaire.
    detaille_reste: bool,
    /// La déclaration n'a pas pu être posée ou retirée : à refaire.
    declaration_reste: bool,
    /// Les noms à cacher manquent, et c'est dit : le reste se dira à l'arrêt.
    muet: bool,
    /// Quand faire les bilans.
    minute: Duration,
}

impl Ecrivain {
    fn new(partage: Arc<Partage>) -> Self {
        Self {
            plume: partage.plume(),
            repetitions: Repetitions::default(),
            pertes: PertesDuJournal::default(),
            pret: false,
            premiere: false,
            principal: false,
            journal: EtatDuJournal::default(),
            detaille: partage.reglages.detaille,
            detaille_reste: false,
            declaration_reste: false,
            muet: false,
            minute: partage.bord().ecoule().saturating_add(MINUTE),
            partage,
        }
    }

    /// Tourne jusqu'à l'arrêt.
    fn tourner(&mut self) {
        self.plume.lacher();
        if !self.pret {
            self.preparer();
            self.pret = true;
        }
        loop {
            match self.partage.prendre(self.minute) {
                Tour::Depot(depot) => {
                    match depot {
                        Depot::Message(m) => self.message(&m),
                        Depot::Ordre(o) => self.ordre(&o),
                    }
                    if self.partage.vide() {
                        self.dire_les_pertes();
                        self.plume.lacher();
                    }
                }
                Tour::Minute => self.minute(),
                Tour::Arret => return self.finir(),
            }
        }
    }

    /// Apprend ce qu'il faut cacher, puis ouvre le journal. Si on ne le sait pas, aucun message ne
    /// s'écrira, mais les ordres (effacer, éteindre…) seront suivis.
    fn preparer(&mut self) {
        let (sel, sel_refuse) = self.sel();
        self.premiere = !self.partage.disque.adopte();
        noms::demander(&self.partage);
        let tous = self.partage.attendre_les_noms();
        if tous.is_some() {
            self.partage.connaitre(sel);
        }
        self.ouvrir();
        if tous == Some(false) {
            self.avertir("un nom à cacher se fait attendre : il n'est pas encore caché");
        }
        if sel_refuse {
            self.avertir(SEL_REFUSE);
        }
    }

    /// Le sel gardé, ou un neuf s'il n'y en a pas, ou s'il est abîmé ; et si ce neuf n'a pas pu
    /// être gardé (il ne servira qu'à ce lancement).
    fn sel(&self) -> (Sel, bool) {
        let disque = &self.partage.disque;
        let lu = disque.lire_sel();
        let (absent, tenu) = (matches!(lu, Lu::Absent), matches!(lu, Lu::Illisible));
        if let Some(garde) = sel_lu(lu) {
            return (Sel::new(garde), false);
        }
        let neuf = sel::neuf(self.partage.bord());
        if tenu {
            // Tenu par un autre programme, il ne se remplace pas : un sel d'un jour, comme prévu.
            return (Sel::new(neuf), false);
        }
        // Absent, il est créé, jamais remplacé : un autre lancement a pu le créer en même temps.
        // Abîmé, il est remplacé d'un coup.
        let texte = sel::ecrire(neuf);
        let pose = if absent {
            disque.creer_sel(&texte)
        } else {
            disque.garder_sel(&texte)
        };
        // Celui qui est gardé vaut pour tous les lancements, même s'il vient d'un autre : les
        // mêmes noms ont les mêmes codes.
        match sel_lu(disque.lire_sel()) {
            Some(garde) => (Sel::new(garde), false),
            None => (Sel::new(neuf), pose.is_err()),
        }
    }

    /// Ouvre le journal, au début puis quand ce lancement devient le principal.
    fn ouvrir(&mut self) {
        let disque = &self.partage.disque;
        let noms = &self.partage.noms;
        let journal = match disque.lire(noms.journal()) {
            Lu::Absent => ContenuLu::Rien,
            Lu::Etranger => ContenuLu::Inconnu,
            Lu::Illisible => ContenuLu::Illisible,
            Lu::Texte(t) => tenue::reconnaitre(&t, self.partage.reglages.logiciel),
        };
        let etat = OuvertureDuJournal {
            principal: self.principal,
            journal,
            premiere: self.premiere,
            ancien: disque.depuis(&noms.ancien(), self.partage.bord().secondes()),
            detaille: self.detaille_allume(),
        };
        let fait = self.plume.appliquer(tenue::ouvrir(noms, etat));
        let apres = tenue::ouvert(etat, fait);
        self.journal = apres.journal;
        self.detaille_reste = apres.detaille_a_effacer;
        if apres.adopter {
            // Refusé, le prochain lancement effacera encore les copies : rien d'avant ne reste.
            self.premiere = self.partage.disque.adopter().is_err();
        }
        self.declarer();
    }

    fn message(&mut self, m: &Message) {
        // Connus depuis `preparer`, ou jamais.
        let Some((caches, sel)) = self.partage.secrets() else {
            return self.pertes.perdre(1);
        };
        let propre = nettoyer(&m.texte, &caches, &sel);
        match m.cahier {
            Cahier::Detaille => {
                if self.detaille_allume() {
                    self.ecrire(Cahier::Detaille, m.heure, m.niveau, m.auteur, &propre);
                }
            }
            Cahier::Ordinaire => {
                let ecoule = self.partage.bord().ecoule();
                let sort = self.repetitions.noter(m.niveau, m.auteur, &propre, ecoule);
                if let Some(bilan) = sort.oubliee {
                    self.bilan(&bilan);
                }
                if sort.ecrire {
                    self.ecrire(Cahier::Ordinaire, m.heure, m.niveau, m.auteur, &propre);
                }
            }
        }
    }

    fn ordre(&mut self, o: &Ordre) {
        self.partage.attendre_le_secours(plantage::ATTENTE);
        match o {
            Ordre::Principal => {
                self.principal = true;
                self.ouvrir();
            }
            Ordre::Detaille(depuis) => {
                self.detaille = *depuis;
                if !self.detaille_allume() {
                    self.eteindre();
                }
                self.declarer();
            }
            Ordre::Effacer => self.effacer(),
        }
    }

    fn detaille_allume(&self) -> bool {
        tenue::detaille(self.detaille, self.partage.bord().secondes())
    }

    /// Le mode détaillé est éteint : son fichier s'efface.
    fn eteindre(&mut self) {
        self.partage.eteindre(self.detaille);
        self.detaille = None;
        let fait = self.plume.appliquer(tenue::eteindre_detaille(&self.partage.noms));
        self.detaille_reste = !fait;
    }

    fn effacer(&mut self) {
        // Un bilan redirait un message d'avant.
        self.repetitions = Repetitions::default();
        let fait = self.plume.appliquer(tenue::effacer(&self.partage.noms));
        self.journal = tenue::efface(self.journal, fait);
        if !fait {
            self.avertir("tout n'a pas pu être effacé");
        }
        self.declarer();
    }

    /// Note une attention du journal lui-même : un texte du code, qui n'a rien à cacher.
    fn avertir(&mut self, dit: &'static str) {
        let heure = self.partage.bord().heure();
        let dit = nettoyer(dit, &Caches::default(), &Sel::new([0; 16]));
        self.ecrire(Cahier::Ordinaire, heure, NiveauDeLigne::Attention, AUTEUR, &dit);
    }

    fn minute(&mut self) {
        let ecoule = self.partage.bord().ecoule();
        self.minute = ecoule.saturating_add(MINUTE);
        self.plume.reessayer();
        if self.detaille.is_some() && !self.detaille_allume() {
            self.eteindre();
            self.declarer();
        } else if self.detaille_reste && !self.detaille_allume() {
            self.eteindre();
        }
        if self.journal.a_rouvrir {
            self.ouvrir();
        } else if self.declaration_reste {
            self.declarer();
        }
        for bilan in self.repetitions.bilans(ecoule) {
            self.bilan(&bilan);
        }
        self.dire_les_plantages(false);
        self.dire_les_pertes();
    }

    /// L'arrêt : les derniers bilans, les dernières pertes.
    fn finir(&mut self) {
        for bilan in self.repetitions.arreter() {
            self.bilan(&bilan);
        }
        self.dire_les_plantages(true);
        self.muet = false;
        self.dire_les_pertes();
        self.plume.lacher();
    }

    fn bilan(&mut self, b: &Bilan) {
        let Some((caches, sel)) = self.partage.secrets() else {
            return;
        };
        let heure = self.partage.bord().heure();
        // Un nom a pu être ajouté depuis que ce message a été nettoyé.
        let propre = nettoyer(b.message.texte(), &caches, &sel);
        self.ecrire(Cahier::Ordinaire, heure, b.niveau, b.auteur, &propre);
    }

    /// Dit combien de plantages n'ont pas été notés, s'il y en a.
    fn dire_les_plantages(&mut self, tout_de_suite: bool) {
        if let Some(dit) = self.partage.plantages_tus(tout_de_suite) {
            let heure = self.partage.bord().heure();
            self.ecrire(Cahier::Ordinaire, heure, NiveauDeLigne::Erreur, AUTEUR, &dit);
        }
    }

    /// Écrit une ligne ; si c'est refusé, elle est comptée perdue.
    fn ecrire(
        &mut self,
        cahier: Cahier,
        heure: Heure,
        niveau: NiveauDeLigne,
        auteur: &'static str,
        m: &Nettoye,
    ) {
        if !self.tenter(cahier, heure, niveau, auteur, m) {
            self.pertes.perdre(1);
        }
    }

    fn tenter(
        &mut self,
        cahier: Cahier,
        heure: Heure,
        niveau: NiveauDeLigne,
        auteur: &'static str,
        message: &Nettoye,
    ) -> bool {
        let note = Note {
            heure,
            niveau,
            auteur,
            message,
        };
        let peut_tourner = self.journal.peut_tourner(self.principal);
        self.plume.ecrire(cahier, peut_tourner, &note)
    }

    /// Dit combien de lignes sont perdues, s'il y en a ; refusé, ce sera pour plus tard.
    fn dire_les_pertes(&mut self) {
        if self.muet {
            return;
        }
        self.pertes.perdre(self.partage.perdus());
        if let Some(dit) = self.pertes.a_dire() {
            let heure = self.partage.bord().heure();
            if self.tenter(Cahier::Ordinaire, heure, NiveauDeLigne::Attention, AUTEUR, &dit) {
                self.pertes.dites();
                self.muet = self.partage.secrets().is_none();
            }
        }
    }

    /// Pose ou retire la déclaration, comme `tenue` le décide.
    fn declarer(&mut self) {
        let Some(voulue) = self.partage.reglages.declaration else {
            return;
        };
        let disque = &self.partage.disque;
        let lu = disque.lire_declaration();
        let decision = decider(Situation {
            voulue: true,
            principal: self.principal,
            installe: voulue.installe,
            detaille: self.detaille_allume(),
            a_nous: self.journal.a_nous,
            chemin: disque.chemin_du_journal(),
            presente: match &lu {
                Lu::Absent => Presente::Non,
                Lu::Texte(t) => Presente::Oui(t),
                Lu::Etranger | Lu::Illisible => Presente::Illisible,
            },
        });
        let fait = match decision {
            Decision::Poser(texte) => disque.poser_declaration(&texte),
            Decision::Retirer => disque.retirer_declaration(),
            Decision::Laisser => Ok(()),
        };
        self.declaration_reste = fait.is_err();
    }
}

/// Le sel d'un fichier lu, s'il est bon.
fn sel_lu(lu: Lu) -> Option<[u8; 16]> {
    match lu {
        Lu::Texte(t) => sel::lire(&t),
        Lu::Absent | Lu::Etranger | Lu::Illisible => None,
    }
}
