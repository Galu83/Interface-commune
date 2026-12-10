//! Le fil « journal » : il prend les messages un par un, les nettoie et les écrit ; il tient les
//! fichiers et la déclaration comme `tenue` le décide.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use journal_commun_coeur::forme::{Heure, Niveau};
use journal_commun_coeur::nettoyage::{Nettoye, Sel, nettoyer};
use journal_commun_coeur::repetitions::{Bilan, Repetitions};
use journal_commun_coeur::tenue::declaration::{Decision, Presente, Situation, decider};
use journal_commun_coeur::tenue::{self, Contenu, Ouverture, Pertes};

use crate::disque::Lu;
use crate::partage::{Depot, MINUTE, Message, Ordre, Partage, Savoir, Tour};
use crate::plume::{Cahier, Note, Plume};
use crate::{fil, noms, plantage, sel};

/// L'auteur des lignes que le journal note lui-même.
pub(crate) const AUTEUR: &str = "journal";
/// Le fil tourne, et peut être relancé une fois.
const VIES: u32 = 2;
/// Le temps entre deux regards, pendant qu'on attend les noms à cacher.
const ENTRE_DEUX: Duration = Duration::from_millis(5);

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
    /// Les copies d'avant l'adoption n'ont pas encore été effacées.
    premiere: bool,
    principal: bool,
    /// Le journal n'a pas pu être lu : à rouvrir.
    ouverture_reste: bool,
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
            ouverture_reste: false,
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
            if !self.preparer() {
                // Rien ne s'écrira, sinon combien de lignes sont perdues.
                self.partage.tout_perdre();
                return self.dire_les_pertes();
            }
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

    /// Apprend ce qu'il faut cacher, puis ouvre le journal ; `false` : on ne le sait pas.
    fn preparer(&mut self) -> bool {
        let sel = self.sel();
        self.premiere = !self.partage.disque.adopte();
        noms::demander(&self.partage);
        let Some(tous) = self.attendre_les_noms() else {
            return false;
        };
        self.partage.connaitre(sel);
        self.ouvrir();
        if !tous {
            self.avertir("un nom à cacher se fait attendre : il n'est pas encore caché");
        }
        true
    }

    /// Attend que les noms à cacher soient connus : tous, ou tous sauf les plus lents ; `None` :
    /// ils ne le seront pas.
    fn attendre_les_noms(&self) -> Option<bool> {
        let bord = self.partage.bord();
        let depart = bord.ecoule();
        let mut arret = None;
        loop {
            match self.partage.savoir() {
                Savoir::Tout => return Some(true),
                Savoir::Jamais => return None,
                Savoir::Rapides if bord.ecoule().saturating_sub(depart) >= noms::LENTS => return Some(false),
                Savoir::Rapides | Savoir::Rien => {}
            }
            if self.partage.arret_demande() && arret.get_or_insert_with(Instant::now).elapsed() >= noms::GRACE
            {
                return None;
            }
            sleep(ENTRE_DEUX);
        }
    }

    /// Le sel gardé, ou un neuf s'il n'y en a pas, ou s'il est abîmé.
    fn sel(&self) -> Sel {
        let lu = self.partage.disque.lire_sel();
        let tenu = matches!(lu, Lu::Illisible);
        let garde = match lu {
            Lu::Texte(t) => sel::lire(&t),
            Lu::Absent | Lu::Etranger | Lu::Illisible => None,
        };
        Sel::new(garde.unwrap_or_else(|| {
            let neuf = sel::neuf(self.partage.bord());
            if !tenu {
                let fait = self.partage.disque.garder_sel(&sel::ecrire(neuf));
                // Refusé, il ne servira qu'à ce lancement.
                fait.unwrap_or_default();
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
            Lu::Etranger => Contenu::Inconnu,
            Lu::Illisible => Contenu::Illisible,
            Lu::Texte(t) => tenue::reconnaitre(&t, self.partage.reglages.logiciel),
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
        self.ouverture_reste = self.principal && journal == Contenu::Illisible;
        self.a_nous = match journal {
            Contenu::Rien | Contenu::ANous => true,
            Contenu::Inconnu => self.principal && fait,
            Contenu::Illisible => false,
        };
        self.detaille_reste = self.principal && !fait && !self.detaille_allume();
        if self.premiere && self.principal && fait && !self.ouverture_reste {
            // Refusé, le prochain lancement effacera encore les copies : rien d'avant ne reste.
            self.premiere = self.partage.disque.adopter().is_err();
        }
        self.declarer();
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
        let fait = self.plume.appliquer(tenue::effacer(&self.partage.noms));
        self.a_nous |= fait;
        self.ouverture_reste &= !fait;
        if !fait {
            self.avertir("tout n'a pas pu être effacé");
        }
        self.declarer();
    }

    /// Note une attention du journal lui-même.
    fn avertir(&mut self, dit: &str) {
        if let Some((caches, sel)) = self.partage.secrets() {
            let heure = self.partage.bord().heure();
            let dit = nettoyer(dit, &caches, &sel);
            self.ecrire(Cahier::Ordinaire, heure, Niveau::Attention, AUTEUR, &dit);
        }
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
        if self.ouverture_reste {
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
            self.ecrire(Cahier::Ordinaire, heure, Niveau::Erreur, AUTEUR, &dit);
        }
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
        // Pas lu, le journal n'est peut-être pas à nous : on ne le tourne pas.
        let peut_tourner = self.principal && !self.ouverture_reste;
        self.plume.ecrire(cahier, peut_tourner, &note)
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
