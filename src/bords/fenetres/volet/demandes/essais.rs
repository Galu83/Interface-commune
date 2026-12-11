//! Les essais des demandes reçues par la fenêtre du volet, sans aucune fenêtre : un [`Volet`]
//! sans fenêtre Windows (`hwnd` absent), un contexte egui seul.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;

use super::super::{Etape, Montrer, Sortie, Veilleur};
use super::Volet;
use crate::alerte;
use crate::apparence::Apparence;
use crate::fenetres::{Garde, Liens, Reception, canal};
use crate::theme::{ChoixWindows, Surface};
use crate::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur};

/// Un logiciel inventé, qui garde son journal.
struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, _: &str, _: Valeur) {}
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Exemple".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, ligne: String) {
        if let Ok(mut j) = self.journal.lock() {
            j.push(ligne);
        }
    }
}

/// La fenêtre du volet à cette étape, sans fenêtre Windows.
fn volet(reception: &Reception, etape: Etape) -> (Volet<'_>, Arc<Mutex<Vec<String>>>) {
    let journal = Arc::new(Mutex::new(Vec::new()));
    let logiciel = Arc::new(Essai {
        identite: Identite {
            nom: "Exemple".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Essai.".into(),
            icone: |t, _| vec![255; (t * t * 4) as usize],
            logo: None,
        },
        journal: journal.clone(),
    });
    let volet = Volet {
        logiciel,
        liens: Arc::new(Liens::default()),
        demandes: reception,
        apparence: Apparence::de(ChoixWindows::default(), Some(false)),
        hwnd: None,
        transparente: false,
        voilee: None,
        etape,
        tailles: [egui::vec2(100.0, 100.0); 2],
        borne: None,
        effets: false,
        a_eu_le_focus: false,
        focus_redemande: false,
        sortie_voulue: None,
        fin_voulue: false,
        sortie: Rc::new(RefCell::new(Sortie::default())),
        creee_a: Instant::now(),
        premiere: None,
        vue: 0,
        veilleur: Veilleur::new(|| {}),
        marquee_au_reveil: None,
        activite_a: Instant::now(),
    };
    (volet, journal)
}

fn demandee(surface: Surface) -> Montrer {
    let maintenant = Instant::now();
    Montrer {
        surface,
        icone: [10, 10, 42, 42],
        ancre: [26, 26],
        clic: maintenant,
        recue: maintenant,
    }
}

fn montree(surface: Surface) -> Etape {
    let maintenant = Instant::now();
    Etape::Montree {
        m: demandee(surface),
        debut: maintenant,
        anime: Duration::ZERO,
        derniere: maintenant,
        presentee: true,
        finie: true,
        replacer: false,
        garde: Garde::default(),
    }
}

/// C-123 : l'alerte voulue par le logiciel se montre dès que le volet l'est, encore en mise en
/// place compris ; elle attend quand rien n'est montré, et ne va jamais dans le petit menu.
#[test]
fn l_alerte_voulue_se_montre_dans_le_volet_seul() {
    let (_demandes, reception) = canal();
    let (mut v, _) = volet(&reception, Etape::Cachee);
    v.liens.poser_alerte(Some("bureau".into()));
    let ctx = egui::Context::default();
    for etape in [Etape::Preparation(0), Etape::Cachee, montree(Surface::Menu)] {
        v.etape = etape;
        v.montrer_l_alerte_voulue(&ctx);
        assert!(alerte::montree(&ctx).is_none());
    }
    let mise_en_place = Etape::MiseEnPlace {
        m: demandee(Surface::Volet),
        images: 1,
    };
    for etape in [mise_en_place, montree(Surface::Volet)] {
        v.etape = etape;
        v.liens.poser_alerte(Some("bureau".into()));
        v.montrer_l_alerte_voulue(&ctx);
        assert_eq!(alerte::montree(&ctx).map(|m| m.cle).as_deref(), Some("bureau"));
        assert_eq!(v.liens.prendre_alerte(), None, "prise par le volet");
        alerte::retirer(&ctx);
    }
}

/// C-122, C-123 : le volet qui se cache retire son alerte : rien n'a été confirmé, et il rouvre
/// sur ses briques.
#[test]
fn le_volet_cache_retire_son_alerte() {
    let (_demandes, reception) = canal();
    let (mut v, _) = volet(&reception, montree(Surface::Volet));
    let ctx = egui::Context::default();
    alerte::montrer(&ctx, "bureau");
    assert!(alerte::montree(&ctx).is_some());
    v.cacher_tout_de_suite(&ctx);
    assert!(matches!(v.etape, Etape::Cachee));
    assert!(alerte::montree(&ctx).is_none(), "l'alerte survit au volet caché");
}
