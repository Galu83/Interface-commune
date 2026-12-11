//! Ce que partagent `tests/fuite_autres_fenetres.rs`, `tests/fuite_autres_fenetres_endurance.rs`
//! (C-131), `tests/boucle_relancee.rs` (C-135) et `tests/fenetre_loin_d_un_point.rs` (C-124) : les ouvertures-fermetures sans cesse d'une fenêtre vide et des Paramètres, avec la
//! mémoire privée relevée, dans la boucle des fenêtres de la bibliothèque (le montage voilé
//! `tests/fenetre_voilee`).
//!
//! Rien n'est vu : la fenêtre principale est voilée (`volet::observer`) et les autres fenêtres
//! sont créées et dessinées mais jamais montrées (`autres_fenetres::garder_cachees`).

#![allow(unsafe_code, reason = "retrouver une fenêtre par son titre, cliquer sa croix")]
#![allow(clippy::print_stderr, reason = "l'essai écrit ce qu'il mesure")]
#![allow(
    dead_code,
    reason = "partagé par plusieurs essais : chacun n'en prend qu'une partie"
)]

#[path = "../fenetre_voilee/mod.rs"]
mod fenetre_voilee;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::time::Duration;

use fenetre_voilee::Montage;
use interface_commune::autres_fenetres::{AutresFenetres, Cadre, Contenu, Ouverture, garder_cachees};
use interface_commune::fenetres::Demande;
use interface_commune::parametres::CLE_FENETRE;
use interface_commune::systeme;

/// Le titre des Paramètres du logiciel du montage.
const PARAMETRES: &str = "Paramètres de Essai";

/// Ce qu'une fenêtre vide rend à l'essai : ses images et sa fenêtre de Windows.
#[derive(Clone, Default)]
struct Suivi {
    images: Arc<AtomicU32>,
    hwnd: Arc<AtomicIsize>,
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

/// La fenêtre vide : sans focus ni bouton dans la barre des tâches.
pub fn ouverture_vide() -> Ouverture {
    Ouverture::new("Fenêtre vide", [320.0, 160.0])
        .sans_focus()
        .hors_barre_des_taches()
}

/// La pente (moindres carrés) de `y` selon `x`.
fn pente(points: &[(f64, f64)]) -> f64 {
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

/// La fenêtre de Windows de ce titre (cachée ou non), s'il y en a une **dans ce programme** : le
/// même essai, lancé ailleurs au même moment (une autre copie de travail), en a du même titre.
pub fn fenetre_de_titre(titre: &str) -> Option<isize> {
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};
    use windows::core::{HSTRING, PCWSTR};
    let titre = HSTRING::from(titre);
    let mut apres = None;
    loop {
        // SAFETY: simple question à Windows ; le titre vit pendant l'appel.
        let h = unsafe { FindWindowExW(None, apres, PCWSTR::null(), &titre) }.ok()?;
        let mut programme = 0;
        // SAFETY: simple question à Windows ; `programme` est local.
        unsafe { GetWindowThreadProcessId(h, Some(&mut programme)) };
        if programme == std::process::id() {
            return Some(h.0 as isize);
        }
        apres = Some(h);
    }
}

/// Un clic sur la croix de cette fenêtre.
pub fn cliquer_la_croix(h: isize) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    // SAFETY: un message sans pointeur, posté à une fenêtre de l'essai.
    drop(unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) });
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
    fn de(fenetres: BTreeSet<isize>, releves: Vec<(f64, f64)>) -> Serie {
        Serie {
            fenetres,
            par_ouverture: pente(&releves),
            releves,
        }
    }

    /// Écrit ce que la série a donné (vu avec `--nocapture`).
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
pub struct Boucle(Montage);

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
        garder_cachees(true);
        let montage = Montage::lancer_avec(supervisee, |_| {});
        std::thread::sleep(Duration::from_millis(300));
        Boucle(montage)
    }

    pub fn autres(&self) -> &AutresFenetres {
        &self.0.liens.autres
    }

    /// Attend que `vu` soit vrai, au plus `fenetre_voilee::PLAFOND` ; sinon l'essai échoue en
    /// disant quoi, avec le journal.
    pub fn attendre(&self, quoi: &str, vu: impl Fn() -> bool) {
        self.0.attendre(quoi, vu);
    }

    /// Le nombre de lignes du journal qui contiennent `texte`.
    pub fn lignes(&self, texte: &str) -> usize {
        self.0.lignes(texte)
    }

    /// Ouvre la fenêtre vide de cette clé, attend quatre images (cachées) ; rend sa fenêtre de
    /// Windows.
    pub fn ouvrir_vide(&self, cle: &str, ouverture: Ouverture) -> isize {
        let suivi = Suivi::default();
        self.autres().ouvrir(cle, ouverture, Vide(suivi.clone()));
        self.attendre(&format!("« {cle} » dessinée"), || {
            suivi.images.load(Ordering::Acquire) >= 4
        });
        suivi.hwnd.load(Ordering::Acquire)
    }

    pub fn fermer(&self, cle: &str) {
        self.autres().fermer(cle);
        self.attendre(&format!("« {cle} » fermée"), || {
            !self.autres().cles().iter().any(|c| c == cle)
        });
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
        Serie::de(fenetres, releves)
    }

    /// Les Paramètres ouverts puis fermés `mise_en_route + mesurees` fois de suite, par le
    /// chemin du double-clic sur l'icône.
    pub fn serie_parametres(&self, mise_en_route: u32, mesurees: u32) -> Serie {
        let mut fenetres = BTreeSet::new();
        let mut releves = Vec::new();
        for i in 0..mise_en_route + mesurees {
            if i >= mise_en_route {
                releves.push((f64::from(i - mise_en_route), memoire()));
            }
            let envoi = self.0.demandes.send(Demande::Parametres(None));
            assert!(envoi.is_ok(), "Paramètres {i} : demande non envoyée");
            systeme::reveiller(self.0.liens.surface_prete.load(Ordering::Acquire));
            self.attendre(&format!("Paramètres {i} ouverts"), || {
                self.autres().ouverte(CLE_FENETRE)
            });
            self.attendre(&format!("fenêtre « {PARAMETRES} », {i}"), || {
                fenetre_de_titre(PARAMETRES).is_some()
            });
            std::thread::sleep(Duration::from_millis(200));
            if i >= mise_en_route
                && let Some(h) = fenetre_de_titre(PARAMETRES)
            {
                fenetres.insert(h);
            }
            self.fermer(CLE_FENETRE);
        }
        releves.push((f64::from(mesurees), memoire()));
        Serie::de(fenetres, releves)
    }

    /// Quitte la boucle, rend le mode normal et le journal.
    pub fn quitter(self) -> Vec<String> {
        let journal = self.0.finir();
        garder_cachees(false);
        journal
    }
}
