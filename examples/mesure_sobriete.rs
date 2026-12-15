//! Mesure la sobriété de la bibliothèque (`docs/SOBRIETE.md`) : la mémoire (pointe et repos),
//! les images dessinées par seconde au repos (volet ouvert sans rien toucher, puis tout fermé)
//! et le temps d'ouverture (préparation de la fenêtre, volet et petit menu, à froid et à chaud).
//! Un logiciel inventé ; aucune icône près de l'horloge.
//!
//! **Ce programme ouvre de vraies fenêtres** (egui, OpenGL), voilées comme pour
//! `mesure_ouverture` ; il ne tourne que sur GitHub (workflow `sobriete.yml`), jamais sur le PC
//! du propriétaire : sans la variable `ESSAI_SOBRIETE=oui`, il ne fait rien.
//!
//! Le même fichier vit dans l'ancienne version (branche `mesure/sobriete-main`) et dans la
//! refonte, pour mesurer les deux de la même façon, sur la même machine :
//!
//! `mesure_sobriete --essais 7 refonte=<exe de la refonte> ancienne=<exe de l'ancienne>`
//!
//! Le chef lance chaque essai dans un processus neuf (`--un-essai` : winit n'accepte qu'une
//! boucle de fenêtres par programme, et une ouverture à froid ne se refait qu'ainsi), en
//! alternant les versions ; un tour d'échauffement n'est pas compté. Il écrit chaque essai, puis
//! un tableau des médianes et, pour deux versions, si la première tient le budget de la seconde
//! (« pas pire », à la marge de mesure près).

#![allow(
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "un programme de mesure écrit ce qu'il mesure"
)]

use std::process::ExitCode;

/// Le rythme des fondus (`--fondu`), la branche `mesure/fondu` et son workflow `fondu.yml`.
#[path = "mesure_sobriete/fondu.rs"]
mod fondu;

/// La variable qui permet la mesure : posée seulement par les workflows `sobriete.yml` et `fondu.yml`.
const VARIABLE: &str = "ESSAI_SOBRIETE";

fn main() -> ExitCode {
    if std::env::var(VARIABLE).as_deref() != Ok("oui") {
        println!(
            "{VARIABLE}=oui absente : rien n'est mesuré (ce programme ouvre de vraies fenêtres ; il ne tourne que sur GitHub)."
        );
        return ExitCode::SUCCESS;
    }
    lancer()
}

fn lancer() -> ExitCode {
    let mut args = std::env::args().skip_while(|a| a != "--un-fondu").skip(1);
    if let Some(reglage) = args.next() {
        fondu::lancer(&reglage)
    } else if std::env::args().any(|a| a == "--un-essai") {
        essai::lancer()
    } else {
        chef::lancer()
    }
}

/// Un essai, dans son propre processus : une seule ligne `SOBRIETE cle=valeur …` sur la sortie
/// (ou `SOBRIETE echec=…`) ; le journal du logiciel inventé va sur la sortie d'erreur.
mod essai {
    use std::process::ExitCode;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use interface_commune::autres_fenetres::garder_cachees;
    use interface_commune::fenetres::{Demande, Demandes, Liens, Ouvert, canal};
    use interface_commune::horloge::lancer_le_fil_des_fenetres;
    use interface_commune::parametres::CLE_FENETRE;
    use interface_commune::theme::Surface;
    use interface_commune::volet::{ImageVue, images_dessinees, observer, reveils_de_la_logique};
    use interface_commune::{
        Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, systeme,
    };

    /// Le plus long qu'on attend un signe (fenêtre prête, ouverte, fermée) : au-delà, l'essai
    /// échoue et dit ce qui manque.
    const PLAFOND: Duration = Duration::from_secs(15);
    /// La durée d'un comptage d'images au repos.
    const COMPTAGE: Duration = Duration::from_secs(10);
    /// Le pas du relevé de la mémoire (sa pointe).
    const PAS_DU_RELEVE: Duration = Duration::from_millis(5);
    /// Les ouvertures à chaud de chaque surface (la médiane est gardée).
    const OUVERTURES_A_CHAUD: usize = 3;
    const MO: f64 = 1024.0 * 1024.0;

    fn icone(t: u32, _: bool) -> Vec<u8> {
        vec![255; (t * t * 4) as usize]
    }

    struct Essai {
        identite: Identite,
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
                titre: "Bureau d'essai".into(),
                ligne: "Prêt".into(),
                detail: None,
            }
        }
        fn quitter(&self) {}
        fn noter(&self, ligne: String) {
            eprintln!("  journal : {ligne}");
        }
    }

    /// Les relevés d'un essai, dans l'ordre où ils sont pris.
    type Releves = Vec<(&'static str, f64)>;

    pub fn ms(d: Duration) -> f64 {
        d.as_secs_f64() * 1000.0
    }

    /// La mémoire privée du processus en ce moment, en Mo.
    fn memoire() -> f64 {
        systeme::ressources().memoire_privee as f64 / MO
    }

    /// La médiane (0 sans valeur).
    pub fn mediane(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        let n = v.len();
        let milieu = v.get(n / 2).copied().unwrap_or(0.0);
        if n % 2 == 1 {
            milieu
        } else {
            let avant = v.get(n.saturating_sub(1) / 2).copied().unwrap_or(0.0);
            (avant + milieu) / 2.0
        }
    }

    /// Relève la mémoire privée toutes les 5 ms sur un fil à part, pour en garder la pointe.
    struct Releveur {
        pointe: Arc<AtomicU64>,
        fin: Arc<AtomicBool>,
        fil: JoinHandle<()>,
    }

    impl Releveur {
        fn lancer() -> Releveur {
            let pointe = Arc::new(AtomicU64::new(0));
            let fin = Arc::new(AtomicBool::new(false));
            let (p, f) = (pointe.clone(), fin.clone());
            let fil = std::thread::spawn(move || {
                while !f.load(Ordering::Acquire) {
                    p.fetch_max(systeme::ressources().memoire_privee, Ordering::AcqRel);
                    std::thread::sleep(PAS_DU_RELEVE);
                }
            });
            Releveur { pointe, fin, fil }
        }

        /// La pointe relevée, en Mo ; le fil s'arrête.
        fn finir(self) -> f64 {
            self.fin.store(true, Ordering::Release);
            drop(self.fil.join());
            self.pointe.load(Ordering::Acquire) as f64 / MO
        }
    }

    /// Le fil des fenêtres de la bibliothèque, lancé comme le fait `Horloge`, et de quoi
    /// l'observer.
    pub struct Montage {
        pub liens: Arc<Liens>,
        demandes: Demandes,
        /// La fenêtre du volet et du petit menu, prête.
        fenetre: isize,
        /// Les images vues depuis la dernière ouverture.
        vues: Arc<Mutex<Vec<ImageVue>>>,
        fil: JoinHandle<()>,
    }

    /// Attend que `vu` soit vrai, au plus [`PLAFOND`].
    pub fn attendre(quoi: &str, vu: impl Fn() -> bool) -> Result<(), String> {
        let debut = Instant::now();
        while !vu() {
            if debut.elapsed() > PLAFOND {
                return Err(format!("{quoi} : pas vu en {} s", PLAFOND.as_secs()));
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }

    impl Montage {
        /// Lance le fil des fenêtres et attend la fenêtre du volet prête : rend aussi le temps
        /// de cette préparation (polices, fenêtre, OpenGL, images de mise en place).
        pub fn lancer() -> Result<(Montage, Duration), String> {
            let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
            let v2 = vues.clone();
            // Mode d'essai : rien n'est montré, le clavier reste où il est.
            observer(Some(Box::new(move |i| {
                if let Ok(mut v) = v2.lock() {
                    v.push(i);
                }
            })));
            garder_cachees(true);
            let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
                identite: Identite {
                    nom: "Essai".into(),
                    version: "0.0.0".into(),
                    licence: "MIT".into(),
                    description: "Mesure de la sobriété.".into(),
                    icone,
                    logo: None,
                },
            });
            let liens = Arc::new(Liens::default());
            let (demandes, reception) = canal();
            let debut = Instant::now();
            let fil = lancer_le_fil_des_fenetres(logiciel, liens.clone(), reception, Box::new(|_| {}))?;
            attendre("la fenêtre du volet prête", || {
                liens.surface_prete.load(Ordering::Acquire) != 0
                    || liens.egui_impossible.load(Ordering::Acquire)
            })?;
            if liens.egui_impossible.load(Ordering::Acquire) {
                return Err("fenêtres modernes impossibles (OpenGL ?)".into());
            }
            let preparation = debut.elapsed();
            let fenetre = liens.surface_prete.load(Ordering::Acquire);
            let m = Montage {
                liens,
                demandes,
                fenetre,
                vues,
                fil,
            };
            Ok((m, preparation))
        }

        /// Un clic sur l'icône demande la surface.
        pub fn demander(&self, surface: Surface) -> Result<(), String> {
            let e = systeme::ecran_autour(0, 0).ok_or("aucun écran")?.0;
            let icone = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
            let clic = Instant::now();
            let demande = match surface {
                Surface::Volet => Demande::Volet { icone, clic },
                Surface::Menu => Demande::Menu {
                    icone,
                    ancre: [e[2] - 68, e[3] - 28],
                    clic,
                },
            };
            self.demandes
                .send(demande)
                .map_err(|e| format!("demande non envoyée : {e}"))?;
            // Comme l'icône : la fenêtre prête est montrée tout de suite, encore invisible.
            systeme::reveiller(self.fenetre);
            Ok(())
        }

        /// Un clic sur l'icône ouvre la surface jusqu'au bout de son animation : rend les temps
        /// du clic à la première image montrée (le voile levé) et à la fin de l'animation.
        fn ouvrir(&self, surface: Surface) -> Result<(f64, f64), String> {
            if let Ok(mut v) = self.vues.lock() {
                v.clear();
            }
            self.demander(surface)?;
            let vues = || self.vues.lock().map(|v| v.clone()).unwrap_or_default();
            attendre(&format!("{surface:?} ouvert jusqu'au bout"), || {
                vues().iter().any(|i| i.surface == surface && i.finie)
            })?;
            let v = vues();
            let montree = v.iter().find(|i| !i.mise_en_place).map(|i| ms(i.depuis_clic));
            let finie = v.iter().find(|i| i.finie).map(|i| ms(i.depuis_clic));
            Ok((montree.unwrap_or(0.0), finie.unwrap_or(0.0)))
        }

        /// Ferme le volet ou le petit menu montré.
        fn fermer(&self) -> Result<(), String> {
            self.liens.fermer_la_fenetre();
            attendre("la surface fermée", || self.liens.ouvert() == Ouvert::Rien)
        }

        /// Les images complètes et les réveils de la logique par seconde, sans rien toucher.
        fn compter(&self) -> (f64, f64) {
            let (i0, r0) = (images_dessinees(), reveils_de_la_logique());
            std::thread::sleep(COMPTAGE);
            let (i1, r1) = (images_dessinees(), reveils_de_la_logique());
            let s = COMPTAGE.as_secs_f64();
            (i1.saturating_sub(i0) as f64 / s, r1.saturating_sub(r0) as f64 / s)
        }

        /// Le logiciel se ferme : la boucle des fenêtres rend la main (5 s au plus).
        pub fn finir(self) {
            drop(self.demandes.send(Demande::Quitter));
            let debut = Instant::now();
            while !self.fil.is_finished() && debut.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(10));
            }
            observer(None);
            garder_cachees(false);
        }
    }

    /// Le volet ouvert une première fois (à froid), puis laissé ouvert sans rien toucher.
    fn volet_a_froid(m: &Montage, r: &mut Releves) -> Result<(), String> {
        let (montree, finie) = m.ouvrir(Surface::Volet)?;
        r.push(("volet_froid_montre_ms", montree));
        r.push(("volet_froid_fini_ms", finie));
        std::thread::sleep(Duration::from_secs(1));
        let ouvert = Ouvert::Surface(Surface::Volet);
        let avant = m.liens.ouvert() == ouvert;
        let (images, _) = m.compter();
        let apres = m.liens.ouvert() == ouvert;
        r.push(("images_volet_ouvert_par_s", images));
        r.push(("volet_reste_ouvert", f64::from(u8::from(avant && apres))));
        r.push(("memoire_volet_ouvert_mo", memoire()));
        m.fermer()?;
        let (montree, finie) = m.ouvrir(Surface::Menu)?;
        r.push(("menu_froid_montre_ms", montree));
        r.push(("menu_froid_fini_ms", finie));
        m.fermer()
    }

    /// Les ouvertures suivantes (à chaud), volet et petit menu tour à tour : leurs médianes.
    fn ouvertures_a_chaud(m: &Montage, r: &mut Releves) -> Result<(), String> {
        let mut temps: [Vec<f64>; 4] = Default::default();
        let [volet_montre, volet_fini, menu_montre, menu_fini] = &mut temps;
        for _ in 0..OUVERTURES_A_CHAUD {
            std::thread::sleep(Duration::from_millis(300));
            let (montree, finie) = m.ouvrir(Surface::Volet)?;
            volet_montre.push(montree);
            volet_fini.push(finie);
            std::thread::sleep(Duration::from_millis(300));
            m.fermer()?;
            std::thread::sleep(Duration::from_millis(300));
            let (montree, finie) = m.ouvrir(Surface::Menu)?;
            menu_montre.push(montree);
            menu_fini.push(finie);
            std::thread::sleep(Duration::from_millis(300));
            m.fermer()?;
        }
        let [a, b, c, d] = temps;
        r.push(("volet_chaud_montre_ms", mediane(a)));
        r.push(("volet_chaud_fini_ms", mediane(b)));
        r.push(("menu_chaud_montre_ms", mediane(c)));
        r.push(("menu_chaud_fini_ms", mediane(d)));
        Ok(())
    }

    /// Les Paramètres ouverts (créés et dessinés, jamais montrés), puis fermés : la mémoire
    /// qu'ils prennent compte dans la pointe.
    fn parametres(m: &Montage, r: &mut Releves) -> Result<(), String> {
        m.demandes
            .send(Demande::Parametres(None))
            .map_err(|e| format!("demande non envoyée : {e}"))?;
        attendre("les Paramètres ouverts", || {
            m.liens.ouvert() == Ouvert::Parametres
        })?;
        std::thread::sleep(Duration::from_secs(3));
        r.push(("memoire_parametres_mo", memoire()));
        m.liens.autres.fermer(CLE_FENETRE);
        attendre("les Paramètres fermés", || m.liens.ouvert() == Ouvert::Rien)
    }

    /// Tout fermé : le repos s'installe, puis les images et les réveils sont comptés.
    fn repos(m: &Montage, r: &mut Releves) {
        std::thread::sleep(Duration::from_secs(3));
        let (images, reveils) = m.compter();
        r.push(("images_repos_par_s", images));
        r.push(("reveils_repos_par_s", reveils));
        r.push(("memoire_repos_mo", memoire()));
    }

    fn derouler() -> Result<Releves, String> {
        let releveur = Releveur::lancer();
        // Comme `Horloge` : le thème de Windows suivi.
        let _ecoute = apparence::ecouter_windows();
        let mut r = Releves::new();
        let (m, preparation) = Montage::lancer()?;
        r.push(("preparation_ms", ms(preparation)));
        std::thread::sleep(Duration::from_secs(2));
        r.push(("memoire_prete_mo", memoire()));
        let suite = volet_a_froid(&m, &mut r)
            .and_then(|()| ouvertures_a_chaud(&m, &mut r))
            .and_then(|()| parametres(&m, &mut r));
        if suite.is_ok() {
            repos(&m, &mut r);
        }
        r.push(("memoire_pointe_mo", releveur.finir()));
        m.finir();
        suite.map(|()| r)
    }

    pub fn lancer() -> ExitCode {
        dire(derouler())
    }

    /// Écrit les relevés d'un essai, sur la seule ligne que lit le chef.
    pub fn dire<C: std::fmt::Display>(releves: Result<Vec<(C, f64)>, String>) -> ExitCode {
        match releves {
            Ok(r) => {
                let ligne: Vec<String> = r.iter().map(|(c, v)| format!("{c}={v:.2}")).collect();
                println!("SOBRIETE {}", ligne.join(" "));
                ExitCode::SUCCESS
            }
            Err(e) => {
                println!("SOBRIETE echec={e}");
                ExitCode::FAILURE
            }
        }
    }
}

/// Le chef : lance les essais, versions alternées, puis écrit les médianes.
mod chef {
    use std::io::Read;
    use std::path::PathBuf;
    use std::process::{Command, ExitCode, Stdio};
    use std::time::{Duration, Instant};

    /// Le plus long que dure un essai (il en prend une minute environ).
    const PLAFOND_D_UN_ESSAI: Duration = Duration::from_secs(180);
    /// La marge de mesure, au moins : 5 % de la médiane de la référence.
    const MARGE_RELATIVE: f64 = 0.05;

    struct Version {
        nom: String,
        chemin: PathBuf,
        /// Ce que l'essai reçoit : `--un-essai`, ou `--un-fondu <réglage>`.
        arguments: Vec<&'static str>,
    }

    /// Les deux réglages du fondu, par ce programme-ci.
    fn les_deux_fondus() -> Result<Vec<Version>, String> {
        let chemin = std::env::current_exe().map_err(|e| e.to_string())?;
        Ok(crate::fondu::REGLAGES
            .map(|r| Version {
                nom: r.into(),
                chemin: chemin.clone(),
                arguments: vec!["--un-fondu", r],
            })
            .into())
    }

    /// Les relevés d'un essai : (clé, valeur), dans l'ordre de l'essai.
    type Releve = Vec<(String, f64)>;

    /// `--essais N` (5 par défaut), puis `nom=chemin` pour chaque version, ou `--fondu` pour les
    /// deux réglages du fondu ; sans version, ce programme-ci.
    fn lire_arguments() -> Result<(usize, Vec<Version>), String> {
        let mut essais = 5;
        let mut versions = Vec::new();
        let mut args = std::env::args().skip(1);
        while let Some(a) = args.next() {
            if a == "--essais" {
                let n = args.next().ok_or("--essais sans nombre")?;
                essais = n.parse().map_err(|e| format!("--essais {n} : {e}"))?;
            } else if a == "--fondu" {
                versions = les_deux_fondus()?;
            } else if let Some((nom, chemin)) = a.split_once('=') {
                versions.push(Version {
                    nom: nom.into(),
                    chemin: chemin.into(),
                    arguments: vec!["--un-essai"],
                });
            } else {
                return Err(format!("argument inconnu : {a}"));
            }
        }
        if versions.is_empty() {
            let chemin = std::env::current_exe().map_err(|e| e.to_string())?;
            versions.push(Version {
                nom: "cette-version".into(),
                chemin,
                arguments: vec!["--un-essai"],
            });
        }
        Ok((essais, versions))
    }

    /// Lit la ligne `SOBRIETE …` d'un essai.
    fn lire_la_ligne(sortie: &str) -> Result<Releve, String> {
        let ligne = sortie
            .lines()
            .find_map(|l| l.strip_prefix("SOBRIETE "))
            .ok_or_else(|| format!("aucune ligne SOBRIETE ; sortie : {sortie}"))?;
        if let Some(e) = ligne.strip_prefix("echec=") {
            return Err(e.into());
        }
        ligne
            .split_whitespace()
            .map(|cv| {
                let (c, v) = cv
                    .split_once('=')
                    .ok_or_else(|| format!("relevé illisible : {cv}"))?;
                let v: f64 = v.parse().map_err(|e| format!("{cv} : {e}"))?;
                Ok((c.to_string(), v))
            })
            .collect()
    }

    /// Un essai dans un processus neuf ; arrêté (par sa poignée) s'il dépasse le plafond.
    fn un_essai(v: &Version) -> Result<Releve, String> {
        let mut enfant = Command::new(&v.chemin)
            .args(&v.arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("{} : {e}", v.chemin.display()))?;
        let debut = Instant::now();
        loop {
            match enfant.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if debut.elapsed() > PLAFOND_D_UN_ESSAI => {
                    drop(enfant.kill());
                    drop(enfant.wait());
                    return Err("essai trop long, arrêté".into());
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                Err(e) => return Err(e.to_string()),
            }
        }
        let mut sortie = String::new();
        if let Some(mut s) = enfant.stdout.take() {
            s.read_to_string(&mut sortie).map_err(|e| e.to_string())?;
        }
        lire_la_ligne(&sortie)
    }

    /// Médiane, plus petite et plus grande valeur.
    fn mediane_min_max(mut v: Vec<f64>) -> Option<(f64, f64, f64)> {
        v.sort_by(f64::total_cmp);
        let n = v.len();
        let (min, max) = (*v.first()?, *v.last()?);
        let mediane = if n % 2 == 1 {
            *v.get(n / 2)?
        } else {
            (*v.get(n / 2 - 1)? + *v.get(n / 2)?) / 2.0
        };
        Some((mediane, min, max))
    }

    /// Le plancher de la marge de mesure, selon l'unité ; `None` : pas de budget (un oui/non).
    /// Tout fermé, aucune marge : une seule image ou un seul réveil au repos est un défaut
    /// (C-125, C-128), quoi que fasse l'ancienne version.
    fn plancher(cle: &str) -> Option<f64> {
        if cle.ends_with("_repos_par_s") {
            Some(0.0)
        } else if cle.ends_with("_ms") {
            Some(2.0)
        } else if cle.ends_with("_mo") {
            Some(1.0)
        } else if cle.ends_with("_par_s") {
            Some(0.2)
        } else {
            None
        }
    }

    /// Les valeurs d'une clé dans tous les essais d'une version.
    fn valeurs(releves: &[Releve], cle: &str) -> Vec<f64> {
        releves
            .iter()
            .filter_map(|r| r.iter().find(|(c, _)| c == cle).map(|(_, v)| *v))
            .collect()
    }

    /// Le budget : la première version n'est pas pire que la seconde, à la marge de mesure
    /// près (la dispersion de la seconde, au moins 5 % de sa médiane et le plancher de l'unité).
    fn verdict(cle: &str, nouvelle: &[Releve], reference: &[Releve]) -> String {
        let Some(plancher) = plancher(cle) else {
            return "—".into();
        };
        let (Some((n, _, _)), Some((r, rmin, rmax))) = (
            mediane_min_max(valeurs(nouvelle, cle)),
            mediane_min_max(valeurs(reference, cle)),
        ) else {
            return "—".into();
        };
        let marge = if cle.ends_with("_repos_par_s") {
            0.0
        } else {
            (rmax - rmin).max(r * MARGE_RELATIVE).max(plancher)
        };
        let limite = r + marge;
        if n <= limite {
            format!("tenu (≤ {limite:.1})")
        } else {
            format!("DÉPASSÉ (> {limite:.1})")
        }
    }

    /// Le tableau des médianes (et du plus petit au plus grand), en Markdown.
    /// Les deux réglages du fondu se comparent à l'œil : aucun budget entre eux, et deux décimales
    /// (un échange des tampons dure parfois moins d'un dixième de milliseconde).
    fn resumer(versions: &[Version], releves: &[Vec<Releve>], fondu: bool) {
        let d = if fondu { 2 } else { 1 };
        let Some(cles) = releves.iter().flatten().next() else {
            println!("Aucun essai réussi.");
            return;
        };
        let noms: Vec<&str> = versions.iter().map(|v| v.nom.as_str()).collect();
        let deux = match releves {
            [a, b] if !fondu => Some((a, b)),
            _ => None,
        };
        let budget = if deux.is_some() { " | budget" } else { "" };
        println!("\n| mesure | {}{budget} |", noms.join(" | "));
        println!(
            "|---|{}{}",
            "---|".repeat(noms.len()),
            if deux.is_some() { "---|" } else { "" }
        );
        for (cle, _) in cles {
            let colonnes: Vec<String> = releves
                .iter()
                .map(|r| match mediane_min_max(valeurs(r, cle)) {
                    Some((m, min, max)) => format!("{m:.d$} ({min:.d$}–{max:.d$})"),
                    None => "—".into(),
                })
                .collect();
            let fin = deux.map_or(String::new(), |(a, b)| format!(" | {}", verdict(cle, a, b)));
            println!("| {cle} | {}{fin} |", colonnes.join(" | "));
        }
    }

    pub fn lancer() -> ExitCode {
        let (essais, versions) = match lire_arguments() {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        };
        let fondu = std::env::args().any(|a| a == "--fondu");
        let quoi = if fondu { "du fondu" } else { "de sobriété" };
        println!("Mesure {quoi} : {essais} essais par version, versions alternées.");
        for v in &versions {
            let r = un_essai(v).map(|_| "fait");
            println!("échauffement {} : {r:?} (pas compté)", v.nom);
        }
        let mut releves: Vec<Vec<Releve>> = versions.iter().map(|_| Vec::new()).collect();
        let mut echecs = 0;
        for i in 0..essais {
            // L'ordre tourne : aucune version ne passe toujours la première.
            for k in 0..versions.len() {
                let j = (k + i) % versions.len();
                let (Some(v), Some(dans)) = (versions.get(j), releves.get_mut(j)) else {
                    continue;
                };
                match un_essai(v) {
                    Ok(r) => {
                        let texte: Vec<String> = r.iter().map(|(c, x)| format!("{c}={x:.1}")).collect();
                        println!("essai {} {} : {}", i + 1, v.nom, texte.join(" "));
                        dans.push(r);
                    }
                    Err(e) => {
                        echecs += 1;
                        println!("essai {} {} : ÉCHEC {e}", i + 1, v.nom);
                    }
                }
            }
        }
        resumer(&versions, &releves, fondu);
        if echecs == 0 {
            ExitCode::SUCCESS
        } else {
            println!("{echecs} essai(s) en échec.");
            ExitCode::FAILURE
        }
    }
}
