//! Les essais des demandes reçues par la fenêtre du volet, sans aucune fenêtre : un [`Volet`]
//! sans fenêtre Windows (`hwnd` absent), un contexte egui seul.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use eframe::egui::accesskit::{Action, ActionRequest, NodeId, TreeId};

use super::super::{Etape, Montrer, ParSurface, Sortie, Veilleur};
use super::Volet;
use crate::alerte;
use crate::apparence::Apparence;
use crate::bords::verrou::verrou;
use crate::briques::Brique;
use crate::fenetres::{
    Aiguillage, Demande, GARDE_MAX, Garde, Liens, Ouvert, Reception, canal, envoyer_le_clic, ouvrir_le_volet,
};
use crate::theme::{ChoixWindows, Surface};
use crate::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur};

/// Un logiciel inventé, un interrupteur dans son volet ; il garde son journal, et y note ce qu'on
/// lui change.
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
    fn changer(&self, cle: &str, _: Valeur) {
        self.noter(format!("changé : {cle}"));
    }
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
    fn briques(&self) -> Vec<Brique> {
        vec![Brique::Interrupteur {
            cle: "reglage".into(),
            glyphe: None,
            texte: "Un réglage".into(),
            actif: false,
        }]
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
        tailles: ParSurface {
            volet: egui::vec2(100.0, 100.0),
            menu: egui::vec2(100.0, 100.0),
        },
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
        pas_lues_notees: false,
        mise_en_place_debloquee: false,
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

/// Les lignes du journal, la ligne `attendue` arrivée (le journal s'écrit sur un autre fil). La
/// borne ne compte qu'en cas d'échec : l'essai attend la ligne, pas une durée.
fn journal_avec(journal: &Mutex<Vec<String>>, attendue: &str) -> Vec<String> {
    let debut = Instant::now();
    loop {
        let lignes = verrou(journal).clone();
        if lignes.iter().any(|l| l.contains(attendue)) {
            return lignes;
        }
        assert!(
            debut.elapsed() < Duration::from_secs(30),
            "pas de ligne « {attendue} » : {lignes:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn clic(surface: Surface) -> Demande {
    let clic = Instant::now();
    let icone = [10, 10, 42, 42];
    match surface {
        Surface::Volet => Demande::Volet { icone, clic },
        Surface::Menu => Demande::Menu {
            icone,
            ancre: [26, 26],
            clic,
        },
    }
}

/// C-130 : une demande pour la surface encore en mise en place la relance : une image est
/// demandée, et le journal le dit. Dite montrée mais cachée ou réduite pour Windows, elle est rouverte.
#[test]
fn une_demande_pour_la_surface_deja_montree_n_est_plus_ignoree() {
    let (_demandes, reception) = canal();
    let mise_en_place = Etape::MiseEnPlace {
        m: demandee(Surface::Menu),
        images: 3,
    };
    let (mut v, journal) = volet(&reception, mise_en_place);
    let ctx = egui::Context::default();
    let images = Arc::new(AtomicU32::new(0));
    let i = images.clone();
    ctx.set_request_repaint_callback(move |_| {
        i.fetch_add(1, Ordering::AcqRel);
    });
    v.recevoir(&ctx, clic(Surface::Menu));
    assert!(matches!(v.etape, Etape::MiseEnPlace { images: 3, .. }));
    assert!(images.load(Ordering::Acquire) > 0, "aucune image demandée");
    journal_avec(&journal, "le petit menu est encore en mise en place");

    v.etape = montree(Surface::Volet);
    v.recevoir(&ctx, clic(Surface::Volet));
    assert!(
        matches!(v.etape, Etape::MiseEnPlace { images: 0, .. }),
        "pas rouvert"
    );
    assert_eq!(v.liens.ouvert(), Ouvert::Surface(Surface::Volet));
    journal_avec(&journal, "cachée ou réduite pour Windows : rouvert");
}

/// C-146, C-123 : le logiciel veut une alerte alors que le volet, dit montré, est caché pour Windows :
/// il est rouvert, et l'alerte s'y montre. Le cacher pour le rouvrir ne la perd pas.
#[test]
fn l_alerte_voulue_se_montre_dans_le_volet_rouvert() {
    let (_demandes, reception) = canal();
    let (mut v, journal) = volet(&reception, montree(Surface::Volet));
    let ctx = egui::Context::default();
    v.liens.poser_alerte(Some("bureau".into()));
    v.recevoir(&ctx, clic(Surface::Volet));
    journal_avec(&journal, "cachée ou réduite pour Windows : rouvert");
    assert!(alerte::montree(&ctx).is_none(), "pas encore dessinée");
    v.montrer_l_alerte_voulue(&ctx);
    assert_eq!(alerte::montree(&ctx).map(|m| m.cle).as_deref(), Some("bureau"));
}

/// C-123 (A16-5) : le logiciel redemande le volet pendant son fondu de fermeture : la demande part,
/// et le volet se rouvre sur l'alerte.
#[test]
fn le_volet_redemande_pendant_sa_fermeture_se_rouvre() {
    let (demandes, reception) = canal();
    let (mut v, _) = volet(&reception, montree(Surface::Volet));
    let ctx = egui::Context::default();
    let icone = [10, 10, 42, 42];
    v.effets = true;
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    v.commencer_fermeture(&ctx, None);
    assert!(matches!(v.etape, Etape::Fermeture { .. }), "pas de fondu");
    let a = ouvrir_le_volet(&v.liens, &demandes, icone, Some("bureau".into()), Instant::now());
    assert_eq!(a, Aiguillage::Envoye);
    v.lire(&ctx);
    assert!(matches!(v.etape, Etape::MiseEnPlace { images: 0, .. }));
    assert_eq!(v.liens.ouvert(), Ouvert::Surface(Surface::Volet));
    assert!(!v.liens.fermer.load(Ordering::Acquire), "il se refermerait");
    v.montrer_l_alerte_voulue(&ctx);
    assert_eq!(alerte::montree(&ctx).map(|m| m.cle).as_deref(), Some("bureau"));
    // Rouvert, il n'est plus en train de se fermer : rien de plus n'est demandé.
    let a = ouvrir_le_volet(&v.liens, &demandes, icone, None, Instant::now());
    assert_eq!(a, Aiguillage::Rien);
}

/// C-123 (A16-5) : pendant le fondu de fermeture, un clic sur l'icône ne demande toujours rien : il
/// a fermé le volet, il ne le rouvre pas.
#[test]
fn un_clic_pendant_la_fermeture_ne_rouvre_pas() {
    let (demandes, reception) = canal();
    let (mut v, _) = volet(&reception, montree(Surface::Volet));
    let ctx = egui::Context::default();
    v.effets = true;
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    v.commencer_fermeture(&ctx, None);
    assert!(matches!(v.etape, Etape::Fermeture { .. }), "pas de fondu");
    let icone = [10, 10, 42, 42];
    let a = envoyer_le_clic(&v.liens, &demandes, Surface::Volet, icone, None, Instant::now());
    assert_eq!(a, Aiguillage::Rien);
    assert!(matches!(reception.prendre(), Ok(None)), "le clic rouvre");
}

/// C-123 (A16-5) : le logiciel demande le volet juste après le clic qui le ferme, avant l'image qui
/// lirait ce clic : la dernière demande gagne, il reste ouvert.
#[test]
fn le_volet_redemande_avant_sa_fermeture_reste() {
    let (demandes, reception) = canal();
    let mise_en_place = Etape::MiseEnPlace {
        m: demandee(Surface::Volet),
        images: 1,
    };
    let (mut v, _) = volet(&reception, mise_en_place);
    let ctx = egui::Context::default();
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    v.liens.fermer_la_fenetre();
    let icone = [10, 10, 42, 42];
    let a = ouvrir_le_volet(&v.liens, &demandes, icone, Some("bureau".into()), Instant::now());
    assert_eq!(a, Aiguillage::Envoye);
    v.lire(&ctx);
    assert!(matches!(v.etape, Etape::MiseEnPlace { images: 1, .. }));
    assert!(!v.liens.fermer.load(Ordering::Acquire), "il se fermerait");
}

/// C-123 (A16-5) : le logiciel demande le volet, puis un clic sur l'icône le ferme avant que la
/// demande soit lue : la dernière volonté gagne, il ne se rouvre pas et ne reste pas.
#[test]
fn un_clic_venu_apres_la_demande_du_logiciel_ferme() {
    let icone = [10, 10, 42, 42];
    let ctx = egui::Context::default();
    let demande_puis_clic = |v: &Volet, demandes: &crate::fenetres::Demandes| {
        let demande = Instant::now();
        let a = ouvrir_le_volet(&v.liens, demandes, icone, None, demande);
        assert_eq!(a, Aiguillage::Envoye);
        let clic = demande + Duration::from_millis(5);
        let a = envoyer_le_clic(&v.liens, demandes, Surface::Volet, icone, None, clic);
        assert_eq!(a, Aiguillage::Rien);
        clic
    };

    // Montré ; un premier clic le ferme, le logiciel le redemande, un second clic le ferme.
    let (demandes, reception) = canal();
    let (mut v, _) = volet(&reception, montree(Surface::Volet));
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    v.liens.fermer_la_fenetre();
    demande_puis_clic(&v, &demandes);
    // La lecture, sans la suite (la fenêtre de l'essai n'existe pas pour Windows).
    v.lire(&ctx);
    assert!(v.liens.fermer.load(Ordering::Acquire), "le second clic est perdu");

    // Pendant le fondu : l'ouverture demandée est annulée par le clic.
    let (demandes, reception) = canal();
    let (mut v, _) = volet(&reception, montree(Surface::Volet));
    v.effets = true;
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    v.commencer_fermeture(&ctx, None);
    assert!(matches!(v.etape, Etape::Fermeture { .. }), "pas de fondu");
    let clic = demande_puis_clic(&v, &demandes);
    v.lire(&ctx);
    assert!(
        v.liens.fermer.load(Ordering::Acquire),
        "le clic du fondu est perdu"
    );

    // Une demande faite après ce clic le rouvre ; l'autre surface aussi, quel que soit l'ordre.
    v.liens
        .lire_l_ouverture(Surface::Volet, clic + Duration::from_millis(5));
    assert!(!v.liens.fermer.load(Ordering::Acquire), "un vieux clic ferme");
    v.liens.lire_l_ouverture(Surface::Volet, clic);
    assert!(
        !v.liens.fermer.load(Ordering::Acquire),
        "le clic même qui ouvre ferme"
    );
    v.liens
        .lire_l_ouverture(Surface::Menu, clic - Duration::from_millis(5));
    assert!(
        !v.liens.fermer.load(Ordering::Acquire),
        "le clic du volet ferme le menu"
    );
}

/// Le clic qui ferme et la lecture d'une demande plus ancienne, au même moment sur deux fils : quel
/// que soit l'ordre, le clic ferme. Les deux fils se guettent presque sans dormir, avec un décalage
/// qui change à chaque tour : sans le verrou tenu, de 7 à 331 clics se perdaient (trois passages).
/// Celui qui attend cède sa place de temps en temps (un seul processeur suffit), et s'arrête si
/// l'autre est tombé.
#[test]
fn un_clic_pendant_la_lecture_de_la_demande_ferme() {
    const TOURS: u32 = 200_000;
    const PATIENCE: Duration = Duration::from_secs(120);
    let demande = Instant::now();
    let clic = demande + Duration::from_millis(5);
    let liens = Liens::default();
    let (parti, fini) = (AtomicU32::new(0), AtomicU32::new(0));
    let guetter = |compteur: &AtomicU32, tour: u32| {
        let depart = Instant::now();
        let mut lectures = 0_u32;
        while compteur.load(Ordering::Acquire) != tour {
            lectures = lectures.wrapping_add(1);
            if lectures.is_multiple_of(1000) {
                assert!(depart.elapsed() < PATIENCE, "l'autre fil ne répond plus");
                std::thread::yield_now();
            }
            std::hint::spin_loop();
        }
    };
    let decaler = |combien: u32| (0..combien).for_each(|_| std::hint::spin_loop());
    let mut perdus = 0;
    std::thread::scope(|s| {
        s.spawn(|| {
            for tour in 1..=TOURS {
                guetter(&parti, tour);
                decaler(tour % 13);
                liens.fermer_au_clic(Surface::Volet, clic);
                fini.store(tour, Ordering::Release);
            }
        });
        for tour in 1..=TOURS {
            // Le clic du tour d'avant est oublié.
            *verrou(&liens.clic_qui_ferme) = None;
            liens.fermer.store(false, Ordering::Release);
            parti.store(tour, Ordering::Release);
            decaler(tour % 7);
            liens.lire_l_ouverture(Surface::Volet, demande);
            guetter(&fini, tour);
            perdus += u32::from(!liens.fermer.load(Ordering::Acquire));
        }
    });
    assert_eq!(perdus, 0, "clics perdus");
}

/// Une image entière de la fenêtre (`eframe::App::ui`), sans fenêtre Windows, avec un clic demandé
/// sur l'interrupteur du volet ; à la première image, il n'existe pas encore.
fn image_avec_clic(v: &mut Volet, ctx: &egui::Context, interrupteur: Option<NodeId>) -> Option<NodeId> {
    let clic = |target_node| {
        egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })
    };
    let entree = egui::RawInput {
        events: interrupteur.map(clic).into_iter().collect(),
        ..Default::default()
    };
    let mut cadre = eframe::Frame::_new_kittest();
    let mut sortie = ctx.run_ui(entree, |ui| eframe::App::ui(v, ui, &mut cadre));
    sortie.textures_delta.clear();
    let arbre = sortie.platform_output.accesskit_update?;
    let trouve = arbre.nodes.iter().find(|(_, n)| n.label() == Some("Un réglage"));
    trouve.map(|(id, _)| *id)
}

/// La fenêtre dit bien au dessin si les gestes comptent : un réglage ne change pas tant que la
/// garde n'est pas levée, et change ensuite.
#[test]
fn la_fenetre_ne_laisse_changer_un_reglage_que_la_garde_levee() {
    let (_demandes, reception) = canal();
    let (mut v, journal) = volet(&reception, montree(Surface::Volet));
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let interrupteur = image_avec_clic(&mut v, &ctx, None);
    assert!(interrupteur.is_some(), "l'interrupteur est dans le volet");
    image_avec_clic(&mut v, &ctx, interrupteur);
    assert_eq!(*verrou(&journal), [""; 0], "pendant la garde");

    let mut levee = Garde::default();
    assert_eq!(levee.filtrer(None::<()>, GARDE_MAX, false), None);
    if let Etape::Montree { garde, .. } = &mut v.etape {
        *garde = levee;
    }
    image_avec_clic(&mut v, &ctx, interrupteur);
    assert_eq!(*verrou(&journal), ["changé : reglage"], "la garde levée");
}

/// C-130 : une ouverture refermée par un clic avant d'apparaître est notée.
#[test]
fn une_ouverture_annulee_est_notee() {
    let (_demandes, reception) = canal();
    let (mut v, journal) = volet(&reception, Etape::Cachee);
    let ctx = egui::Context::default();
    v.liens.fermer.store(true, Ordering::Release);
    v.mettre_en_place(&ctx, demandee(Surface::Volet), 1);
    assert!(matches!(v.etape, Etape::Cachee));
    journal_avec(&journal, "annulée avant d'apparaître (le volet, après 1 image(s)");
}

/// C-130 : les demandes laissées sans être lues, la fenêtre se fermant, sont notées une seule
/// fois.
#[test]
fn les_demandes_pas_lues_a_la_sortie_sont_notees_une_fois() {
    let (demandes, reception) = canal();
    let (mut v, journal) = volet(&reception, Etape::Cachee);
    let ctx = egui::Context::default();
    demandes.send(clic(Surface::Volet)).unwrap();
    v.sortie_voulue = Some(Demande::Quitter);
    v.lire(&ctx);
    v.lire(&ctx);
    journal_avec(&journal, "la fenêtre du volet se ferme");
    std::thread::sleep(Duration::from_millis(50));
    let lignes = journal_avec(&journal, "la fenêtre du volet se ferme");
    assert_eq!(lignes.len(), 1, "{lignes:?}");
}

/// Régression (le volet ne s'ouvrait plus) : une mise en place restée en route n'attend plus
/// pour toujours. La logique, appelée même sans image, la surveille : encore récente, elle
/// continue et un réveil est demandé ; au-delà de 2 s, elle est abandonnée, la fenêtre cachée,
/// plus rien n'est noté ouvert (le clic suivant ouvre), et le journal le dit.
#[test]
fn une_mise_en_place_restee_en_route_est_abandonnee() {
    let (_demandes, reception) = canal();
    let recente = Etape::MiseEnPlace {
        m: demandee(Surface::Volet),
        images: 1,
    };
    let (mut v, journal) = volet(&reception, recente);
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    let ctx = egui::Context::default();
    let reveils = Arc::new(AtomicU32::new(0));
    let r = reveils.clone();
    ctx.set_request_repaint_callback(move |_| {
        r.fetch_add(1, Ordering::AcqRel);
    });
    v.surveiller_la_mise_en_place(&ctx);
    assert!(matches!(v.etape, Etape::MiseEnPlace { images: 1, .. }));
    assert_eq!(v.liens.ouvert(), Ouvert::Surface(Surface::Volet));
    // Sans ce réveil, rien ne la surveillerait plus : aucune image ne vient.
    assert_eq!(reveils.load(Ordering::Acquire), 1, "aucun réveil demandé");

    let mut ancienne = demandee(Surface::Volet);
    ancienne.recue = Instant::now()
        .checked_sub(Duration::from_secs(3))
        .expect("horloge trop jeune");
    v.etape = Etape::MiseEnPlace {
        m: ancienne,
        images: 2,
    };
    v.surveiller_la_mise_en_place(&ctx);
    assert!(matches!(v.etape, Etape::Cachee), "pas abandonnée");
    assert_eq!(v.liens.ouvert(), Ouvert::Rien, "toujours notée ouverte");
    let lignes = journal_avec(&journal, "ouverture abandonnée");
    assert!(
        lignes.iter().any(|l| l.contains("le volet, 2 image(s)")),
        "{lignes:?}"
    );

    // Hors mise en place, rien.
    v.etape = montree(Surface::Volet);
    v.surveiller_la_mise_en_place(&ctx);
    assert!(matches!(v.etape, Etape::Montree { .. }));
}

/// A14-1 : Windows refuse l'opacité à la fenêtre du volet. Elle n'est jamais « prête » (ni fondu,
/// ni réveil immédiat), mais le clic sait quand même si elle est montrée : un volet noté ouvert
/// que Windows ne montre pas se rouvre. La fermeture oublie la fenêtre.
#[test]
fn sans_opacite_le_clic_regarde_quand_meme_la_fenetre() {
    // La fenêtre de personne : Windows y refuse tout, l'opacité aussi.
    let refusee: isize = 0x0BAD_F00C;
    assert!(
        !crate::systeme::fenetre_existe(refusee),
        "la poignée d'essai existe"
    );
    let (demandes, reception) = canal();
    let (mut v, _) = volet(&reception, Etape::Preparation(0));
    v.hwnd = Some(refusee);
    let ctx = egui::Context::default();
    for n in 0..=ic_coeur::gestes::ouverture::IMAGES_DE_PREPARATION {
        v.preparer(&ctx, n);
    }
    assert!(matches!(v.etape, Etape::Cachee), "pas préparée");
    assert!(!v.transparente, "opacité acceptée");
    assert_eq!(v.liens.surface_prete.load(Ordering::Acquire), 0);

    let cliquer = |v: &Volet<'_>| {
        crate::fenetres::envoyer_le_clic(
            &v.liens,
            &demandes,
            Surface::Volet,
            [10, 10, 42, 42],
            None,
            Instant::now(),
        )
    };
    v.liens.mettre(Ouvert::Surface(Surface::Volet));
    assert_eq!(cliquer(&v), crate::fenetres::Aiguillage::Envoye);
    assert!(
        !v.liens.fermer.load(Ordering::Acquire),
        "fermeture demandée à l'aveugle"
    );
    assert!(matches!(reception.prendre(), Ok(Some(Demande::Volet { .. }))));

    v.sortir(&ctx);
    assert_eq!(
        cliquer(&v),
        crate::fenetres::Aiguillage::Rien,
        "fenêtre pas oubliée"
    );
}
