//! Ce que partagent `tests/fuite_autres_fenetres.rs` et `tests/fuite_autres_fenetres_endurance.rs`
//! (C-131) : la boucle des fenêtres de la bibliothèque, voilée, et les ouvertures-fermetures
//! sans cesse d'une fenêtre vide et des Paramètres, avec la mémoire privée relevée.
//!
//! Rien n'est vu : la fenêtre principale est voilée (`volet::observer`) et les autres fenêtres
//! sont créées et dessinées mais jamais montrées (`autres_fenetres::garder_cachees`).

#![allow(
    clippy::expect_used,
    reason = "sans polices ou sans boucle, l'essai doit s'arrêter, aussi hors du `#[test]`"
)]
#![allow(
    dead_code,
    reason = "partagé par plusieurs essais : chacun n'en prend qu'une partie"
)]
#![allow(unsafe_code, reason = "FindWindowW, pour retrouver une fenêtre par son titre")]

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::{
    AutresFenetres, Cadre, Contenu, GARAGE_MAX, Ouverture, garder_cachees,
};
use interface_commune::fenetres::{Demande, Demandes, Liens, canal};
use interface_commune::horloge::lancer_le_fil_des_fenetres;
use interface_commune::parametres::CLE_FENETRE;
use interface_commune::volet::{observer, veiller};
use interface_commune::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, polices, systeme};

/// Le plus long qu'on attend un signe (fenêtre dessinée, fermée).
pub const PLAFOND: Duration = Duration::from_secs(10);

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

/// Ce qu'une fenêtre vide rend à l'essai : ses images et sa fenêtre de Windows.
#[derive(Clone, Default)]
pub struct Suivi {
    pub images: Arc<AtomicU32>,
    pub hwnd: Arc<AtomicIsize>,
}

struct Vide(Suivi);

impl Contenu for Vide {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        self.0.images.fetch_add(1, Ordering::AcqRel);
        if let Some(h) = cadre.hwnd {
            self.0.hwnd.store(h, Ordering::Release);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Une fenêtre vide.");
        });
    }
}

pub fn attendre(vu: impl Fn() -> bool) -> bool {
    let debut = Instant::now();
    while !vu() {
        if debut.elapsed() >= PLAFOND {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// La pente (moindres carrés) de `y` selon `x`.
pub fn pente(points: &[(f64, f64)]) -> f64 {
    let n = points.len() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let mx = points.iter().map(|p| p.0).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1).sum::<f64>() / n;
    let num: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let den: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    if den == 0.0 { 0.0 } else { num / den }
}

/// La fenêtre de Windows de ce titre (cachée ou non), s'il y en a une.
pub fn fenetre_de_titre(titre: &str) -> Option<isize> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    use windows::core::{HSTRING, PCWSTR};
    // SAFETY: simple question à Windows ; le titre vit pendant l'appel.
    let h = unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(titre)) }.ok()?;
    Some(h.0 as isize)
}

/// Un clic sur la croix de cette fenêtre.
pub fn cliquer_la_croix(h: isize) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    // SAFETY: un message sans pointeur, posté à une fenêtre de l'essai.
    let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

fn memoire() -> f64 {
    systeme::ressources().memoire_privee as f64
}

/// Ce qu'une série d'ouvertures a donné.
#[derive(Debug)]
pub struct Serie {
    /// Les fenêtres de Windows vues pendant les ouvertures mesurées.
    pub fenetres: BTreeSet<isize>,
    /// La pente de la mémoire privée sur les ouvertures mesurées (octets par ouverture).
    pub par_ouverture: f64,
    /// Les relevés (ouverture, octets).
    pub releves: Vec<(f64, f64)>,
}

impl Serie {
    pub fn ecrire(&self, nom: &str, mesurees: u32) {
        let (premier, dernier) = (
            self.releves.first().map_or(0.0, |p| p.1),
            self.releves.last().map_or(0.0, |p| p.1),
        );
        eprintln!(
            "{nom} : {mesurees} ouvertures mesurées, {} fenêtre(s) de Windows, mémoire privée {:+.1} Ko par ouverture ({} → {} Ko)",
            self.fenetres.len(),
            self.par_ouverture / 1024.0,
            premier as u64 / 1024,
            dernier as u64 / 1024
        );
    }
}

/// La boucle des fenêtres de la bibliothèque, voilée, sur son fil.
pub struct Boucle {
    pub liens: Arc<Liens>,
    pub demandes: Demandes,
    journal: Arc<Mutex<Vec<String>>>,
    fin: mpsc::Receiver<()>,
    fil: Option<std::thread::JoinHandle<Result<(), String>>>,
    pub titre_des_parametres: String,
}

impl Boucle {
    /// La fenêtre principale seule, sans filet : une panique l'arrête.
    pub fn lancer() -> Boucle {
        Boucle::avec(false)
    }

    /// Le fil des fenêtres entier, comme dans un logiciel : perdue, la boucle est relancée.
    pub fn lancer_supervisee() -> Boucle {
        Boucle::avec(true)
    }

    fn avec(supervisee: bool) -> Boucle {
        observer(Some(Box::new(|_| {})));
        garder_cachees(true);
        let journal = Arc::new(Mutex::new(Vec::<String>::new()));
        let liens = Arc::new(Liens::default());
        let (demandes, reception) = canal();
        let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
            identite: Identite {
                nom: "Essai".into(),
                version: "0.0.0".into(),
                licence: "MIT".into(),
                description: "Ouvertures sans fuite.".into(),
                icone,
                logo: None,
            },
            journal: journal.clone(),
        });
        let titre_des_parametres = format!("Paramètres de {}", logiciel.identite().nom);
        let polices = polices::polices().expect("polices");
        let (fini, fin) = mpsc::channel();
        let (l2, li2) = (logiciel, liens.clone());
        let fil = std::thread::spawn(move || {
            let r = if supervisee {
                lancer_le_fil_des_fenetres(l2, li2, reception, Box::new(|_| {}))
                    .and_then(|f| f.join().map_err(|_| "le fil des fenêtres a paniqué".into()))
            } else {
                veiller(l2, li2, polices, &reception, None)
                    .map(|_| ())
                    .map_err(|e| e.0)
            };
            let _ = fini.send(());
            r
        });
        assert!(
            attendre(|| liens.surface_prete.load(Ordering::Acquire) != 0),
            "la fenêtre du volet n'est pas prête"
        );
        std::thread::sleep(Duration::from_millis(300));
        Boucle {
            liens,
            demandes,
            journal,
            fin,
            fil: Some(fil),
            titre_des_parametres,
        }
    }

    pub fn autres(&self) -> &AutresFenetres {
        &self.liens.autres
    }

    pub fn journal(&self) -> Vec<String> {
        self.journal.lock().map(|j| j.clone()).unwrap_or_default()
    }

    /// Ouvre la fenêtre vide de cette clé, attend quatre images (cachées) ; rend sa fenêtre de
    /// Windows.
    pub fn ouvrir_vide(&self, cle: &str, ouverture: Ouverture) -> isize {
        let suivi = Suivi::default();
        self.autres().ouvrir(cle, ouverture, Vide(suivi.clone()));
        assert!(
            attendre(|| suivi.images.load(Ordering::Acquire) >= 4),
            "« {cle} » n'est pas dessinée ; journal : {:?}",
            self.journal()
        );
        suivi.hwnd.load(Ordering::Acquire)
    }

    pub fn fermer(&self, cle: &str) {
        self.autres().fermer(cle);
        assert!(
            attendre(|| !self.autres().cles().iter().any(|c| c == cle)),
            "« {cle} » ne se ferme pas"
        );
        std::thread::sleep(Duration::from_millis(150));
    }

    /// La fenêtre vide ouverte puis fermée `mise_en_route + mesurees` fois de suite.
    pub fn serie_vide(&self, mise_en_route: u32, mesurees: u32) -> Serie {
        let mut fenetres = BTreeSet::new();
        let mut releves = Vec::new();
        for i in 0..mise_en_route + mesurees {
            if i >= mise_en_route && (i - mise_en_route).is_multiple_of(5) {
                releves.push((f64::from(i - mise_en_route), memoire()));
            }
            let h = self.ouvrir_vide("vide", ouverture_vide());
            if i >= mise_en_route {
                fenetres.insert(h);
            }
            self.fermer("vide");
        }
        releves.push((f64::from(mesurees), memoire()));
        Serie {
            fenetres,
            par_ouverture: pente(&releves),
            releves,
        }
    }

    /// Les Paramètres ouverts puis fermés `mise_en_route + mesurees` fois de suite, par le
    /// chemin du double-clic sur l'icône.
    pub fn serie_parametres(&self, mise_en_route: u32, mesurees: u32) -> Serie {
        let mut fenetres = BTreeSet::new();
        let mut releves = Vec::new();
        let titre = self.titre_des_parametres.clone();
        for i in 0..mise_en_route + mesurees {
            if i >= mise_en_route {
                releves.push((f64::from(i - mise_en_route), memoire()));
            }
            self.demandes
                .send(Demande::Parametres(None))
                .expect("demande envoyée");
            systeme::reveiller(self.liens.surface_prete.load(Ordering::Acquire));
            assert!(
                attendre(|| self.autres().ouverte(CLE_FENETRE)),
                "Paramètres {i} : pas ouverts ; journal : {:?}",
                self.journal()
            );
            assert!(
                attendre(|| fenetre_de_titre(&titre).is_some()),
                "Paramètres {i} : pas de fenêtre « {titre} »"
            );
            std::thread::sleep(Duration::from_millis(200));
            if i >= mise_en_route
                && let Some(h) = fenetre_de_titre(&titre)
            {
                fenetres.insert(h);
            }
            self.fermer(CLE_FENETRE);
        }
        releves.push((f64::from(mesurees), memoire()));
        Serie {
            fenetres,
            par_ouverture: pente(&releves),
            releves,
        }
    }

    /// Quitte la boucle et rend le mode normal.
    pub fn quitter(mut self) {
        let _ = self.demandes.send(Demande::Quitter);
        let _ = self.fin.recv_timeout(PLAFOND);
        garder_cachees(false);
        observer(None);
        if let Some(f) = self.fil.take() {
            drop(f);
        }
    }
}

/// La fenêtre vide : sans focus ni bouton dans la barre des tâches.
pub fn ouverture_vide() -> Ouverture {
    Ouverture::new("Fenêtre vide", [320.0, 160.0])
        .sans_focus()
        .hors_barre_des_taches()
}

/// Le nombre de fenêtres gardées au plus.
pub const GARDEES_MAX: usize = GARAGE_MAX;
