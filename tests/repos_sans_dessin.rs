//! Au repos (rien d'ouvert), la fenêtre cachée du volet ne fait **aucune image complète**
//! (dessin egui, OpenGL, échange des tampons), même réveillée sans cesse : sous Windows, chaque
//! image d'une fenêtre cachée peut coûter de la mémoire au pilote OpenGL, qui ne la rend
//! jamais (une fuite sans fin au repos). Les réveils du logiciel (`Liens::redessiner`), de la
//! sonde et de l'apparence ne font que la logique de la fenêtre (C-125).
//!
//! L'essai vérifie aussi que la fenêtre se montre encore : le volet, le petit menu et les
//! Paramètres s'ouvrent, puis le repos revient sans image. Un dernier repos, plus long et
//! réveillé plus souvent, sert d'essai d'endurance. Le diagnostic par cause
//! (`volet::images_au_repos`) reste à zéro (les images des ouvertures et des fermetures n'en
//! sont pas), mais compte chaque vraie image au repos, provoquée à la fin en retirant la marque
//! de l'extérieur. La mémoire tenue par egui (`volet::memoire_egui`) est mesurée.
//!
//! Le critère est le nombre d'images. La mémoire privée du processus (`PrivateUsage`) au début
//! et à la fin de chaque repos est écrite dans la sortie de l'essai, sans seuil : elle dépend
//! du pilote OpenGL et de ce que font les autres fils.
//!
//! Rien n'est vu : la fenêtre principale est voilée (`volet::observer`) et les autres fenêtres
//! sont créées et dessinées mais jamais montrées (`autres_fenetres::garder_cachees`). Un seul
//! essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::expect_used, reason = "dans un essai, un échec doit arrêter l'essai")]
// Pourquoi c'est sûr : le seul appel à Windows de ce fichier (GetProcessMemoryInfo) reçoit une
// structure locale avec sa taille exacte et la poignée du processus courant.
#![allow(unsafe_code, reason = "la mémoire du processus se lit par Windows")]
#![allow(clippy::print_stdout, reason = "l'essai écrit ce qu'il mesure")]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Demande, Demandes, Liens, canal};
use interface_commune::parametres::CLE_FENETRE;
use interface_commune::systeme;
use interface_commune::theme::Surface;
use interface_commune::volet::{
    ImageVue, ImagesAuRepos, images_au_repos, images_dessinees, memoire_egui, observer, veiller,
};
use interface_commune::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, polices};

use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::Threading::GetCurrentProcess;

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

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
            titre: "Essai".into(),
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

/// La mémoire privée du processus (`PrivateUsage`), en octets ; 0 si Windows ne la donne pas.
fn memoire_privee() -> usize {
    let mut c = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    // SAFETY: `c` est local et sa taille exacte est passée ; la poignée est celle du processus
    // courant (une pseudo-poignée, jamais fermée). La structure étendue commence comme la
    // simple, que la signature demande.
    let lue = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&raw mut c).cast::<PROCESS_MEMORY_COUNTERS>(),
            c.cb,
        )
    };
    if lue.is_ok() { c.PrivateUsage } else { 0 }
}

/// Un repos : les images complètes faites pendant `duree`, la fenêtre réveillée tous les
/// `pas` comme par un logiciel qui redessine sans cesse, et la mémoire privée au début et à la
/// fin.
struct Repos {
    quand: &'static str,
    images: u64,
    memoire_debut: usize,
    memoire_fin: usize,
}

impl std::fmt::Display for Repos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kio = |o: usize| o / 1024;
        let ecart = self.memoire_fin as i64 - self.memoire_debut as i64;
        write!(
            f,
            "{} : {} image(s) complète(s) ; mémoire privée {} Kio au début, {} Kio à la fin ({:+} Kio)",
            self.quand,
            self.images,
            kio(self.memoire_debut),
            kio(self.memoire_fin),
            ecart / 1024
        )
    }
}

fn repos(liens: &Liens, quand: &'static str, duree: Duration, pas: Duration) -> Repos {
    // Le premier réveil après une fermeture peut encore être une image (la marque est posée
    // pendant celle-ci) : on laisse le repos s'installer.
    for _ in 0..4 {
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(150));
    }
    let memoire_debut = memoire_privee();
    let avant = images_dessinees();
    let debut = Instant::now();
    while debut.elapsed() < duree {
        liens.redessiner();
        std::thread::sleep(pas);
    }
    let images = images_dessinees() - avant;
    let memoire_fin = memoire_privee();
    let r = Repos {
        quand,
        images,
        memoire_debut,
        memoire_fin,
    };
    println!("{r}");
    r
}

/// 3 s de repos réveillé toutes les 50 ms (avant la correction : une vingtaine d'images).
fn repos_court(liens: &Liens, quand: &'static str) -> Repos {
    repos(liens, quand, Duration::from_secs(3), Duration::from_millis(50))
}

/// Les vraies images au repos sont toujours comptées, même nombreuses et rapprochées : dix
/// fois, toutes les 200 ms, la marque retirée de l'extérieur, le réveil suivant dessine la
/// fenêtre cachée (eframe décide avant `logic`) et le diagnostic la compte « marque perdue »
/// (le calme ne compte que depuis la dernière ouverture ou fermeture, pas depuis la dernière
/// image). Rend (images complètes, images comptées « marque perdue ») ; la marque est reposée
/// au réveil suivant.
fn vraies_images_au_repos(liens: &Liens) -> (u64, u64) {
    let fenetre = liens.surface_prete.load(Ordering::Acquire);
    let (images_avant, perdues_avant) = (images_dessinees(), images_au_repos().marque_perdue);
    for _ in 0..10 {
        systeme::demarquer_reduite(fenetre);
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(200));
    }
    std::thread::sleep(Duration::from_millis(400));
    let vraie = (
        images_dessinees() - images_avant,
        images_au_repos().marque_perdue - perdues_avant,
    );
    println!(
        "vraies images au repos : {} image(s), {} « marque perdue »",
        vraie.0, vraie.1
    );
    vraie
}

/// La fenêtre du volet, préparée sur son fil, et de quoi l'observer.
struct Banc {
    liens: Arc<Liens>,
    demandes: Demandes,
    journal: Arc<Mutex<Vec<String>>>,
    vues: Arc<Mutex<Vec<ImageVue>>>,
    fin: mpsc::Receiver<()>,
}

impl Banc {
    /// Prépare la fenêtre du volet, voilée, et attend qu'elle soit prête.
    fn preparer() -> Banc {
        let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
        let v2 = vues.clone();
        // Mode d'essai : rien n'est montré, le clavier reste où il est.
        observer(Some(Box::new(move |i| {
            if let Ok(mut v) = v2.lock() {
                v.push(i);
            }
        })));
        garder_cachees(true);
        let journal = Arc::new(Mutex::new(Vec::<String>::new()));
        let liens = Arc::new(Liens::default());
        let (demandes, fin) = lancer_le_volet(&liens, &journal);
        let debut = Instant::now();
        while liens.surface_prete.load(Ordering::Acquire) == 0 {
            assert!(
                debut.elapsed() < Duration::from_secs(10) && fin.try_recv().is_err(),
                "la fenêtre principale n'a pas été préparée : {:#?}",
                journal.lock().expect("journal")
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(300));
        Banc {
            liens,
            demandes,
            journal,
            vues,
            fin,
        }
    }

    /// Ouvre la surface `s` comme l'icône, puis la ferme ; rend vrai si elle s'est ouverte
    /// jusqu'au bout.
    fn ouvrir_puis_fermer(&self, s: Surface) -> bool {
        let e = systeme::ecran_autour(0, 0).expect("un écran").0;
        let icone_px = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
        let ancre = [e[2] - 68, e[3] - 28];
        if let Ok(mut v) = self.vues.lock() {
            v.clear();
        }
        let clic = Instant::now();
        let d = match s {
            Surface::Volet => Demande::Volet {
                icone: icone_px,
                clic,
            },
            Surface::Menu => Demande::Menu {
                icone: icone_px,
                ancre,
                clic,
            },
        };
        self.demandes.send(d).expect("demande envoyée");
        // Comme l'icône : la fenêtre prête est montrée tout de suite, encore invisible.
        systeme::reveiller(self.liens.surface_prete.load(Ordering::Acquire));
        std::thread::sleep(Duration::from_millis(900));
        let finie = self
            .vues
            .lock()
            .map(|v| v.iter().any(|i| i.surface == s && i.finie))
            .unwrap_or(false);
        self.liens.fermer.store(true, Ordering::Release);
        self.liens.redessiner();
        std::thread::sleep(Duration::from_millis(600));
        finie
    }

    /// Ouvre les Paramètres depuis le repos, puis les ferme ; rend vrai s'ils se sont ouverts.
    fn ouvrir_puis_fermer_les_parametres(&self) -> bool {
        self.demandes
            .send(Demande::Parametres(None))
            .expect("demande envoyée");
        std::thread::sleep(Duration::from_millis(1_800));
        let ouverts = self.liens.autres.ouverte(CLE_FENETRE);
        self.liens.autres.tout_fermer();
        std::thread::sleep(Duration::from_millis(600));
        ouverts
    }

    /// Ferme la boucle des fenêtres ; rend tout le journal, pris avant.
    fn finir(&self) -> Vec<String> {
        let lignes = self.journal.lock().expect("journal").clone();
        drop(self.demandes.send(Demande::Quitter));
        self.fin.recv_timeout(Duration::from_secs(5)).unwrap_or(());
        garder_cachees(false);
        observer(None);
        lignes
    }
}

/// Lance le fil des fenêtres : de quoi lui envoyer des demandes, et le signal de sa fin.
fn lancer_le_volet(liens: &Arc<Liens>, journal: &Arc<Mutex<Vec<String>>>) -> (Demandes, mpsc::Receiver<()>) {
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Repos sans dessin.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let liens = liens.clone();
    std::thread::spawn(move || {
        let r = veiller(logiciel, liens, polices, &reception, None);
        fini.send(()).unwrap_or(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    (demandes, fin)
}

#[test]
fn au_repos_la_fenetre_cachee_ne_dessine_rien() {
    let banc = Banc::preparer();
    let liens = &banc.liens;
    // 1. Au repos après la préparation.
    let mut bilan = vec![repos_court(liens, "repos après la préparation")];

    // 2. Le volet puis le petit menu s'ouvrent encore (la marque est retirée avant de montrer),
    //    puis le repos revient.
    let volet = banc.ouvrir_puis_fermer(Surface::Volet);
    bilan.push(repos_court(liens, "repos après le volet"));
    let menu = banc.ouvrir_puis_fermer(Surface::Menu);
    bilan.push(repos_court(liens, "repos après le petit menu"));

    // 3. Les Paramètres s'ouvrent depuis le repos, se ferment, puis le repos revient.
    let parametres = banc.ouvrir_puis_fermer_les_parametres();
    bilan.push(repos_court(liens, "repos après les Paramètres"));

    // 4. Endurance : 10 s de repos, réveillée toutes les 10 ms.
    bilan.push(repos(
        liens,
        "endurance (10 s, réveil toutes les 10 ms)",
        Duration::from_secs(10),
        Duration::from_millis(10),
    ));

    let au_repos = images_au_repos();
    println!("images au repos par cause : {au_repos:?}");
    let egui = memoire_egui();
    println!("mémoire tenue par egui : {egui:?}");

    // 5. Les vraies images au repos sont comptées, puis le repos revient.
    let vraie = vraies_images_au_repos(liens);
    bilan.push(repos_court(liens, "repos après les vraies images"));
    let lignes = banc.finir();

    for (s, finie) in [(Surface::Volet, volet), (Surface::Menu, menu)] {
        assert!(finie, "{s:?} ne s'est pas ouvert jusqu'au bout : {lignes:#?}");
    }
    assert!(parametres, "les Paramètres ne se sont pas ouverts : {lignes:#?}");
    // Le diagnostic : aucune image au repos, quelle qu'en soit la cause (l'image de chaque
    // fermeture, où la fenêtre est encore visible, n'est pas du repos et n'est pas comptée).
    assert_eq!(au_repos, ImagesAuRepos::default(), "{lignes:#?}");
    // La mémoire d'egui est mesurée (au moins l'atlas des polices).
    assert!(
        egui.image >= 1 && egui.textures >= 1 && egui.octets_textures > 0,
        "mémoire d'egui non mesurée : {egui:?}"
    );
    // Mais chaque vraie image au repos l'est, une par réveil sans marque.
    assert!(
        vraie.0 >= 8 && vraie.1 == vraie.0,
        "images au repos mal comptées : {} image(s), {} « marque perdue » : {lignes:#?}",
        vraie.0,
        vraie.1
    );
    aucune_image(&bilan);
}

/// Aucun des repos n'a fait d'image complète.
fn aucune_image(bilan: &[Repos]) {
    let fautes: Vec<String> = bilan
        .iter()
        .filter(|r| r.images > 0)
        .map(ToString::to_string)
        .collect();
    assert!(
        fautes.is_empty(),
        "des images complètes au repos (attendu : aucune) : {fautes:#?}"
    );
}
