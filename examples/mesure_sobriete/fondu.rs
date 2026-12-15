//! Le rythme des fondus du volet et du petit menu (83 ms, une image toutes les
//! `theme::IMAGE_DE_FONDU`), ouverture et fermeture, relevé à chaque échange des tampons
//! (`SwapBuffers`) : combien d'images montrées, l'écart entre elles, la durée du fondu, le temps
//! passé dans l'échange. La question : la synchronisation verticale, coupée par
//! `volet::options`, l'est-elle pour de bon, et que coûterait-elle ?
//!
//! `mesure_sobriete --fondu [--essais N]` compare deux réglages du **même** programme :
//! - `livre` : la bibliothèque telle quelle ;
//! - `synchro` : le témoin remet la synchronisation verticale (`wglSwapIntervalEXT(1)`) juste
//!   avant l'échange ; rien d'autre ne change.
//!
//! Le relevé ne touche pas au code livré : eframe entoure l'échange des tampons d'une portée
//! `profiling` nommée `swap_buffers` ; les essais compilent `profiling` avec `tracing`, et
//! [`Temoin`] écoute cette seule portée, sur le fil des fenêtres, contexte OpenGL courant.
//!
//! **Le volet et le petit menu s'affichent pour de vrai** et « Effets d'animation » de Windows est
//! remis : seulement sur la machine jetable de GitHub (`GITHUB_ACTIONS`), jamais ailleurs.

#![allow(
    unsafe_code,
    reason = "le réglage de l'échange et l'état de la fenêtre se lisent par Windows"
)]

use std::process::ExitCode;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use interface_commune::fenetres::Ouvert;
use interface_commune::systeme;
use interface_commune::theme::Surface;
use interface_commune::volet::observer;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, VREFRESH, WindowFromDC};
use windows::Win32::Graphics::OpenGL::{wglGetCurrentDC, wglGetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::{
    GetLayeredWindowAttributes, IsWindowVisible, SPI_SETCLIENTAREAANIMATION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::s;

use super::essai::{Montage, attendre, dire, mediane, ms};

/// Les deux réglages comparés, par leur argument.
pub const REGLAGES: [&str; 2] = ["livre", "synchro"];
/// La portée d'eframe autour de l'échange des tampons.
const PORTEE: &str = "swap_buffers";
/// Les ouvertures comptées de chaque surface, par essai (une de plus, à froid, ne compte pas).
const TOURS: usize = 6;
/// Le temps laissé à un fondu (83 ms) et aux images de la garde du volet (250 ms).
const FONDU_PASSE: Duration = Duration::from_millis(500);

/// Un échange des tampons, et l'état de la fenêtre au moment où il commence.
#[derive(Debug, Clone, Copy)]
struct Echange {
    debut: Instant,
    fin: Instant,
    /// Visible pour Windows et sans voile.
    montree: bool,
    opacite: u8,
    /// Le réglage lu dans le pilote : 0, sans attente ; 1, un rafraîchissement ; `None`, illisible.
    intervalle: Option<i32>,
}

/// Les échanges depuis le dernier [`vider`].
static ECHANGES: Mutex<Vec<Echange>> = Mutex::new(Vec::new());

fn vider() {
    ECHANGES.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

fn vus() -> Vec<Echange> {
    ECHANGES.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Écoute la portée [`PORTEE`], rien d'autre.
struct Temoin {
    /// Remettre la synchronisation verticale.
    synchro: bool,
    en_cours: Mutex<Option<Echange>>,
}

impl Subscriber for Temoin {
    fn enabled(&self, m: &Metadata<'_>) -> bool {
        m.is_span() && m.name() == PORTEE
    }
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, _: &Event<'_>) {}
    fn enter(&self, _: &Id) {
        let (montree, opacite) = etat_de_la_fenetre();
        let intervalle = intervalle(self.synchro);
        let debut = Instant::now();
        *self.en_cours.lock().unwrap_or_else(PoisonError::into_inner) = Some(Echange {
            debut,
            fin: debut,
            montree,
            opacite,
            intervalle,
        });
    }
    fn exit(&self, _: &Id) {
        let fin = Instant::now();
        let e = self
            .en_cours
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(e) = e {
            ECHANGES
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(Echange { fin, ..e });
        }
    }
}

/// La fenêtre qui va être échangée : montrée (visible, sans voile) ou non, et son opacité.
fn etat_de_la_fenetre() -> (bool, u8) {
    let mut voile = 1u32;
    let mut opacite = 0u8;
    // SAFETY: simples lectures, sur le fil de la fenêtre, dans des variables locales de la taille
    // annoncée ; une poignée nulle est refusée sans effet.
    unsafe {
        let h = WindowFromDC(wglGetCurrentDC());
        let lu = DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED,
            (&raw mut voile).cast(),
            size_of_val(&voile) as u32,
        )
        .is_ok();
        let opacite_lue = GetLayeredWindowAttributes(h, None, Some(&raw mut opacite), None).is_ok();
        let montree = IsWindowVisible(h).as_bool() && lu && voile == 0 && opacite_lue;
        (montree, opacite)
    }
}

/// Le réglage de synchronisation de la fenêtre courante, lu dans le pilote ; `synchro` : d'abord
/// remis à 1.
fn intervalle(synchro: bool) -> Option<i32> {
    type Lire = unsafe extern "system" fn() -> i32;
    type Regler = unsafe extern "system" fn(i32) -> i32;
    // SAFETY: appelé contexte OpenGL courant ; les deux fonctions ont la forme donnée par
    // l'extension WGL_EXT_swap_control.
    unsafe {
        let lire = std::mem::transmute::<unsafe extern "system" fn() -> isize, Lire>(wglGetProcAddress(s!(
            "wglGetSwapIntervalEXT"
        ))?);
        if synchro && lire() != 1 {
            let regler = std::mem::transmute::<unsafe extern "system" fn() -> isize, Regler>(
                wglGetProcAddress(s!("wglSwapIntervalEXT"))?,
            );
            if regler(1) == 0 {
                return None;
            }
        }
        Some(lire())
    }
}

/// Remet « Effets d'animation » pour la session : coupé sur un serveur Windows, le volet
/// s'ouvrirait sans fondu, et il n'y aurait rien à mesurer.
fn remettre_les_effets() -> Result<(), String> {
    eprintln!(
        "  effets d'animation de Windows à l'arrivée : {}",
        systeme::effets_d_animation()
    );
    // SAFETY: ce réglage prend sa valeur (vrai) à la place du pointeur, jamais déréférencé.
    unsafe {
        SystemParametersInfoW(
            SPI_SETCLIENTAREAANIMATION,
            0,
            Some(std::ptr::without_provenance_mut(1)),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| format!("effets d'animation : {e}"))?;
    if systeme::effets_d_animation() {
        Ok(())
    } else {
        Err("effets d'animation toujours coupés : aucun fondu à mesurer".into())
    }
}

/// Le rafraîchissement que Windows annonce pour l'écran (images par seconde).
fn rafraichissement() -> f64 {
    // SAFETY: le contexte de l'écran est rendu aussitôt lu.
    unsafe {
        let dc = GetDC(None);
        let hz = GetDeviceCaps(Some(dc), VREFRESH);
        ReleaseDC(None, dc);
        f64::from(hz)
    }
}

/// Un fondu joué : chaque temps en millisecondes.
struct Fondu {
    /// Les images montrées.
    images: usize,
    /// De la fin d'un échange à la fin du suivant.
    ecarts: Vec<f64>,
    /// De la première image présentée à la dernière (à la fermeture : à celle qui cache).
    duree: f64,
    /// Dans `SwapBuffers`.
    echanges: Vec<f64>,
    /// Le déroulé, pour le journal : instant, opacité, temps d'échange.
    recit: String,
}

impl Fondu {
    fn de(echanges: &[Echange]) -> Result<Fondu, String> {
        let (Some(premier), Some(dernier)) = (echanges.first(), echanges.last()) else {
            return Err("aucune image".into());
        };
        let recit: Vec<String> = echanges
            .iter()
            .map(|e| {
                format!(
                    "+{:.1} ms opacité {}{} ({:.2} ms)",
                    ms(e.fin.saturating_duration_since(premier.fin)),
                    e.opacite,
                    if e.montree { "" } else { ", cachée" },
                    ms(e.fin.saturating_duration_since(e.debut))
                )
            })
            .collect();
        Ok(Fondu {
            images: echanges.iter().filter(|e| e.montree).count(),
            ecarts: echanges
                .array_windows()
                .map(|[avant, apres]| ms(apres.fin.saturating_duration_since(avant.fin)))
                .collect(),
            duree: ms(dernier.fin.saturating_duration_since(premier.fin)),
            echanges: echanges
                .iter()
                .map(|e| ms(e.fin.saturating_duration_since(e.debut)))
                .collect(),
            recit: recit.join(" ; "),
        })
    }

    /// De la première image montrée à la première opaque.
    fn ouverture(vus: &[Echange]) -> Result<Fondu, String> {
        let debut = vus.iter().position(|e| e.montree);
        let fin = vus.iter().position(|e| e.montree && e.opacite == 255);
        match (debut, fin) {
            (Some(d), Some(f)) if d < f => Fondu::de(vus.get(d..=f).unwrap_or_default()),
            _ => Err(format!("ouverture sans fondu : {vus:?}")),
        }
    }

    /// De la première image après la demande de fermer à celle qui cache la fenêtre.
    fn fermeture(vus: &[Echange]) -> Result<Fondu, String> {
        match vus.iter().position(|e| !e.montree) {
            Some(f) if f > 0 => Fondu::de(vus.get(..=f).unwrap_or_default()),
            _ => Err(format!("fermeture sans fondu : {vus:?}")),
        }
    }
}

/// Une ouverture puis une fermeture : leurs deux fondus, et le réglage lu à chaque échange.
fn un_tour(m: &Montage, surface: Surface) -> Result<([Fondu; 2], Vec<Option<i32>>), String> {
    vider();
    m.demander(surface)?;
    std::thread::sleep(FONDU_PASSE);
    attendre(&format!("{surface:?} opaque"), || {
        vus().iter().any(|e| e.montree && e.opacite == 255)
    })?;
    if m.liens.ouvert() != Ouvert::Surface(surface) {
        return Err(format!("{surface:?} refermé tout seul"));
    }
    let ouvert = vus();
    vider();
    m.liens.fermer_la_fenetre();
    std::thread::sleep(FONDU_PASSE);
    attendre(&format!("{surface:?} fermé"), || {
        m.liens.ouvert() == Ouvert::Rien && vus().iter().any(|e| !e.montree)
    })?;
    let ferme = vus();
    let reglages = ouvert.iter().chain(&ferme).map(|e| e.intervalle).collect();
    Ok(([Fondu::ouverture(&ouvert)?, Fondu::fermeture(&ferme)?], reglages))
}

/// Les relevés d'un genre de fondu (`volet_ouverture`…).
fn relever(genre: &str, fondus: &[Fondu], r: &mut Vec<(String, f64)>) {
    let pire = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    let tous = |f: fn(&Fondu) -> &Vec<f64>| fondus.iter().flat_map(f).copied().collect::<Vec<f64>>();
    let (ecarts, echanges) = (tous(|f| &f.ecarts), tous(|f| &f.echanges));
    let mut ajouter = |quoi: &str, v: f64| r.push((format!("{genre}_{quoi}"), v));
    ajouter(
        "images",
        mediane(fondus.iter().map(|f| f.images as f64).collect()),
    );
    ajouter("duree_ms", mediane(fondus.iter().map(|f| f.duree).collect()));
    ajouter("ecart_pire_ms", pire(&ecarts));
    ajouter("ecart_median_ms", mediane(ecarts));
    ajouter("echange_pire_ms", pire(&echanges));
    ajouter("echange_median_ms", mediane(echanges));
}

/// Tous les tours d'un essai.
fn mesurer(m: &Montage, synchro: bool) -> Result<Vec<(String, f64)>, String> {
    let genres = [
        (Surface::Volet, "volet_ouverture", "volet_fermeture"),
        (Surface::Menu, "menu_ouverture", "menu_fermeture"),
    ];
    let mut r = vec![("ecran_hz".to_string(), rafraichissement())];
    let mut releves = Vec::new();
    let mut reglages = Vec::new();
    for (surface, ouverture, fermeture) in genres {
        let (mut ouvertures, mut fermetures) = (Vec::new(), Vec::new());
        for tour in 0..=TOURS {
            let ([o, f], lus) = un_tour(m, surface)?;
            reglages.extend(lus);
            if tour == 0 {
                continue;
            }
            if tour == TOURS {
                eprintln!("  {ouverture} : {}\n  {fermeture} : {}", o.recit, f.recit);
            }
            ouvertures.push(o);
            fermetures.push(f);
        }
        relever(ouverture, &ouvertures, &mut releves);
        relever(fermeture, &fermetures, &mut releves);
    }
    // Un réglage illisible vaut -1. Les deux bornes sont dites : 0 et 0 pour le code livré, 1 et 1
    // avec la synchronisation.
    let lus = || reglages.iter().map(|i| i.unwrap_or(-1));
    let (bas, haut) = (lus().min().unwrap_or(-1), lus().max().unwrap_or(-1));
    if synchro && (bas, haut) != (1, 1) {
        return Err(format!(
            "synchronisation refusée par le pilote (réglage lu : {bas} à {haut})"
        ));
    }
    r.push(("reglage_lu_min".into(), f64::from(bas)));
    r.push(("reglage_lu_max".into(), f64::from(haut)));
    r.extend(releves);
    Ok(r)
}

fn derouler(reglage: &str) -> Result<Vec<(String, f64)>, String> {
    if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
        return Err("le volet s'afficherait pour de vrai : seulement sur GitHub".into());
    }
    if !REGLAGES.contains(&reglage) {
        return Err(format!("réglage inconnu : {reglage}"));
    }
    let synchro = reglage == "synchro";
    remettre_les_effets()?;
    tracing::subscriber::set_global_default(Temoin {
        synchro,
        en_cours: Mutex::new(None),
    })
    .map_err(|e| e.to_string())?;
    let (m, _) = Montage::lancer()?;
    // Montré pour de vrai : sans voile, au premier plan, comme chez l'utilisateur.
    observer(None);
    std::thread::sleep(Duration::from_secs(1));
    let r = mesurer(&m, synchro);
    m.finir();
    r
}

/// Un essai, dans son propre processus.
pub fn lancer(reglage: &str) -> ExitCode {
    dire(derouler(reglage))
}
