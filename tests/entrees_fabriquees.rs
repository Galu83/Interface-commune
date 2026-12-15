//! Le volet, le petit menu et les Paramètres, pilotés avec de **vraies entrées fabriquées par
//! SendInput** (clics, Tab, flèches, Entrée, Espace, Échap, Alt+F4) : chaque fenêtre doit
//! réagir. Règles : `interface-windows11.md`, point 11 (« pilotable par tous les outils qui
//! envoient des clics et des touches ») ; `securite.md`, points 11 et 18.
//!
//! **Ce test ouvre de vraies fenêtres et prend le clavier et la souris** : il ne tourne
//! jamais sur le PC du propriétaire. Sans la variable d'environnement `ESSAI_SENDINPUT=oui`
//! (posée seulement par le workflow GitHub, sous Windows), il ne fait rien. Il ne se lance
//! pas à la main.
//!
//! Un seul essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.
//! Les étapes se suivent dans la même boucle :
//!
//! 1. petit menu : Échap le ferme ;
//! 2. petit menu : flèche bas, Entrée → l'action du logiciel part, le menu se ferme ;
//! 3. volet : Échap le ferme ;
//! 4. volet : Tab, Tab, Entrée → le réglage rapide part, le volet se ferme ;
//! 5. volet : clic sur la roue dentée → les Paramètres s'ouvrent ;
//! 6. Paramètres : Tab, Tab, Tab, Entrée change de page (recherche, puis navigation), puis Tab
//!    jusqu'à l'interrupteur « Démarrer avec Windows » et Espace → le réglage change ;
//! 7. Paramètres : Alt+F4 les ferme ;
//! 8. petit menu : clic sur « Paramètres » → ils se rouvrent ;
//! 9. Paramètres, sur GitHub seulement (l'essai se sert du presse-papiers de Windows) : dans un
//!    champ, Ctrl+V, Maj+Inser, Ctrl+C et Maj+Suppr échangent avec les autres logiciels (C-142).

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "tout échec doit arrêter l'essai, aussi hors du `#[test]`"
)]
#![allow(
    clippy::let_underscore_must_use,
    reason = "un appel de Windows qui échoue se voit à ce que l'essai vérifie ensuite"
)]
#![allow(clippy::print_stderr, reason = "l'essai dit ce qu'il fait")]
// Pourquoi c'est sûr : les appels Windows de ce fichier ne reçoivent que des structures
// locales bien remplies (SendInput, GetWindowRect…) et des poignées lues juste avant.
#![allow(
    unsafe_code,
    reason = "les entrées fabriquées et les fenêtres passent par Windows"
)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::briques::Brique;
use interface_commune::fenetres::{Demande, Liens, Ouvert, canal};
use interface_commune::menu::Action;
use interface_commune::parametres::{CLE_FENETRE, Contexte};
use interface_commune::theme::Surface;
use interface_commune::volet::veiller;
use interface_commune::{
    Communs, Etat, EtatMiseAJour, GenreEtat, Identite, Logiciel, Page, Reglages, Valeur, cles, polices,
};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_A, VK_C, VK_CONTROL, VK_DELETE, VK_DOWN, VK_ESCAPE, VK_F4, VK_INSERT, VK_MENU, VK_RETURN, VK_SHIFT,
    VK_SPACE, VK_TAB, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN, SetForegroundWindow,
};

#[path = "entrees_fabriquees/gestes.rs"]
mod gestes;
use gestes::*;

/// Le titre de la fenêtre des Paramètres du logiciel inventé.
const TITRE: &str = "Paramètres de Essai";

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

/// Un logiciel inventé qui note tout ce que les fenêtres lui demandent.
struct Essai {
    identite: Identite,
    /// Les actions reçues (réglage rapide du volet, ligne du petit menu), dans l'ordre.
    actions: Mutex<Vec<String>>,
    /// Les réglages changés par les Paramètres.
    changements: Mutex<Vec<String>>,
    demarrage: AtomicBool,
    /// La dernière image de la page « Exemple » des Paramètres (pour savoir si on l'a quittée).
    vue_exemple: Mutex<Option<Instant>>,
    /// L'étape 9 : la page « Exemple » montre un champ, qui a le clavier.
    champ_montre: AtomicBool,
    champ: Mutex<String>,
}

impl Essai {
    fn new() -> Essai {
        Essai {
            identite: Identite {
                nom: "Essai".into(),
                version: "0.0.0".into(),
                licence: "MIT".into(),
                description: "Entrées fabriquées.".into(),
                icone,
                logo: None,
            },
            actions: Mutex::default(),
            changements: Mutex::default(),
            demarrage: AtomicBool::new(false),
            vue_exemple: Mutex::default(),
            champ_montre: AtomicBool::new(false),
            champ: Mutex::default(),
        }
    }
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
    fn briques(&self) -> Vec<Brique> {
        vec![Brique::Interrupteur {
            cle: "essai".into(),
            glyphe: Some('\u{E7F4}'),
            texte: "Mode essai".into(),
            actif: false,
        }]
    }
    fn actions_menu(&self) -> Vec<Action> {
        vec![Action::new("bonjour", '\u{E8BD}', "Dire bonjour")]
    }
    fn quitter(&self) {}
    fn noter(&self, _ligne: String) {}
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, cle: &str) {
        self.actions.lock().unwrap().push(cle.to_string());
    }
    fn rechercher_mise_a_jour(&self) {}
    fn pages(&self) -> Vec<Page> {
        vec![Page::new("exemple", "Exemple", '\u{E8BD}')]
    }
    fn dessiner_page(&self, _cle: &str, ui: &mut egui::Ui, _page: &mut Contexte) {
        *self.vue_exemple.lock().unwrap() = Some(Instant::now());
        ui.label("Une page propre.");
        if self.champ_montre.load(Ordering::Relaxed) {
            // Rendu à egui hors du verrou.
            let mut texte = self.champ.lock().unwrap().clone();
            ui.text_edit_singleline(&mut texte).request_focus();
            *self.champ.lock().unwrap() = texte;
        }
    }
    fn communs(&self) -> Communs {
        Communs {
            demarrage: Some(self.demarrage.load(Ordering::Relaxed)),
            mise_a_jour: EtatMiseAJour::AJour,
            dossier_installateurs: "Installateurs".into(),
            ..Default::default()
        }
    }
    fn changer(&self, cle: &str, valeur: Valeur) {
        if let Valeur::Booleen(b) = valeur {
            if cle == cles::DEMARRAGE {
                self.demarrage.store(b, Ordering::Relaxed);
            }
            self.changements.lock().unwrap().push(format!("{cle}={b}"));
        }
    }
}

// ---- Le déroulement ---------------------------------------------------------------------

struct Essais {
    liens: Arc<Liens>,
    demandes: interface_commune::fenetres::Demandes,
    logiciel: Arc<Essai>,
    journal: Vec<String>,
    /// Le rectangle de l'icône inventée, tout en bas à droite de l'écran.
    icone: [i32; 4],
}

impl Essais {
    fn noter(&mut self, ligne: impl Into<String>) {
        let l = format!("[{:>6} ms] {}", self.debut().elapsed().as_millis(), ligne.into());
        eprintln!("{l}");
        self.journal.push(l);
    }

    fn debut(&self) -> &'static Instant {
        // ÉTAT GLOBAL : l'heure de départ commune à toutes les lignes, prise à la première.
        static DEBUT: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        DEBUT.get_or_init(Instant::now)
    }

    fn echec(&self, quoi: &str) -> ! {
        panic!(
            "{quoi}\nOuvert : {:?}\nActions : {:?}\nChangements : {:?}\nJournal :\n{}",
            self.liens.ouvert(),
            self.logiciel.actions.lock().unwrap(),
            self.logiciel.changements.lock().unwrap(),
            self.journal.join("\n")
        );
    }

    /// Attend que `condition` soit vraie (au plus `secondes`), sinon l'essai échoue.
    fn attendre(&mut self, quoi: &str, secondes: u64, mut condition: impl FnMut(&Essais) -> bool) {
        let debut = Instant::now();
        while !condition(self) {
            if debut.elapsed() > Duration::from_secs(secondes) {
                self.echec(&format!("Rien ne s'est passé : {quoi}"));
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        self.noter(format!("ok : {quoi}"));
    }

    fn actions(&self) -> Vec<String> {
        self.logiciel.actions.lock().unwrap().clone()
    }

    /// Ouvre le volet ou le petit menu, attend qu'il soit montré et prêt (la garde des
    /// premiers instants est passée), et lui donne le clavier.
    fn ouvrir(&mut self, surface: Surface) -> HWND {
        let titre = "Volet de Essai";
        let [g, h, d, b] = self.icone;
        let demande = match surface {
            Surface::Volet => Demande::Volet {
                icone: self.icone,
                clic: Instant::now(),
            },
            Surface::Menu => Demande::Menu {
                icone: self.icone,
                ancre: [(g + d) / 2, (h + b) / 2],
                clic: Instant::now(),
            },
        };
        // Une entrée fabriquée d'abord : Windows laisse alors le programme prendre le premier
        // plan (le clavier de l'essai est un vrai clavier).
        aller_a(10, 10);
        self.demandes.send(demande).expect("demande envoyée");
        self.attendre(&format!("{surface:?} montré"), 15, |e| {
            e.liens.ouvert() == Ouvert::Surface(surface)
        });
        let Some(fen) = fenetre(titre) else {
            self.echec("la fenêtre du volet n'existe pas");
        };
        // L'animation (83 ms) et la garde des premiers instants (250 ms).
        std::thread::sleep(Duration::from_millis(800));
        self.premier_plan(fen, surface);
        fen
    }

    /// La fenêtre a le clavier : sinon on la prend, puis on la clique en un endroit neutre.
    fn premier_plan(&mut self, fen: HWND, surface: Surface) {
        for essai in 0..3 {
            // SAFETY: simple question, sans pointeur.
            if unsafe { GetForegroundWindow() } == fen {
                self.noter("la fenêtre a le clavier");
                return;
            }
            self.noter(format!("pas le premier plan (essai {essai})"));
            // SAFETY: une fenêtre disparue fait seulement échouer l'appel.
            let _ = unsafe { SetForegroundWindow(fen) };
            std::thread::sleep(Duration::from_millis(300));
            // SAFETY: simple question, sans pointeur.
            if unsafe { GetForegroundWindow() } == fen {
                continue;
            }
            // Le volet se clique sans danger sur son titre ; le petit menu, nulle part.
            if surface == Surface::Volet {
                let [g, h, ..] = rectangle(fen);
                let e = echelle(fen);
                cliquer(g + (30.0 * e) as i32, h + (28.0 * e) as i32);
            }
        }
        // SAFETY: simple question, sans pointeur.
        if unsafe { GetForegroundWindow() } != fen {
            self.echec("la fenêtre n'a pas pu prendre le clavier (Windows refuse le premier plan)");
        }
    }

    /// Le réglage a-t-il changé ?
    fn change(&self, quoi: &str) -> bool {
        let changements = self.logiciel.changements.lock().unwrap();
        changements.iter().any(|c| c == quoi)
    }

    fn ferme(&mut self, quoi: &str) {
        self.attendre(quoi, 5, |e| e.liens.ouvert() == Ouvert::Rien);
        // Le temps de la fermeture complète avant l'ouverture suivante.
        std::thread::sleep(Duration::from_millis(700));
    }
}

/// Les étapes, dans l'ordre de la liste en haut de ce fichier.
impl Essais {
    /// Au repos : la fenêtre principale est prête.
    fn attendre_la_fenetre_prete(&mut self, fin: &mpsc::Receiver<String>) {
        let debut = Instant::now();
        while self.liens.surface_prete.load(Ordering::Acquire) == 0 {
            if debut.elapsed() > Duration::from_secs(30) || fin.try_recv().is_ok() {
                self.noter(format!("opengl32 chargé : {}", module_charge("opengl32.dll")));
                self.noter(format!(
                    "libgallium_wgl chargé : {}",
                    module_charge("libgallium_wgl.dll")
                ));
                self.echec("la fenêtre principale n'a pas été préparée (OpenGL absent ?)");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    /// Étapes 1 et 2, le petit menu : Échap le ferme ; flèche bas, Entrée → l'action du logiciel part, le
    /// menu se ferme.
    fn petit_menu_au_clavier(&mut self) {
        self.ouvrir(Surface::Menu);
        touche(VK_ESCAPE);
        self.ferme("Échap ferme le petit menu");

        let fen = self.ouvrir(Surface::Menu);
        photographier(fen, "2a-menu-ouvert");
        touche(VK_DOWN);
        photographier(fen, "2b-menu-apres-fleche-bas");
        touche(VK_RETURN);
        photographier(fen, "2c-menu-apres-entree");
        self.attendre("Entrée dans le petit menu : l'action part", 5, |e| {
            e.actions().contains(&"bonjour".to_string())
        });
        self.ferme("le petit menu se ferme après son choix");
    }

    /// Étapes 3 et 4, le volet : Échap le ferme ; Tab (la roue), Tab (le réglage rapide), Entrée.
    fn volet_au_clavier(&mut self) {
        self.ouvrir(Surface::Volet);
        touche(VK_ESCAPE);
        self.ferme("Échap ferme le volet");

        let fen = self.ouvrir(Surface::Volet);
        photographier(fen, "4a-volet-ouvert");
        touche(VK_TAB);
        photographier(fen, "4b-volet-apres-tab-1");
        touche(VK_TAB);
        photographier(fen, "4c-volet-apres-tab-2");
        touche(VK_RETURN);
        photographier(fen, "4d-volet-apres-entree");
        self.attendre(
            "Tab, Tab, Entrée dans le volet : le réglage rapide change",
            5,
            |e| e.change("essai=true"),
        );
        // Le volet reste ouvert après un interrupteur : Échap le ferme.
        touche(VK_ESCAPE);
        self.ferme("Échap ferme le volet après le réglage");
    }

    /// Étape 5, le volet : clic sur la roue dentée → les Paramètres s'ouvrent.
    fn parametres_par_la_roue(&mut self) -> HWND {
        let fen = self.ouvrir(Surface::Volet);
        let [_, haut, droite, _] = rectangle(fen);
        let ech = echelle(fen);
        self.noter(format!("rectangle du volet {:?}, échelle {ech}", rectangle(fen)));
        cliquer(droite - (30.0 * ech) as i32, haut + (28.0 * ech) as i32);
        self.attendre("clic sur la roue : les Paramètres s'ouvrent", 15, |e| {
            e.liens.autres.ouverte(CLE_FENETRE)
        });
        std::thread::sleep(Duration::from_millis(1_200));
        let Some(p) = fenetre(TITRE) else {
            self.echec("la fenêtre des Paramètres est introuvable");
        };
        p
    }

    /// Étape 6, les Paramètres : navigation et réglage au clavier.
    fn parametres_au_clavier(&mut self, p: HWND) {
        self.premier_plan(p, Surface::Menu);
        // Elle s'ouvre sur la page « Exemple » : on la voit dessinée.
        self.attendre("la page « Exemple » est dessinée", 5, |e| {
            e.logiciel.vue_exemple.lock().unwrap().is_some()
        });
        // Tab → « Rechercher un paramètre », Tab → « Exemple », Tab → « Général », Entrée : on
        // quitte la page « Exemple ».
        for _ in 0..3 {
            touche(VK_TAB);
        }
        touche(VK_RETURN);
        let [g, h, d, b] = rectangle(p);
        let avant = Instant::now();
        aller_a((g + d) / 2, (h + b) / 2);
        std::thread::sleep(Duration::from_millis(500));
        let derniere = *self.logiciel.vue_exemple.lock().unwrap();
        if derniere.is_some_and(|t| t > avant) {
            self.echec(
                "Tab, Tab, Tab, Entrée n'a pas changé de page : la page « Exemple » est toujours dessinée",
            );
        }
        self.noter("ok : la navigation au clavier a changé de page");
        // Tab, Tab (« Mise à jour », « À propos »), Tab (l'interrupteur « Démarrer avec Windows »),
        // Espace. Un ou deux Tab de plus au besoin, avant de conclure.
        let voulu = format!("{}=true", cles::DEMARRAGE);
        touche(VK_TAB);
        touche(VK_TAB);
        for _ in 0..4 {
            touche(VK_TAB);
            touche(VK_SPACE);
            std::thread::sleep(Duration::from_millis(200));
            if self.change(&voulu) {
                break;
            }
        }
        self.attendre("Espace sur l'interrupteur : le réglage change", 5, |e| {
            e.change(&voulu)
        });
    }

    /// Étape 7, les Paramètres : Alt+F4 les ferme.
    fn parametres_fermes(&mut self, p: HWND) {
        self.premier_plan(p, Surface::Menu);
        touche_avec(VK_MENU, VK_F4);
        self.attendre("Alt+F4 ferme les Paramètres", 10, |e| {
            !e.liens.autres.ouverte(CLE_FENETRE)
        });
        std::thread::sleep(Duration::from_millis(800));
    }

    /// Étape 8, le petit menu : clic sur « Paramètres » → ils se rouvrent.
    fn parametres_par_le_petit_menu(&mut self) {
        let fen = self.ouvrir(Surface::Menu);
        let [g, h, ..] = rectangle(fen);
        let ech = echelle(fen);
        self.noter(format!("rectangle du petit menu {:?}", rectangle(fen)));
        // « Dire bonjour » (32), un trait (9) et des écarts, puis « Paramètres » : son centre.
        cliquer(g + (80.0 * ech) as i32, h + (66.0 * ech) as i32);
        self.attendre(
            "clic sur « Paramètres » du petit menu : ils s'ouvrent",
            15,
            |e| e.liens.autres.ouverte(CLE_FENETRE),
        );
    }

    /// Étape 9, les Paramètres : copier et coller dans un champ, avec les autres logiciels (C-142).
    fn copier_et_coller(&mut self) {
        std::thread::sleep(Duration::from_millis(1_200));
        let Some(p) = fenetre(TITRE) else {
            self.echec("la fenêtre des Paramètres rouverte est introuvable");
        };
        self.premier_plan(p, Surface::Menu);
        self.logiciel.champ_montre.store(true, Ordering::Relaxed);
        self.liens.autres.redessiner();
        std::thread::sleep(Duration::from_millis(500));
        photographier(p, "9a-champ");
        let champ = |e: &Essais| e.logiciel.champ.lock().unwrap().clone();

        un_autre_logiciel_copie("un");
        touche_avec(VK_CONTROL, VK_V);
        self.attendre("Ctrl+V colle le texte d'un autre logiciel", 5, |e| {
            champ(e) == "un"
        });
        touche_avec(VK_SHIFT, VK_INSERT);
        self.attendre("Maj+Inser aussi", 5, |e| champ(e) == "unun");
        touche_avec(VK_CONTROL, VK_A);
        touche_avec(VK_CONTROL, VK_C);
        self.attendre("Ctrl+C : un autre logiciel lit la copie", 15, |_| {
            un_autre_logiciel_lit() == "unun"
        });
        un_autre_logiciel_copie("deux");
        touche_avec(VK_SHIFT, VK_DELETE);
        self.attendre("Maj+Suppr vide le champ", 5, |e| champ(e).is_empty());
        self.attendre("Maj+Suppr : un autre logiciel lit la coupe", 15, |_| {
            un_autre_logiciel_lit() == "unun"
        });
        photographier(p, "9b-champ-vide");
    }
}

#[test]
fn les_fenetres_repondent_aux_entrees_fabriquees() {
    if std::env::var("ESSAI_SENDINPUT").as_deref() != Ok("oui") {
        eprintln!(
            "essai ignoré : il ouvre de vraies fenêtres et pilote le clavier et la souris ; \
             il ne tourne que dans les vérifications GitHub (ESSAI_SENDINPUT=oui)."
        );
        return;
    }
    let liens = Arc::new(Liens::default());
    let (demandes, reception) = canal();
    let logiciel = Arc::new(Essai::new());
    let pour_les_fenetres: Arc<dyn Logiciel> = logiciel.clone();
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let (l2, li2) = (pour_les_fenetres, liens.clone());
    let fil = std::thread::spawn(move || {
        let r = veiller(l2, li2, polices, &reception, None);
        let _ = fini.send(format!("{:?}", r.as_ref().map(|_| ()).map_err(|e| e.0.clone())));
    });

    // SAFETY: simple question, sans pointeur.
    let (largeur, hauteur) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let mut e = Essais {
        liens: liens.clone(),
        demandes: demandes.clone(),
        logiciel,
        journal: Vec::new(),
        icone: [largeur - 100, hauteur - 40, largeur - 84, hauteur - 24],
    };
    e.noter(format!("écran {largeur}×{hauteur}"));
    e.attendre_la_fenetre_prete(&fin);
    e.petit_menu_au_clavier();
    e.volet_au_clavier();
    let p = e.parametres_par_la_roue();
    e.parametres_au_clavier(p);
    e.parametres_fermes(p);
    e.parametres_par_le_petit_menu();
    if std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
        e.copier_et_coller();
    }

    // La fin : tout se ferme, la boucle rend la main.
    liens.autres.tout_fermer();
    std::thread::sleep(Duration::from_millis(500));
    let _ = demandes.send(Demande::Quitter);
    let _ = fin.recv_timeout(Duration::from_secs(10));
    drop(fil);
}
