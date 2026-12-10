//! Le fil « journal » : il prend les messages un par un, les nettoie et les écrit ; il tient les
//! fichiers et la déclaration comme `tenue` le décide.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use journal_commun_coeur::forme::{Heure, Niveau, relire};
use journal_commun_coeur::nettoyage::{Nettoye, Sel, nettoyer};
use journal_commun_coeur::rapport::LIGNES_MAX;
use journal_commun_coeur::repetitions::{Bilan, Repetitions};
use journal_commun_coeur::tenue::declaration::{Decision, Presente, Situation, decider};
use journal_commun_coeur::tenue::{self, Contenu, Ouverture, Pertes};

use crate::bord::ACacher;
use crate::disque::Lu;
use crate::partage::{Depot, MINUTE, Message, Ordre, Partage, Tour};
use crate::plume::{Cahier, Note, Plume};
use crate::{fil, plantage, sel};

/// L'auteur des lignes que le journal note lui-même.
pub(crate) const AUTEUR: &str = "journal";
/// Le fil tourne, et peut être relancé une fois.
const VIES: u32 = 2;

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
    pertes: Pertes,
    /// Les fichiers sont ouverts.
    pret: bool,
    /// La pièce n'avait jamais servi à ce logiciel.
    premiere: bool,
    principal: bool,
    /// Toutes les lignes du journal ont été nettoyées.
    a_nous: bool,
    detaille: Option<u64>,
    /// L'effacement du journal détaillé a été refusé : à refaire.
    detaille_reste: bool,
    /// La déclaration n'a pas pu être posée ou retirée : à refaire.
    declaration_reste: bool,
    /// Quand faire les bilans.
    minute: Duration,
}

impl Ecrivain {
    fn new(partage: Arc<Partage>) -> Self {
        Self {
            plume: partage.plume(),
            repetitions: Repetitions::default(),
            pertes: Pertes::default(),
            pret: false,
            premiere: false,
            principal: false,
            a_nous: false,
            detaille: partage.reglages.detaille,
            detaille_reste: false,
            declaration_reste: false,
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

    /// Apprend ce qu'il faut cacher, puis ouvre le journal.
    fn preparer(&mut self) {
        let sel = self.sel();
        let pc = ACacher::rassembler(self.partage.bord());
        self.partage.connaitre(&pc, sel);
        self.ouvrir();
    }

    /// Le sel gardé, ou un neuf s'il n'y en a pas, ou s'il est abîmé.
    fn sel(&mut self) -> Sel {
        let lu = self.partage.disque.lire_sel();
        self.premiere = matches!(lu, Lu::Absent);
        let garde = match lu {
            Lu::Texte(t) => sel::lire(&t),
            Lu::Absent | Lu::Illisible => None,
        };
        Sel::new(garde.unwrap_or_else(|| {
            let neuf = sel::neuf(self.partage.bord());
            // Refusé, il ne servira qu'à ce lancement ; et chaque lancement se croirait le premier.
            if self.partage.disque.garder_sel(&sel::ecrire(neuf)).is_err() {
                self.premiere = false;
            }
            neuf
        }))
    }

    /// Ouvre le journal, au début puis quand ce lancement devient le principal.
    fn ouvrir(&mut self) {
        let disque = &self.partage.disque;
        let noms = &self.partage.noms;
        let journal = match disque.lire(noms.journal()) {
            Lu::Absent => Contenu::Rien,
            Lu::Illisible => Contenu::Inconnu,
            Lu::Texte(t) => {
                let contenu = tenue::reconnaitre(&t, self.partage.reglages.logiciel);
                if contenu == Contenu::ANous && !self.pret {
                    self.reprendre(&t);
                }
                contenu
            }
        };
        let gestes = tenue::ouvrir(
            noms,
            Ouverture {
                principal: self.principal,
                journal,
                premiere: self.premiere,
                ancien: disque.depuis(&noms.ancien()),
                detaille: self.detaille_allume(),
            },
        );
        let fait = self.plume.appliquer(gestes);
        self.a_nous = journal != Contenu::Inconnu || (self.principal && fait);
        self.detaille_reste = self.principal && !fait && !self.detaille_allume();
        self.declarer();
    }

    /// Retient les dernières lignes d'avant ce lancement.
    fn reprendre(&self, journal: &str) {
        self.partage.oublier_les_lignes();
        let lignes: Vec<&str> = journal.lines().filter(|l| relire(l).is_some()).collect();
        for l in lignes.iter().skip(lignes.len().saturating_sub(LIGNES_MAX)) {
            self.partage.retenir((*l).to_string());
        }
    }

    fn message(&mut self, m: &Message) {
        // Connus depuis `preparer`.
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
        self.partage.oublier_les_lignes();
        let fait = self.plume.appliquer(tenue::effacer(&self.partage.noms));
        self.a_nous |= fait;
        if !fait && let Some((caches, sel)) = self.partage.secrets() {
            let dit = nettoyer("tout n'a pas pu être effacé", &caches, &sel);
            let heure = self.partage.bord().heure();
            self.ecrire(Cahier::Ordinaire, heure, Niveau::Attention, AUTEUR, &dit);
        }
        self.declarer();
    }

    fn minute(&mut self) {
        let ecoule = self.partage.bord().ecoule();
        self.minute = ecoule.saturating_add(MINUTE);
        if self.detaille.is_some() && !self.detaille_allume() {
            self.eteindre();
            self.declarer();
        } else if self.detaille_reste && !self.detaille_allume() {
            self.eteindre();
        }
        if self.declaration_reste {
            self.declarer();
        }
        for bilan in self.repetitions.bilans(ecoule) {
            self.bilan(&bilan);
        }
        self.dire_les_pertes();
    }

    /// L'arrêt : les derniers bilans, les dernières pertes.
    fn finir(&mut self) {
        for bilan in self.repetitions.arreter() {
            self.bilan(&bilan);
        }
        self.dire_les_pertes();
        self.plume.lacher();
    }

    fn bilan(&mut self, b: &Bilan) {
        let heure = self.partage.bord().heure();
        self.ecrire(Cahier::Ordinaire, heure, b.niveau, b.auteur, &b.message);
    }

    /// Écrit une ligne ; si c'est refusé, elle est comptée perdue.
    fn ecrire(&mut self, cahier: Cahier, heure: Heure, niveau: Niveau, auteur: &'static str, m: &Nettoye) {
        if !self.tenter(cahier, heure, niveau, auteur, m) {
            self.pertes.perdre(1);
        }
    }

    fn tenter(
        &mut self,
        cahier: Cahier,
        heure: Heure,
        niveau: Niveau,
        auteur: &'static str,
        message: &Nettoye,
    ) -> bool {
        let note = Note {
            heure,
            niveau,
            auteur,
            message,
        };
        match self.plume.ecrire(cahier, self.principal, &note) {
            Some(ligne) => {
                if cahier == Cahier::Ordinaire {
                    self.partage.retenir(ligne);
                }
                true
            }
            None => false,
        }
    }

    /// Dit combien de lignes sont perdues, s'il y en a ; refusé, ce sera pour plus tard.
    fn dire_les_pertes(&mut self) {
        self.pertes.perdre(self.partage.perdus());
        if let Some(dit) = self.pertes.a_dire() {
            let heure = self.partage.bord().heure();
            if self.tenter(Cahier::Ordinaire, heure, Niveau::Attention, AUTEUR, &dit) {
                self.pertes.dites();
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
            a_nous: self.a_nous,
            chemin: disque.chemin_du_journal(),
            presente: match &lu {
                Lu::Absent => Presente::Non,
                Lu::Texte(t) => Presente::Oui(t),
                Lu::Illisible => Presente::Illisible,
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
