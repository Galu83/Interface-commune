//! Le banc d'essai des huit vérifications « à la main » (`docs/A-LA-MAIN.md`) : il lance `demo`
//! sur le bureau d'une machine jetable de GitHub (`.github/workflows/banc.yml`), fait les gestes
//! (messages de rappel de l'icône, `SendInput`, UI Automation pour la boîte de Windows), change les
//! vrais réglages de cette machine (thème, accent, historique du presse-papiers) et lit les
//! compteurs de `demo --compteurs`.
//!
//! **Jamais ailleurs** : il refuse de tourner sans `GITHUB_ACTIONS=true` (il prend la souris, le
//! clavier, le presse-papiers et les réglages de la session).
//!
//! Lancement : `banc <dossier d'essais>` ; `demo.exe` est pris à côté de ce programme.
//! `BANC_DUREES=courtes` raccourcit les attentes (C-126 et C-132) pour mettre le banc au point :
//! un tel passage n'est pas une preuve, et finit en échec.
//!
//! Le journal ne dit que des compteurs et des verdicts, un par ligne :
//! `C-127 : OK <preuve courte>` ou `C-127 : ÉCART <ce qui manque>` ; un écart fait échouer le
//! passage. Aucune capture n'est gardée : les points de l'écran ne sont lus qu'en mémoire (clarté,
//! teinte d'accent, encre d'une ligne).

#![cfg_attr(not(windows), allow(missing_docs, reason = "rien hors de Windows"))]
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "un banc d'essai : tout échec l'arrête, les tableaux sont lus à des places sûres"
)]
#![allow(
    clippy::let_underscore_must_use,
    reason = "un appel de Windows qui échoue se voit à ce que le banc relève ensuite"
)]
#![allow(clippy::print_stdout, reason = "le banc dit ses verdicts")]
#![allow(
    unsafe_code,
    reason = "les gestes, le presse-papiers et les points de l'écran passent par Windows"
)]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
mod boite;
#[cfg(windows)]
mod bord;

#[cfg(windows)]
fn main() {
    std::process::exit(banc::principal());
}

#[cfg(windows)]
mod banc {
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        VK_A, VK_CONTROL, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_SHIFT, VK_TAB,
    };

    use crate::boite::Uia;
    use crate::bord::{self, Fenetre, attendre, pause};

    const PERSONNALISER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
    /// La teinte d'accent posée par le banc : R=0xC0, G=0x18, B=0x90.
    const ACCENT: [u8; 3] = [0xC0, 0x18, 0x90];
    /// La description inventée de « Signaler un problème » ; le banc en coupe le dernier mot.
    const DESCRIPTION: &str = "Description inventée : échéance ratée COUPER";
    const COUPE: &str = "COUPER";
    const NOM: &str = "Signalement Exemple.txt";

    /// Une ligne de compteurs de `demo --compteurs`.
    #[derive(Debug, Clone, Copy, Default)]
    struct Ligne {
        images: u64,
        reveils: u64,
        gardees: u64,
        memoire: u64,
        user: u64,
        gdi: u64,
        poignees: u64,
    }

    /// Ce qui a raté dans une suite d'ouvertures et de fermetures (C-131).
    #[derive(Default)]
    struct Ratees {
        ecarts: usize,
        ouvertures: usize,
        tardives: usize,
        fermetures: usize,
        lentes: usize,
        /// Pour chaque ouverture ratée : où, pourquoi, et quand la fenêtre est venue.
        causes: Vec<String>,
    }

    impl Ratees {
        fn ajouter(&mut self, o: &Ratees) {
            self.ecarts += o.ecarts;
            self.ouvertures += o.ouvertures;
            self.tardives += o.tardives;
            self.fermetures += o.fermetures;
            self.lentes += o.lentes;
            self.causes.extend(o.causes.iter().cloned());
        }
    }

    fn lire_ligne(texte: &str) -> Option<Ligne> {
        if !texte.starts_with('+') {
            return None;
        }
        let mut l = Ligne::default();
        for mot in texte.split_whitespace() {
            let Some((cle, valeur)) = mot.split_once('=') else {
                continue;
            };
            let Ok(v) = valeur.parse::<u64>() else {
                continue;
            };
            match cle {
                "images" => l.images = v,
                "reveils" => l.reveils = v,
                "gardees" => l.gardees = v,
                "memoire_privee" => l.memoire = v,
                "user" => l.user = v,
                "gdi" => l.gdi = v,
                "poignees" => l.poignees = v,
                _ => {}
            }
        }
        Some(l)
    }

    struct Banc {
        demo: Child,
        exe: PathBuf,
        compteurs: PathBuf,
        dossier: PathBuf,
        cachee: isize,
        volet: Option<isize>,
        /// Les fenêtres de `demo` déjà visibles au repos (la fenêtre principale de la boucle, voilée) :
        /// jamais touchées ni comptées.
        au_repos: Vec<isize>,
        /// Les boîtes « Enregistrer sous » ouvertes par un clic sur le bouton (Tab n'y a pas mené).
        ouvertures_au_clic: std::cell::Cell<usize>,
        /// Les ouvertures pendant lesquelles la fenêtre du volet a été vue montrée sous son voile.
        volets_voiles: std::cell::Cell<usize>,
        taille_volet: (i32, i32),
        repos: Duration,
        immobile: Duration,
        ecarts: Vec<String>,
        uia: Option<Uia>,
    }

    pub fn principal() -> i32 {
        if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
            println!("banc : refusé hors de GitHub Actions (il prend la souris, le clavier et les réglages)");
            return 2;
        }
        let Some(dossier) = std::env::args().nth(1).map(PathBuf::from) else {
            println!("banc <dossier d'essais>");
            return 2;
        };
        let courtes = std::env::var("BANC_DUREES").as_deref() == Ok("courtes");
        // SAFETY: réglage de ce processus seul, avant toute fenêtre.
        let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let Some(mut b) = Banc::lancer(&dossier, courtes) else {
            println!("banc : demo ne s'est pas lancé");
            return 1;
        };
        b.c126();
        b.c127();
        b.c123();
        b.c130();
        b.c131();
        b.c137_c138();
        b.c132();
        b.finir();
        println!("--- {} écart(s) ---", b.ecarts.len());
        if courtes {
            println!("durées courtes : passage de mise au point, pas une preuve");
            return 3;
        }
        i32::from(!b.ecarts.is_empty())
    }

    impl Banc {
        fn lancer(dossier: &Path, courtes: bool) -> Option<Banc> {
            std::fs::create_dir_all(dossier).ok()?;
            let compteurs = dossier.join("compteurs.txt");
            let _ = std::fs::remove_file(&compteurs);
            let exe = std::env::current_exe().ok()?.with_file_name("demo.exe");
            let (l, h) = bord::ecran();
            println!(
                "machine : écran {l}x{h}, Explorateur {}, premier plan sans verrou {}",
                oui(bord::explorateur()),
                oui(bord::sans_verrou_de_premier_plan())
            );
            let demo = Command::new(&exe)
                .arg("--compteurs")
                .arg(&compteurs)
                .spawn()
                .ok()?;
            let pid = demo.id();
            let cachee = attendre(Duration::from_secs(20), || bord::fenetre_cachee(pid));
            let mut b = Banc {
                demo,
                exe,
                compteurs,
                dossier: dossier.to_path_buf(),
                cachee: cachee.map(|(f, _)| f.h).unwrap_or_default(),
                volet: None,
                au_repos: Vec::new(),
                ouvertures_au_clic: std::cell::Cell::new(0),
                volets_voiles: std::cell::Cell::new(0),
                taille_volet: (0, 0),
                repos: Duration::from_secs(if courtes { 20 } else { 120 }),
                immobile: Duration::from_secs(if courtes { 20 } else { 600 }),
                ecarts: Vec::new(),
                uia: Uia::new(),
            };
            if b.cachee == 0 {
                b.finir();
                return None;
            }
            // La mise en route (préparation du volet au repos), puis une ligne de compteurs.
            pause(8000);
            let _ = b.nouvelle_ligne();
            b.au_repos = b.vues().iter().map(|f| f.h).collect();
            println!(
                "demo : en marche, {} fenêtre(s) visible(s) au repos, UIA {}",
                b.au_repos.len(),
                oui(b.uia.is_some())
            );
            Some(b)
        }

        fn pid(&self) -> u32 {
            self.demo.id()
        }

        fn cpu(&self) -> f64 {
            bord::processeur(HANDLE(self.demo.as_raw_handle()))
        }

        fn verdict(&mut self, code: &str, ok: bool, preuve: &str) {
            if ok {
                println!("{code} : OK {preuve}");
            } else {
                println!("{code} : ÉCART {preuve}");
                self.ecarts.push(code.to_string());
            }
        }

        /// Un second lancement de `demo` avec ces arguments (il les passe à l'instance en cours).
        fn demander(&self, args: &[&str]) -> bool {
            Command::new(&self.exe)
                .args(args)
                .status()
                .is_ok_and(|s| s.success())
        }

        fn vues(&self) -> Vec<Fenetre> {
            bord::fenetres(self.pid(), true)
                .into_iter()
                .filter(|f| {
                    f.classe != bord::CLASSE_CACHEE && f.largeur() > 0 && !self.au_repos.contains(&f.h)
                })
                .collect()
        }

        fn vue(&self, h: isize) -> Option<Fenetre> {
            self.vues().into_iter().find(|f| f.h == h)
        }

        fn volet_vu(&self) -> Option<Fenetre> {
            self.vue(self.volet?)
        }

        fn disparue(&self, h: isize) -> bool {
            attendre(Duration::from_secs(6), || self.vue(h).is_none().then_some(())).is_some()
        }

        /// Ce qui est montré de la fenêtre du volet : `V` le volet, `M` le petit menu, `-` rien.
        fn surface(&self) -> char {
            match self.volet_vu() {
                None => '-',
                Some(f) if (f.largeur(), f.hauteur()) == self.taille_volet => 'V',
                Some(_) => 'M',
            }
        }

        fn tout_fermer(&self) {
            for f in self.vues() {
                if Some(f.h) == self.volet {
                    let _ = bord::premier_plan(f.h);
                    bord::touche(VK_ESCAPE.0);
                } else {
                    bord::fermer(f.h);
                }
            }
            let _ = attendre(Duration::from_secs(4), || self.vues().is_empty().then_some(()));
            pause(500);
        }

        // --- Les compteurs ---

        fn texte(&self) -> String {
            std::fs::read_to_string(&self.compteurs).unwrap_or_default()
        }

        fn lignes(&self) -> Vec<Ligne> {
            self.texte().lines().filter_map(lire_ligne).collect()
        }

        fn notes(&self) -> Vec<String> {
            self.texte()
                .lines()
                .filter_map(|l| l.strip_prefix("note : ").map(str::to_string))
                .collect()
        }

        fn notes_depuis(&self, n: usize, motif: &str) -> usize {
            self.notes().iter().skip(n).filter(|l| l.contains(motif)).count()
        }

        /// Attend la prochaine ligne de compteurs (toutes les 5 s) et la rend.
        fn nouvelle_ligne(&self) -> Ligne {
            let n = self.lignes().len();
            attendre(Duration::from_secs(8), || {
                let l = self.lignes();
                if l.len() > n { l.last().copied() } else { None }
            })
            .map(|(l, _)| l)
            .unwrap_or_default()
        }

        // --- Les fenêtres ouvertes par un second lancement ---

        /// La première fenêtre visible absente d'`avant`. La fenêtre du volet n'en est pas une tant
        /// que Windows la dit voilée : pour ouvrir une autre fenêtre, la bibliothèque la montre
        /// ainsi quelques millisecondes (`systeme::reveiller`), et rien n'apparaît à l'écran. Sans
        /// voile, elle compterait, et l'ouverture serait ratée.
        fn neuve(&self, avant: &[isize], voile_vu: &std::cell::Cell<bool>) -> Option<Fenetre> {
            self.vues().into_iter().find(|f| {
                let volet = Some(f.h) == self.volet && bord::voilee(f.h);
                if volet {
                    voile_vu.set(true);
                }
                !volet && !avant.contains(&f.h)
            })
        }

        /// Lance `args`, attend la fenêtre neuve qui se montre (et sa place posée) ; sinon, dit ce
        /// qui a manqué.
        fn ouvrir_ou_dire(&self, args: &[&str]) -> Result<Fenetre, String> {
            let avant: Vec<isize> = self.vues().iter().map(|f| f.h).collect();
            if !self.demander(args) {
                return Err("le second lancement a fini en erreur".into());
            }
            let voile_vu = std::cell::Cell::new(false);
            let neuve = attendre(Duration::from_secs(6), || self.neuve(&avant, &voile_vu));
            if voile_vu.get() {
                self.volets_voiles.set(self.volets_voiles.get() + 1);
            }
            let Some((f, d)) = neuve else {
                return Err("aucune fenêtre en 6 s".into());
            };
            pause(400);
            self.vue(f.h).ok_or_else(|| {
                let laquelle = if Some(f.h) == self.volet {
                    "le volet, sans voile,"
                } else {
                    "une fenêtre"
                };
                format!("{laquelle} vue à {} ms, plus visible 400 ms après", d.as_millis())
            })
        }

        fn ouvrir(&self, args: &[&str]) -> Option<Fenetre> {
            self.ouvrir_ou_dire(args).ok()
        }

        fn fermer_et_attendre(&self, h: isize) -> bool {
            bord::fermer(h);
            self.disparue(h)
        }

        // --- C-126 : la boucle de l'icône au repos ---

        fn c126(&mut self) {
            let n = self.notes().len();
            let l0 = self.nouvelle_ligne();
            let p0 = self.cpu();
            std::thread::sleep(self.repos);
            let l1 = self.nouvelle_ligne();
            let p1 = self.cpu();
            let bloque = self.notes_depuis(n, "ne répond plus");
            let avant: Vec<isize> = self.vues().iter().map(|f| f.h).collect();
            let poste = bord::clic_icone(self.cachee, true);
            let vu = attendre(Duration::from_secs(5), || {
                self.vues().into_iter().find(|f| !avant.contains(&f.h))
            });
            if let Some((f, _)) = &vu {
                pause(700);
                let f = self.vue(f.h).unwrap_or_else(|| f.clone());
                self.volet = Some(f.h);
                self.taille_volet = (f.largeur(), f.hauteur());
            }
            let delai = vu.as_ref().map(|(_, d)| d.as_secs_f64());
            let ok = l1.images == l0.images
                && l1.reveils == l0.reveils
                && bloque == 0
                && p1 - p0 < 0.1
                && delai.is_some_and(|d| d < 1.0);
            self.verdict(
                "C-126",
                ok,
                &format!(
                    "repos {} s : images {}→{}, reveils {}→{}, processeur +{:.3} s, « ne répond plus » {bloque} ; \
                     clic posté {} : volet vu en {} (taille {}x{})",
                    self.repos.as_secs(),
                    l0.images,
                    l1.images,
                    l0.reveils,
                    l1.reveils,
                    p1 - p0,
                    oui(poste),
                    secondes(delai),
                    self.taille_volet.0,
                    self.taille_volet.1
                ),
            );
            self.tout_fermer();
        }

        // --- C-123 : le logiciel ouvre le volet sur une alerte ---

        /// Entrée dans le volet ; rend le nombre de notes `motif` venues ensuite.
        fn entree_dans_le_volet(&self, motif: &str) -> usize {
            if let Some(v) = self.volet {
                let _ = bord::premier_plan(v);
            }
            let n = self.notes().len();
            bord::touche(VK_RETURN.0);
            pause(1500);
            self.notes_depuis(n, motif)
        }

        /// Les points du volet montré (sans son bord), lus en mémoire.
        fn image_du_volet(&self) -> Option<Vec<[u8; 3]>> {
            self.volet_vu().map(|f| Self::points_de(&f, None))
        }

        fn c123(&mut self) {
            self.demander(&["--action", "alerte"]);
            let ouvert = attendre(Duration::from_secs(4), || self.volet_vu()).is_some();
            pause(900);
            let focus = self.volet.is_some_and(|v| bord::au_premier_plan() == v);
            let a1 = self.image_du_volet();
            // Volet ouvert, la même demande : il reste ouvert, sur l'alerte.
            self.demander(&["--action", "alerte"]);
            pause(1500);
            let a2 = self.image_du_volet();
            // Entrée annule l'alerte (le clavier ne confirme jamais) : le volet revient à ses briques.
            let confirmees = self.entree_dans_le_volet("action bureau");
            pause(600);
            let apres_entree = self.image_du_volet();
            self.tout_fermer();
            // Ouvert sur l'alerte, puis un clic ailleurs : caché, rien de confirmé.
            self.demander(&["--action", "alerte"]);
            let _ = attendre(Duration::from_secs(4), || self.volet_vu());
            pause(900);
            let n1 = self.notes().len();
            let (l, h) = bord::ecran();
            bord::cliquer(l / 4, h / 4);
            let cache =
                attendre(Duration::from_secs(3), || self.volet_vu().is_none().then_some(())).is_some();
            pause(1300);
            let rien_ailleurs = self.notes_depuis(n1, "action ") == 0;
            // Clic gauche sur l'icône : le volet sans alerte.
            bord::clic_icone(self.cachee, true);
            let rouvert = attendre(Duration::from_secs(4), || self.volet_vu()).is_some();
            pause(900);
            let simple = self.image_du_volet();
            self.tout_fermer();
            let ecart = |x: &Option<Vec<[u8; 3]>>, y: &Option<Vec<[u8; 3]>>| match (x, y) {
                (Some(x), Some(y)) => bord::ecart(x, y),
                _ => 1.0,
            };
            // L'alerte : l'image ouverte par le logiciel diffère du volet simple ; elle reste la même
            // à la 2e demande ; Entrée la retire et le volet redevient le volet simple.
            let (meme, differe) = (ecart(&a1, &a2), ecart(&a1, &simple));
            let (retiree, revenu) = (ecart(&a1, &apres_entree), ecart(&apres_entree, &simple));
            let sur_l_alerte = differe > 0.02 && retiree > 0.02 && (apres_entree.is_none() || revenu < 0.01);
            let ok = ouvert && a2.is_some() && meme < 0.01 && sur_l_alerte && confirmees == 0;
            let ok = ok && cache && rien_ailleurs && rouvert;
            self.verdict(
                "C-123",
                ok,
                &format!(
                    "ouvert sans clic {}, focus {} ; points changés : 2e demande {:.1} % (reste ouvert {}), \
                     contre le volet simple {:.1} %, après Entrée {:.1} % puis {:.1} % du volet simple ; \
                     « action bureau » {confirmees} ; clic ailleurs le cache {}, sans rien faire {} ; clic \
                     gauche l'ouvre {}",
                    oui(ouvert),
                    oui(focus),
                    meme * 100.0,
                    oui(a2.is_some()),
                    differe * 100.0,
                    retiree * 100.0,
                    revenu * 100.0,
                    oui(cache),
                    oui(rien_ailleurs),
                    oui(rouvert)
                ),
            );
        }

        // --- C-130 : aucune demande d'ouverture perdue ---

        /// `n` clics alternés (gauche d'abord) : la suite des surfaces, les clics sans effet, les
        /// clics qui n'ont pas montré leur surface.
        fn clics(&self, n: usize) -> (String, usize, usize) {
            let mut suite = String::new();
            let (mut sans_effet, mut pas_la_sienne) = (0, 0);
            let mut avant = self.surface();
            for i in 0..n {
                let gauche = i % 2 == 0;
                bord::clic_icone(self.cachee, gauche);
                pause(900);
                let apres = self.surface();
                suite.push(apres);
                if apres == avant {
                    sans_effet += 1;
                }
                let sienne = if gauche { 'V' } else { 'M' };
                if apres != sienne {
                    pas_la_sienne += 1;
                }
                avant = apres;
            }
            (suite, sans_effet, pas_la_sienne)
        }

        fn c130(&mut self) {
            let n0 = self.notes().len();
            let (suite, sans_effet, _) = self.clics(20);
            self.tout_fermer();
            let parametres = self.ouvrir(&["--parametres"]);
            let ferme = parametres.as_ref().is_some_and(|p| self.fermer_et_attendre(p.h));
            pause(600);
            let (suite4, sans_effet4, pas_la_sienne4) = self.clics(4);
            self.tout_fermer();
            let bloque = self.notes_depuis(n0, "ne répond plus");
            let pas_lues = self.notes_depuis(n0, "pas lue");
            let ok = sans_effet == 0 && ferme && sans_effet4 == 0 && pas_la_sienne4 == 0 && bloque == 0;
            self.verdict(
                "C-130",
                ok,
                &format!(
                    "20 clics alternés à 0,9 s : {suite} ({sans_effet} sans effet) ; Paramètres ouverts et fermés {} ; \
                     4 clics : {suite4} ({sans_effet4} sans effet, {pas_la_sienne4} pas sur sa surface) ; \
                     « pas lue » {pas_lues}, « ne répond plus » {bloque}",
                    oui(ferme)
                ),
            );
        }

        // --- C-131 : ouvrir et fermer sans cesse ne fait pas monter la mémoire ---

        /// Ouvre puis ferme `n` fois ; compte les fenêtres changées et ce qui a raté. Une
        /// ouverture ratée est attendue encore 10 s (« tardive », puis fermée) et dit sa cause ;
        /// une fermeture qui ne se voit pas en 6 s est attendue encore 10 s (« lente »).
        fn ouvrir_fermer(&self, args: &[&str], n: usize, modele: &mut Option<Fenetre>) -> Ratees {
            let mut r = Ratees::default();
            for i in 1..=n {
                let avant: Vec<isize> = self.vues().iter().map(|f| f.h).collect();
                let depart = Instant::now();
                let f = match self.ouvrir_ou_dire(args) {
                    Ok(f) => f,
                    Err(cause) => {
                        r.ouvertures += 1;
                        let tardive = attendre(Duration::from_secs(10), || {
                            self.neuve(&avant, &std::cell::Cell::new(false))
                        });
                        let suite = match tardive {
                            Some((f, _)) => {
                                r.tardives += 1;
                                let venue = depart.elapsed().as_millis();
                                let _ = self.fermer_et_attendre(f.h);
                                format!("là {venue} ms après la demande")
                            }
                            None => "jamais venue".into(),
                        };
                        r.causes
                            .push(format!("{} n° {i} sur {n} : {cause}, {suite}", args.join(" ")));
                        continue;
                    }
                };
                match modele {
                    None => *modele = Some(f.clone()),
                    Some(m) => {
                        let place = (0..4).all(|i| (f.rect[i] - m.rect[i]).abs() <= 2);
                        if !place || f.titre != m.titre || f.icone {
                            r.ecarts += 1;
                        }
                    }
                }
                if !self.fermer_et_attendre(f.h) {
                    r.fermetures += 1;
                    if attendre(Duration::from_secs(10), || self.vue(f.h).is_none().then_some(())).is_some() {
                        r.lentes += 1;
                    }
                }
            }
            r
        }

        /// Un tour de C-131 : 50 « Bonjour » et 20 Paramètres, puis ce qui est resté ouvert,
        /// compté et fermé.
        fn tour(&self, bonjour: &mut Option<Fenetre>, parametres: &mut Option<Fenetre>) -> (Ratees, usize) {
            let mut r = self.ouvrir_fermer(&["--action", "fenetre"], 50, bonjour);
            r.ajouter(&self.ouvrir_fermer(&["--parametres"], 20, parametres));
            pause(1000);
            let restees = self.vues().len();
            self.tout_fermer();
            pause(1000);
            (r, restees)
        }

        /// Ce que `demo` tient : ses compteurs, les classes de ses fenêtres, les noms de ses fils.
        fn releve(&self) -> (Ligne, Vec<String>, Vec<String>) {
            let l = self.nouvelle_ligne();
            let fils = bord::fils(self.pid()).into_iter().map(|f| f.nom).collect();
            (l, bord::classes_des_fenetres(self.pid()), fils)
        }

        /// Deux tours de 70 ouvertures. Le premier a le droit à une mise en place, une seule fois ;
        /// le second ne doit presque rien ajouter : une fuite par ouverture y ferait +70. Critère
        /// écrit après l'écart des passages 7, 9 et 10 (`docs/A-LA-MAIN.md`, C-131).
        fn c131(&mut self) {
            const MEMOIRE: i64 = 1400;
            const MISE_EN_PLACE: i64 = 10;
            const ENSUITE: i64 = 3;
            let (mut bonjour, mut parametres) = (None, None);
            let mut r = self.ouvrir_fermer(&["--action", "fenetre"], 5, &mut bonjour);
            r.ajouter(&self.ouvrir_fermer(&["--parametres"], 1, &mut parametres));
            pause(1000);
            let debut = self.lignes().len();
            let (l1, fenetres1, fils1) = self.releve();
            let (r1, restees1) = self.tour(&mut bonjour, &mut parametres);
            let (l2, fenetres2, fils2) = self.releve();
            let (r2, restees2) = self.tour(&mut bonjour, &mut parametres);
            let (l3, fenetres3, fils3) = self.releve();
            r.ajouter(&r1);
            r.ajouter(&r2);
            let restees = restees1 + restees2;
            let gardees = self.lignes().iter().skip(debut).map(|l| l.gardees).max();
            let gardees = gardees.unwrap_or_default().max(l3.gardees);
            let gain = |a: u64, b: u64| b as i64 - a as i64;
            let tient = |a: &Ligne, b: &Ligne, marge: i64| {
                gain(a.memoire, b.memoire) < MEMOIRE
                    && gain(a.user, b.user) <= marge
                    && gain(a.gdi, b.gdi) <= marge
                    && gain(a.poignees, b.poignees) <= marge
            };
            let ok = gardees <= 4
                && tient(&l1, &l2, MISE_EN_PLACE)
                && tient(&l2, &l3, ENSUITE)
                && !bord::en_plus(&fils2, &fils3)
                && r.ecarts == 0
                && r.ouvertures == 0
                && r.fermetures == 0
                && restees == 0;
            let dire = |a: &Ligne, b: &Ligne| {
                format!(
                    "mémoire privée {:+} Ko, USER {}→{}, GDI {}→{}, poignées {}→{}",
                    gain(a.memoire, b.memoire),
                    a.user,
                    b.user,
                    a.gdi,
                    b.gdi,
                    a.poignees,
                    b.poignees
                )
            };
            self.verdict(
                "C-131",
                ok,
                &format!(
                    "deux tours de 70 ouvertures (50 « Bonjour », 20 Paramètres), gardées ≤ {gardees} ; \
                     1er tour (+{MISE_EN_PLACE} au plus) : {}, fenêtres : {}, fils : {} ; \
                     2e tour (+{ENSUITE} au plus, aucun fil de plus) : {}, fenêtres : {}, fils : {} ; \
                     place, taille ou titre changés {} ; ouvertures ratées {} (dont venues ensuite : {}){}, \
                     fermetures ratées {} (dont faites après 6 s : {}), restées ouvertes {restees} ; \
                     volet montré sous son voile pendant {} ouverture(s)",
                    dire(&l1, &l2),
                    bord::differences(&fenetres1, &fenetres2),
                    bord::differences(&fils1, &fils2),
                    dire(&l2, &l3),
                    bord::differences(&fenetres2, &fenetres3),
                    bord::differences(&fils2, &fils3),
                    r.ecarts,
                    r.ouvertures,
                    r.tardives,
                    r.causes.iter().map(|c| format!(" [{c}]")).collect::<String>(),
                    r.fermetures,
                    r.lentes,
                    self.volets_voiles.get()
                ),
            );
        }

        // --- C-127 : le thème suit Windows ---

        /// Les points d'une fenêtre, sans son bord ni ce que `dessus` recouvre.
        fn points_de(f: &Fenetre, dessus: Option<&Fenetre>) -> Vec<[u8; 3]> {
            let mut r = [f.rect[0] + 10, f.rect[1] + 10, f.rect[2] - 10, f.rect[3] - 10];
            if let Some(d) = dessus {
                let croise = d.rect[0] < r[2] && d.rect[2] > r[0] && d.rect[1] < r[3] && d.rect[3] > r[1];
                if croise {
                    if d.rect[0] - r[0] > 60 {
                        r[2] = r[2].min(d.rect[0] - 1);
                    } else {
                        r[3] = r[3].min(d.rect[1] - 1);
                    }
                }
            }
            bord::points(r)
        }

        /// Attend (`delai` au plus) que `change` soit vrai pour les points de la fenêtre ; rend le
        /// délai en secondes.
        fn suivre(
            f: &Fenetre,
            dessus: Option<&Fenetre>,
            delai: Duration,
            change: impl Fn(&[[u8; 3]]) -> bool,
        ) -> Option<f64> {
            attendre(delai, || change(&Self::points_de(f, dessus)).then_some(()))
                .map(|(_, d)| d.as_secs_f64())
        }

        fn c127(&mut self) {
            let clair = bord::lire_dword(PERSONNALISER, "AppsUseLightTheme")
                .unwrap_or(1)
                .min(1);
            let parametres = self.ouvrir(&["--parametres"]);
            bord::clic_icone(self.cachee, true);
            let volet = attendre(Duration::from_secs(4), || self.volet_vu()).map(|(f, _)| f);
            pause(1200);
            let (Some(p), Some(v)) = (parametres, volet) else {
                self.verdict(
                    "C-127",
                    false,
                    "le volet ou les Paramètres ne se sont pas ouverts",
                );
                self.tout_fermer();
                return;
            };
            let pv = |f: &Fenetre| Self::points_de(f, None);
            let pp = |f: &Fenetre| Self::points_de(f, Some(&v));
            let (cv, cp) = (bord::clarte(&pv(&v)), bord::clarte(&pp(&p)));
            let loin = |avant: f64| move |pts: &[[u8; 3]]| (bord::clarte(pts) - avant).abs() > 50.0;
            // Le registre seul, sans message : suivi ou non en 2,5 s (un relevé toutes les 2 s le
            // suivrait).
            bord::ecrire_dword(PERSONNALISER, "AppsUseLightTheme", 1 - clair);
            let seul = Self::suivre(&v, None, Duration::from_millis(2500), loin(cv));
            let t = Instant::now();
            bord::diffuser(Some("ImmersiveColorSet"));
            let envoi = t.elapsed().as_secs_f64();
            let theme_v = Self::suivre(&v, None, Duration::from_secs(3), loin(cv)).map(|d| d + envoi);
            let theme_p = Self::suivre(&p, Some(&v), Duration::from_secs(3), loin(cp)).map(|d| d + envoi);
            // L'accent : une teinte qu'aucun thème n'a, dans les deux valeurs que lit la bibliothèque.
            let (av, ap) = (bord::points_d_accent(&pv(&v)), bord::points_d_accent(&pp(&p)));
            let [r, g, b] = ACCENT;
            bord::ecrire_dword(
                "Software\\Microsoft\\Windows\\DWM",
                "AccentColor",
                u32::from_le_bytes([r, g, b, 0xFF]),
            );
            bord::ecrire_octets(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent",
                "AccentPalette",
                &[r, g, b, 0].repeat(8),
            );
            let t = Instant::now();
            bord::diffuser(Some("ImmersiveColorSet"));
            let envoi = t.elapsed().as_secs_f64();
            let assez = |avant: usize| move |pts: &[[u8; 3]]| bord::points_d_accent(pts) >= avant + 10;
            let accent_v = Self::suivre(&v, None, Duration::from_secs(3), assez(av)).map(|d| d + envoi);
            let accent_p = Self::suivre(&p, Some(&v), Duration::from_secs(3), assez(ap)).map(|d| d + envoi);
            let (av2, ap2) = (bord::points_d_accent(&pv(&v)), bord::points_d_accent(&pp(&p)));
            self.tout_fermer();
            // Les fenêtres de winit du processus, montrées ou non : chacune reçoit les messages
            // diffusés par Windows.
            let de_winit = bord::fenetres(self.pid(), false)
                .iter()
                .filter(|f| f.classe == "Window Class")
                .count();
            let (g, im) = self.reveils_du_theme(clair);
            let gardees = self.nouvelle_ligne().gardees;
            let vite = |d: Option<f64>| d.is_some_and(|d| d < 0.7);
            // Suivi sans message : permis seulement s'il est aussi immédiat (une écoute du registre).
            let sans_message_ok = seul.is_none_or(|d| d < 0.7);
            let accent_ok = vite(accent_p) && vite(accent_v);
            let ok = vite(theme_v)
                && vite(theme_p)
                && sans_message_ok
                && accent_ok
                && g == [0, 1, 1, 1, 0, 0, 0, 0];
            self.verdict(
                "C-127",
                ok,
                &format!(
                    "clair→sombre : volet {}, Paramètres {} (clarté {cv:.0}/{cp:.0}) ; registre seul, sans message : \
                     volet suivi en {} ; accent : volet {} ({av}→{av2} points), Paramètres {} ({ap}→{ap2} points) ; \
                     tout fermé ({gardees} fenêtre(s) gardée(s), {de_winit} fenêtre(s) de winit), reveils gagnés : rien {}, thème {}/{}/{}, \
                     taille du pointeur {}/{}, WM_SETTINGCHANGE sans rapport {}/{} (images gagnées aux mêmes pas : \
                     {im:?})",
                    secondes(theme_v),
                    secondes(theme_p),
                    secondes(seul),
                    secondes(accent_v),
                    secondes(accent_p),
                    g[0],
                    g[1],
                    g[2],
                    g[3],
                    g[4],
                    g[5],
                    g[6],
                    g[7]
                ),
            );
        }

        /// Tout fermé : ce que gagne `reveils` à chaque pas : rien, le thème rendu à `clair`, le
        /// thème changé, le thème rendu, la taille du pointeur (deux fois), un `WM_SETTINGCHANGE`
        /// sans rapport (deux fois).
        fn reveils_du_theme(&self, clair: u32) -> ([u64; 8], [u64; 8]) {
            pause(3000);
            let _ = self.nouvelle_ligne();
            let l = self.nouvelle_ligne();
            let (mut avant, mut images_avant) = (l.reveils, l.images);
            let mut gains = [0u64; 8];
            let mut images = [0u64; 8];
            for (i, gain) in gains.iter_mut().enumerate() {
                match i {
                    1 | 3 => {
                        bord::ecrire_dword(PERSONNALISER, "AppsUseLightTheme", clair);
                        bord::diffuser(Some("ImmersiveColorSet"));
                    }
                    2 => {
                        bord::ecrire_dword(PERSONNALISER, "AppsUseLightTheme", 1 - clair);
                        bord::diffuser(Some("ImmersiveColorSet"));
                    }
                    4 => {
                        bord::taille_du_pointeur(3);
                    }
                    5 => {
                        bord::taille_du_pointeur(1);
                    }
                    6 | 7 => {
                        bord::diffuser(Some("Environment"));
                    }
                    _ => {}
                }
                let _ = self.nouvelle_ligne();
                let l = self.nouvelle_ligne();
                *gain = l.reveils.saturating_sub(avant);
                images[i] = l.images.saturating_sub(images_avant);
                (avant, images_avant) = (l.reveils, l.images);
            }
            (gains, images)
        }

        // --- C-137 et C-138 : « Signaler un problème », copier et enregistrer ---

        fn centre(h: isize) -> (i32, i32) {
            let z = bord::zone_cliente(h);
            ((z[0] + z[2]) / 2, (z[1] + z[3]) / 2)
        }

        /// La ligne d'avis, sous les boutons : son encre et son empreinte.
        fn avis(h: isize) -> (usize, u64) {
            let p = Self::points_de_l_avis(h);
            (bord::encre(&p), bord::empreinte(&p))
        }

        fn points_de_l_avis(h: isize) -> Vec<[u8; 3]> {
            let z = bord::zone_cliente(h);
            bord::points([z[0] + 24, z[3] - 44, z[2] - 24, z[3] - 18])
        }

        /// Lit la copie qui vient d'être faite.
        fn copie(attendu: &str) -> (bool, String) {
            pause(900);
            let c = bord::lire_presse_papiers();
            let juste = c.texte.as_deref().map(comparable) == Some(comparable(attendu));
            let ok = juste && c.exclu_du_suivi && c.historique == Some(0) && c.en_ligne == Some(0);
            let dire = |v: Option<u32>| v.map_or("absent".into(), |v| v.to_string());
            (
                ok,
                format!(
                    "texte juste {}, Exclude… {}, CanIncludeInClipboardHistory {}, CanUploadToCloudClipboard {}",
                    oui(juste),
                    oui(c.exclu_du_suivi),
                    dire(c.historique),
                    dire(c.en_ligne)
                ),
            )
        }

        fn c137_c138(&mut self) {
            let historique =
                bord::ecrire_dword("Software\\Microsoft\\Clipboard", "EnableClipboardHistory", 1);
            let Some(s) = self.ouvrir(&["--action", "signaler"]) else {
                self.verdict("C-137", false, "« Signaler un problème » ne s'est pas ouvert");
                self.verdict("C-138", false, "« Signaler un problème » ne s'est pas ouvert");
                return;
            };
            let focus = bord::premier_plan(s.h);
            let (x, y) = Self::centre(s.h);
            bord::cliquer(x, y);
            bord::taper(DESCRIPTION);
            for _ in 0..COUPE.chars().count() {
                bord::touche_avec(VK_LEFT.0, &[VK_SHIFT.0]);
            }
            bord::vider_presse_papiers();
            bord::touche_avec(u16::from(b'X'), &[VK_CONTROL.0]);
            let (ok_x, dit_x) = Self::copie(COUPE);
            // Continuer : le rapport (inventé) vient en une seconde.
            bord::touche(VK_TAB.0);
            bord::touche(VK_RETURN.0);
            pause(2500);
            let reste = DESCRIPTION.strip_suffix(COUPE).unwrap_or(DESCRIPTION);
            let rapport = rapport_attendu(reste);
            bord::cliquer(x, y);
            bord::touche_avec(VK_A.0, &[VK_CONTROL.0]);
            bord::vider_presse_papiers();
            bord::touche_avec(u16::from(b'C'), &[VK_CONTROL.0]);
            let (ok_c, dit_c) = Self::copie(&rapport);
            bord::vider_presse_papiers();
            bord::touche(VK_TAB.0);
            bord::touche(VK_RETURN.0);
            let (ok_b, dit_b) = Self::copie(&rapport);
            self.verdict(
                "C-137",
                historique && ok_x && ok_c && ok_b,
                &format!(
                    "historique allumé {}, fenêtre au premier plan {} ; Ctrl+X dans la description : {dit_x} ; \
                     Ctrl+C sur le rapport sélectionné (le morceau coupé n'y est plus) : {dit_c} ; bouton « Copier » : \
                     {dit_b}",
                    oui(historique),
                    oui(focus)
                ),
            );
            self.c138(&s, &rapport);
            self.tout_fermer();
        }

        /// Ouvre la boîte : le champ, Tab (« Copier »), Tab (« Enregistrer… »), Entrée. Rend la
        /// boîte et la ligne d'avis juste avant.
        fn ouvrir_la_boite(&self, s: &Fenetre) -> (Option<isize>, (usize, u64)) {
            let _ = bord::premier_plan(s.h);
            let (x, y) = Self::centre(s.h);
            bord::cliquer(x, y);
            bord::touche(VK_TAB.0);
            bord::touche(VK_TAB.0);
            pause(300);
            let avant = Self::avis(s.h);
            bord::touche(VK_RETURN.0);
            if let Some(b) = self.boite_dans(Duration::from_secs(4), None) {
                return (Some(b), avant);
            }
            // Sinon, un clic sur le bouton : juste à droite de « Copier », repéré à sa couleur
            // d'accent (la teinte posée par le banc en C-127).
            self.ouvertures_au_clic.set(self.ouvertures_au_clic.get() + 1);
            if let Some((x, y)) = Self::bouton_apres_copier(s.h) {
                let _ = bord::premier_plan(s.h);
                bord::cliquer(x, y);
            }
            (self.boite(None), avant)
        }

        /// Le milieu du bouton qui suit « Copier » (« Enregistrer… »), en points de l'écran.
        fn bouton_apres_copier(h: isize) -> Option<(i32, i32)> {
            let z = bord::zone_cliente(h);
            let r = [z[0], (z[3] - 140).max(z[1]), z[2], z[3]];
            let largeur = (r[2] - r[0]).max(1) as usize;
            let pts = bord::points(r);
            let accent: Vec<(usize, usize)> = pts
                .iter()
                .enumerate()
                .filter(|(_, c)| bord::points_d_accent(&[**c]) == 1)
                .map(|(i, _)| (i % largeur, i / largeur))
                .collect();
            if accent.len() < 200 {
                return None;
            }
            let droite = accent.iter().map(|p| p.0).max()? as i32;
            let (haut, bas) = (
                accent.iter().map(|p| p.1).min()? as i32,
                accent.iter().map(|p| p.1).max()? as i32,
            );
            Some((r[0] + droite + 8 + 24, r[1] + (haut + bas) / 2))
        }

        fn boite_dans(&self, delai: Duration, sauf: Option<isize>) -> Option<isize> {
            attendre(delai, || {
                self.vues()
                    .into_iter()
                    .find(|f| f.classe == "#32770" && Some(f.h) != sauf)
                    .map(|f| f.h)
            })
            .map(|(h, _)| h)
        }

        /// La boîte de Windows (`#32770`) de `demo`, autre que `sauf`.
        fn boite(&self, sauf: Option<isize>) -> Option<isize> {
            self.boite_dans(Duration::from_secs(6), sauf)
        }

        /// Enregistre sous `dossier\NOM` (le chemin entier tapé dans le nom, puis Enregistrer).
        fn enregistrer_dans(&self, uia: &Uia, boite: isize, dossier: &Path) -> bool {
            let _ = bord::premier_plan(boite);
            let ok = uia.focaliser_nom(boite);
            pause(300);
            bord::touche_avec(VK_A.0, &[VK_CONTROL.0]);
            let ok = ok && bord::taper(&dossier.join(NOM).display().to_string());
            pause(500);
            bord::touche(VK_RETURN.0);
            // Une liste de complétion ouverte prend la première Entrée : une seconde, si la boîte est là.
            pause(1500);
            if self.vue(boite).is_some() && self.boite_dans(Duration::ZERO, Some(boite)).is_none() {
                let _ = bord::premier_plan(boite);
                bord::touche(VK_RETURN.0);
            }
            ok
        }

        /// Une boîte restée ouverte est annulée (elle bloquerait la suite).
        fn sans_boite(&self, uia: &Uia, boite: Option<isize>) {
            if let Some(b) = boite.filter(|b| self.vue(*b).is_some()) {
                uia.appuyer(b, "2");
                let _ = self.disparue(b);
            }
        }

        fn c138(&mut self, s: &Fenetre, rapport: &str) {
            let Some(uia) = self.uia.take() else {
                self.verdict("C-138", false, "UI Automation indisponible");
                return;
            };
            let fichier = dossier_telechargements().join(NOM);
            let _ = std::fs::remove_file(&fichier);
            // 1. La boîte, son nom proposé, le dossier de départ (là où le fichier arrive).
            let (b1, _) = self.ouvrir_la_boite(s);
            let nom = b1.and_then(|b| uia.nom(b)).unwrap_or_default();
            let enregistre = b1.is_some_and(|b| uia.appuyer(b, "1") && self.disparue(b));
            self.sans_boite(&uia, b1);
            pause(1200);
            let relu = std::fs::read(&fichier)
                .ok()
                .map(|o| String::from_utf8_lossy(&o).into_owned());
            let accents = relu
                .as_deref()
                .is_some_and(|t| comparable(t) == comparable(rapport));
            let (encre_reussite, _) = Self::avis(s.h);
            let (_, verts_reussite) = bord::rouges_verts(&Self::points_de_l_avis(s.h));
            let _ = std::fs::remove_file(&fichier);
            // 2. Un autre dossier, choisi dans la boîte ; 3. la boîte s'en souvient.
            let autre = self.dossier.join("autre dossier");
            let _ = std::fs::create_dir_all(&autre);
            let (b2, _) = self.ouvrir_la_boite(s);
            let ecrit2 = b2.is_some_and(|b| self.enregistrer_dans(&uia, b, &autre));
            let restee2 = b2.is_some_and(|b| self.vue(b).is_some());
            self.sans_boite(&uia, b2);
            pause(1200);
            let ailleurs = autre.join(NOM).exists();
            let ou2 = (ailleurs, fichier.exists());
            let _ = std::fs::remove_file(&fichier);
            let _ = std::fs::remove_file(autre.join(NOM));
            let (b3, _) = self.ouvrir_la_boite(s);
            let _ = b3.is_some_and(|b| uia.appuyer(b, "1") && self.disparue(b));
            self.sans_boite(&uia, b3);
            pause(1200);
            let ou3 = (autre.join(NOM).exists(), fichier.exists());
            let souvenu = ou3 == (true, false);
            let _ = std::fs::remove_file(&fichier);
            let _ = std::fs::remove_file(autre.join(NOM));
            // 4. Annuler : rien n'est dit sous les boutons.
            let (b4, avant) = self.ouvrir_la_boite(s);
            let annule = b4.is_some_and(|b| uia.appuyer(b, "2") && self.disparue(b));
            self.sans_boite(&uia, b4);
            pause(1200);
            let apres = Self::avis(s.h);
            let rien_dit = annule && (apres.0 < 25 || apres.1 == avant.1);
            // 5. Un dossier interdit.
            let windows = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
            let (mut refus, ecrit, mut dit_refus) = self.refus(&uia, s, &windows, "le dossier de Windows");
            if ecrit {
                // Écrire dans le dossier de Windows est permis sur cette machine (administrateur, sans
                // UAC) : un dossier que personne ne peut écrire, refusé à tous par son ACL.
                let interdit = self.dossier.join("interdit");
                let _ = std::fs::create_dir_all(&interdit);
                let pose = Command::new("icacls")
                    .arg(&interdit)
                    .args(["/deny", "*S-1-1-0:(OI)(CI)(W)"])
                    .output()
                    .is_ok_and(|o| o.status.success());
                let (r, _, d) = self.refus(&uia, s, &interdit, "un dossier interdit en écriture à tous");
                refus = r && pose;
                dit_refus = format!("{dit_refus} ; ACL posée {} ; {d}", oui(pose));
            }
            self.uia = Some(uia);
            let nom_juste = nom == NOM || Some(nom.as_str()) == NOM.strip_suffix(".txt");
            let ok = nom_juste && enregistre && accents && ailleurs && souvenu && rien_dit && refus;
            self.verdict(
                "C-138",
                ok,
                &format!(
                    "nom proposé « {nom} » ; enregistré dans les Téléchargements de la machine {} ; relu, accents \
                     justes {} ; avis de réussite ({encre_reussite} points d'encre, {verts_reussite} verts) ; autre dossier choisi {} et \
                     retrouvé à la réouverture {} ; Annuler ne dit rien {} ({} points) ; {dit_refus} ; boîtes ouvertes \
                     {}/4 avant le dossier interdit ({} au clic sur le bouton) ; 2e boîte : nom écrit et appuyé {}, \
                     restée ouverte {}, fichier dans l'autre dossier {} / les Téléchargements {} ; 3e : {} / {}",
                    oui(enregistre && relu.is_some()),
                    oui(accents),
                    oui(ailleurs),
                    oui(souvenu),
                    oui(rien_dit),
                    apres.0,
                    [b1, b2, b3, b4].iter().filter(|b| b.is_some()).count(),
                    self.ouvertures_au_clic.get(),
                    oui(ecrit2),
                    oui(restee2),
                    oui(ou2.0),
                    oui(ou2.1),
                    oui(ou3.0),
                    oui(ou3.1)
                ),
            );
        }

        /// Enregistrer dans le dossier de Windows ; rend si le refus est dit sous les boutons.
        fn refus(&self, uia: &Uia, s: &Fenetre, windows: &Path, quoi: &str) -> (bool, bool, String) {
            let cible = windows.join(NOM);
            let _ = std::fs::remove_file(&cible);
            let (b, avant) = self.ouvrir_la_boite(s);
            let Some(b) = b else {
                return (false, false, format!("{quoi} : la boîte ne s'est pas ouverte"));
            };
            let envoye = self.enregistrer_dans(uia, b, windows);
            pause(2000);
            // Windows peut refuser lui-même, dans une boîte à lui, avant de rendre le chemin.
            let sienne = self.boite(Some(b));
            if let Some(m) = sienne {
                bord::fermer(m);
                if !self.disparue(m) {
                    let _ = bord::premier_plan(m);
                    bord::touche(VK_ESCAPE.0);
                }
            }
            if self.vue(b).is_some() {
                uia.appuyer(b, "2");
                self.disparue(b);
            }
            pause(1200);
            let telechargements = dossier_telechargements().join(NOM);
            let ecrit = cible.exists() || telechargements.exists();
            let _ = std::fs::remove_file(&cible);
            let _ = std::fs::remove_file(&telechargements);
            let (encre, empreinte) = Self::avis(s.h);
            let (rouges, verts) = bord::rouges_verts(&Self::points_de_l_avis(s.h));
            let dit = encre >= 25 && empreinte != avant.1 && rouges >= 20;
            // La boîte de Windows essaie d'écrire avant de rendre le chemin : elle refuse elle-même un
            // dossier interdit, et la bibliothèque ne le reçoit pas. Alors le refus sous les boutons
            // n'est pas joignable ainsi : il faut seulement que rien ne soit écrit ni dit réussi.
            let par_windows = sienne.is_some() && !dit;
            (
                !ecrit && (dit || par_windows),
                ecrit,
                format!(
                    "{quoi} : envoyé {}, fichier écrit {}, {}",
                    oui(envoye),
                    oui(ecrit),
                    if dit {
                        format!(
                            "refus dit sous les boutons ({encre} points d'encre, {rouges} rouges, {verts} verts)"
                        )
                    } else if par_windows {
                        "refusé par la boîte de Windows elle-même, rien dit sous les boutons (le refus sous les \
                         boutons n'est pas joignable ainsi : non prouvé)"
                            .to_string()
                    } else {
                        format!("aucun refus vu ({encre} points d'encre, {rouges} rouges, {verts} verts)")
                    }
                ),
            )
        }

        // --- C-132 : une fenêtre ouverte et immobile ne dessine rien ---

        fn immobile(&self, quoi: &str) -> (bool, String) {
            let ouverte = match quoi {
                "volet" => {
                    // Loin du volet, et plus touchée ensuite : pour l'appui court.
                    let (x, y) = Self::loin_du_volet();
                    let _ = bord::poser_la_souris(x, y);
                    pause(500);
                    bord::clic_icone(self.cachee, true);
                    attendre(Duration::from_secs(4), || self.volet_vu()).map(|(f, _)| f)
                }
                "Paramètres" => self.ouvrir(&["--parametres"]),
                _ => self.ouvrir(&["--action", "lecture"]),
            };
            let Some(f) = ouverte else {
                return (false, format!("{quoi} : pas ouvert"));
            };
            pause(3000);
            let l0 = self.nouvelle_ligne();
            let p0 = self.cpu();
            let f0 = bord::fils(self.pid());
            std::thread::sleep(self.immobile);
            let f1 = bord::fils(self.pid());
            let l1 = self.nouvelle_ligne();
            let p1 = self.cpu();
            let gourmands = bord::fils_gourmands(&f0, &f1, 3);
            let encore = self.vue(f.h).is_some();
            let (court, dire_court) = if quoi == "volet" {
                self.appui_court()
            } else {
                (true, String::new())
            };
            self.tout_fermer();
            let memoire = l1.memoire as i64 - l0.memoire as i64;
            let ok = court && encore && l1.images == l0.images && memoire <= 100 && p1 - p0 < 0.5;
            (
                ok,
                format!(
                    "{quoi} : images {}→{}, mémoire {memoire:+} Ko, processeur +{:.3} s (fils : {gourmands}), encore ouvert {}{}{dire_court}",
                    l0.images,
                    l1.images,
                    p1 - p0,
                    oui(encore),
                    if dire_court.is_empty() { "" } else { ", " }
                ),
            )
        }

        fn loin_du_volet() -> (i32, i32) {
            let (l, h) = bord::ecran();
            (l / 4, h / 4)
        }

        /// Le volet ouvert et la souris immobile depuis longtemps (le filet « clic en dehors » est au
        /// pas du calme) : l'appui le plus court, dehors, sur une fenêtre qui ne prend pas le
        /// focus. Seul le filet peut alors fermer le volet.
        fn appui_court(&self) -> (bool, String) {
            let (x, y) = Self::loin_du_volet();
            let Some(cible) = bord::SansFocus::autour(x, y) else {
                return (false, "appui court : pas de fenêtre où appuyer".into());
            };
            pause(500);
            let avant = self.volet_vu().is_some();
            let envoye = bord::appui_court(x, y);
            let devant = bord::au_premier_plan() == cible.poignee();
            let ferme = attendre(Duration::from_secs(2), || self.volet_vu().is_none().then_some(()));
            let delai = ferme.map(|(_, d)| d.as_secs_f64());
            (
                avant && envoye && !devant && delai.is_some(),
                format!(
                    "appui court dehors au calme : volet ouvert avant {}, focus laissé {}, fermé en {}",
                    oui(avant),
                    oui(!devant),
                    secondes(delai)
                ),
            )
        }

        fn c132(&mut self) {
            let (a, da) = self.immobile("Fenêtre de lecture");
            let (b, db) = self.immobile("Paramètres");
            let (c, dc) = self.immobile("volet");
            self.verdict(
                "C-132",
                a && b && c,
                &format!(
                    "{} s immobiles chacun : {da} ; {db} ; {dc}",
                    self.immobile.as_secs()
                ),
            );
        }

        fn finir(&mut self) {
            if self.cachee != 0 {
                bord::fermer(self.cachee);
            }
            let fini = attendre(Duration::from_secs(10), || self.demo.try_wait().ok().flatten()).is_some();
            if !fini {
                // Arrêté par son handle.
                let _ = self.demo.kill();
                let _ = self.demo.wait();
            }
            println!(
                "demo : fermé {}",
                if fini { "par sa fenêtre" } else { "par son handle" }
            );
        }
    }

    fn oui(b: bool) -> &'static str {
        if b { "oui" } else { "non" }
    }

    fn secondes(d: Option<f64>) -> String {
        d.map_or("jamais".into(), |d| format!("{d:.2} s"))
    }

    /// Un texte comparable : fins de ligne de Windows ramenées, blancs de fin de ligne retirés.
    fn comparable(t: &str) -> String {
        t.trim_start_matches('\u{FEFF}')
            .replace("\r\n", "\n")
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
            .trim_end()
            .to_string()
    }

    /// Le rapport que `demo` prépare pour cette description (`examples/demo.rs`, `rapport`).
    fn rapport_attendu(description: &str) -> String {
        format!(
            "Exemple 1.0.0\nWindows 11\n\nCe qui s'est passé :\n{description}\n\nLes dernières lignes du journal :\n{}",
            "+00:00:01 [info] essai : une ligne inventée.\n".repeat(40)
        )
    }

    fn dossier_telechargements() -> PathBuf {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
        // SAFETY: le texte rendu par Windows est copié, puis libéré une seule fois.
        unsafe {
            let Ok(p) = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None) else {
                return PathBuf::new();
            };
            let chemin = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            PathBuf::from(chemin)
        }
    }
}
