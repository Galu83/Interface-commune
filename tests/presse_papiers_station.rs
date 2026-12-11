//! Le copier-coller avec un vrai presse-papiers, **jamais celui de l'utilisateur** (C-142).
//!
//! Windows donne un presse-papiers à chaque « station de fenêtres » (un espace de travail
//! fermé). Cet essai en crée une, au nom tiré au hasard, et y fait naître un second programme
//! (lui-même), qui seul copie et colle. Avant chaque geste, celui-ci vérifie qu'il est dans cette
//! station-là, par son nom exact ; au moindre doute, il s'arrête sans toucher à rien.
//!
//! **Sur GitHub seulement** : sans `ESSAI_PRESSE_PAPIERS=oui` il ne fait rien, et hors de GitHub il
//! refuse. Là-bas, un texte témoin posé dans le presse-papiers ordinaire doit être intact à la fin.

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "tout échec doit arrêter l'essai, qui n'a pas de `#[test]` (`harness = false`)"
)]
// Pourquoi c'est sûr : les appels Windows de ce fichier ne reçoivent que des structures locales
// bien remplies et des poignées qu'il vient d'ouvrir.
#![allow(
    unsafe_code,
    reason = "la station, le bureau et le presse-papiers passent par Windows"
)]

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use egui::{Context, Event, Id, Key, Modifiers, RawInput, TextEdit};
use interface_commune::presse_papiers;

use windows::Win32::Foundation::{
    CloseHandle, GlobalFree, HANDLE, HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::StationsAndDesktops::{
    CreateDesktopW, CreateWindowStationW, DESKTOP_CONTROL_FLAGS, GetProcessWindowStation,
    GetUserObjectInformationW, SetProcessWindowStation, UOI_NAME,
};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, GetCurrentThreadId, GetExitCodeProcess, PROCESS_INFORMATION,
    STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    IsHungAppWindow, MSG, PostThreadMessageW, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_QUIT,
    WM_RENDERFORMAT, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;
/// `GENERIC_ALL` de Windows : tous les droits, sur la station que cet essai vient de créer.
const TOUS_LES_DROITS: u32 = 0x1000_0000;
/// Tout l'essai du second programme, au plus.
const DUREE_MAX: Duration = Duration::from_secs(90);
/// Le dessin d'une image ne doit jamais prendre ce temps.
const FIGE: Duration = Duration::from_millis(250);

fn main() {
    let mots: Vec<String> = std::env::args().collect();
    if let [_, role, station, rapport] = mots.as_slice()
        && role == "dans-la-station"
    {
        std::process::exit(dans_la_station(station, Path::new(rapport)));
    }
    if std::env::var("ESSAI_PRESSE_PAPIERS").as_deref() != Ok("oui") {
        println!("essai du presse-papiers : rien à faire ici");
        return;
    }
    assert_eq!(
        std::env::var("GITHUB_ACTIONS").as_deref(),
        Ok("true"),
        "cet essai ne tourne que sur GitHub"
    );
    depuis_le_dehors();
}

// --- Le programme lancé par cargo : il crée la station, et garde le témoin. ---

fn depuis_le_dehors() {
    const TEMOIN: &str = "témoin : intact";
    poser_texte(TEMOIN).expect("témoin posé");
    // SAFETY: simple question.
    let numero = unsafe { GetClipboardSequenceNumber() };

    let nom = format!("essai-{:016x}", RandomState::new().hash_one(std::process::id()));
    let rapport = std::env::temp_dir().join(format!("{nom}.txt"));
    let sortie = lancer_dans_une_station(&nom, &rapport);
    println!("{}", std::fs::read_to_string(&rapport).unwrap_or_default());
    let _ = std::fs::remove_file(&rapport);

    // SAFETY: simple question.
    let apres = unsafe { GetClipboardSequenceNumber() };
    assert_eq!(lire_texte().as_deref(), Some(TEMOIN), "le témoin a changé");
    assert_eq!(apres, numero, "quelqu'un a touché au presse-papiers ordinaire");
    println!("témoin intact, numéro inchangé ({numero})");
    assert_eq!(sortie, Some(0), "l'essai dans la station a échoué");
}

/// Crée la station et son bureau, y fait naître ce même programme, et attend qu'il finisse ;
/// `None` : trop long, il a été arrêté.
fn lancer_dans_une_station(nom: &str, rapport: &Path) -> Option<u32> {
    // SAFETY: la station et le bureau neufs restent ouverts jusqu'à la fin de ce programme ; la
    // station d'origine est remise tout de suite, et ce programme n'ouvre rien dans l'autre.
    unsafe {
        let origine = GetProcessWindowStation().expect("station d'origine");
        let station =
            CreateWindowStationW(&HSTRING::from(nom), 0, TOUS_LES_DROITS, None).expect("station neuve");
        SetProcessWindowStation(station).expect("entrer dans la station neuve");
        let bureau = CreateDesktopW(
            w!("bureau"),
            PCWSTR::null(),
            None,
            DESKTOP_CONTROL_FLAGS(0),
            TOUS_LES_DROITS,
            None,
        );
        SetProcessWindowStation(origine).expect("revenir dans la station d'origine");
        bureau.expect("bureau neuf");
    }
    let exe = std::env::current_exe().expect("ce programme");
    let ligne = format!(
        "\"{}\" dans-la-station {nom} \"{}\"",
        exe.display(),
        rapport.display()
    );
    let mut ligne: Vec<u16> = ligne.encode_utf16().chain([0]).collect();
    let mut ou: Vec<u16> = format!("{nom}\\bureau").encode_utf16().chain([0]).collect();
    let depart = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        lpDesktop: PWSTR(ou.as_mut_ptr()),
        ..Default::default()
    };
    let mut enfant = PROCESS_INFORMATION::default();
    // SAFETY: textes terminés par zéro et structures vivantes pendant l'appel ; les deux
    // poignées rendues sont fermées ici.
    unsafe {
        CreateProcessW(
            PCWSTR::null(),
            Some(PWSTR(ligne.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &depart,
            &mut enfant,
        )
        .expect("second programme lancé");
        let fini = WaitForSingleObject(enfant.hProcess, DUREE_MAX.as_millis() as u32) == WAIT_OBJECT_0;
        let mut code = u32::MAX;
        if fini {
            let _ = GetExitCodeProcess(enfant.hProcess, &mut code);
        } else {
            let _ = TerminateProcess(enfant.hProcess, 99);
            let _ = WaitForSingleObject(enfant.hProcess, 5_000);
        }
        let _ = CloseHandle(enfant.hThread);
        let _ = CloseHandle(enfant.hProcess);
        fini.then_some(code)
    }
}

// --- Le second programme, né dans la station : lui seul copie et colle. ---

fn dans_la_station(nom: &str, rapport: &Path) -> i32 {
    let mut journal = Rapport {
        fichier: rapport.to_path_buf(),
        lignes: Vec::new(),
    };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| essais(nom, &mut journal)));
    if let Err(e) = &r {
        let quoi = e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()));
        journal.noter(format!("ÉCHEC : {}", quoi.unwrap_or_default()));
    }
    i32::from(r.is_err())
}

struct Rapport {
    fichier: PathBuf,
    lignes: Vec<String>,
}

impl Rapport {
    fn noter(&mut self, ligne: String) {
        self.lignes.push(ligne);
        let _ = std::fs::write(&self.fichier, self.lignes.join("\n"));
    }
}

/// La garde : ce programme est-il bien dans la station de l'essai ? Sinon, il s'arrête.
fn garde(nom: &str) {
    let mut texte = [0u16; 256];
    let mut octets = 0u32;
    // SAFETY: un tableau local, dont la taille est donnée en octets.
    unsafe {
        let station = GetProcessWindowStation().expect("station courante");
        GetUserObjectInformationW(
            HANDLE(station.0),
            UOI_NAME,
            Some(texte.as_mut_ptr().cast()),
            size_of_val(&texte) as u32,
            Some(&mut octets),
        )
        .expect("nom de la station courante");
    }
    let fin = texte.iter().position(|u| *u == 0).unwrap_or(0);
    let ici = String::from_utf16_lossy(&texte[..fin]);
    assert!(
        nom.starts_with("essai-") && ici == nom,
        "mauvaise station : le presse-papiers n'est pas touché"
    );
}

fn essais(nom: &str, r: &mut Rapport) {
    garde(nom);
    r.noter("dans la station de l'essai".into());
    let mut b = Banc::new(nom);

    // 1. Copier d'un champ vers les autres logiciels, couper, puis coller.
    b.textes[0] = "aller é😀".into();
    b.image(vec![touche(Key::A, CTRL), touche(Key::C, CTRL)]);
    b.jusqu_a("la copie arrive dans Windows", |_| {
        lire_texte().as_deref() == Some("aller é😀")
    });
    b.textes[0].clear();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte revient", |b| b.textes[0] == "aller é😀");
    b.image(vec![touche(Key::A, CTRL), touche(Key::X, CTRL)]);
    assert_eq!(b.textes[0], "");
    r.noter(format!(
        "copier, coller, couper : oui (pire image {:?})",
        b.pire()
    ));

    // 2. Un texte d'un autre logiciel, avec ses fins de ligne.
    garde(nom);
    poser_texte("un\r\ndeux").expect("texte posé");
    b.choisir(1);
    b.image(vec![touche(Key::Insert, Modifiers::SHIFT)]);
    b.jusqu_a("le texte venu d'ailleurs", |b| b.textes[1] == "un\ndeux");
    r.noter(format!(
        "coller un texte d'ailleurs : oui (pire image {:?})",
        b.pire()
    ));

    // 3. Le presse-papiers tenu par ce programme même, qui ne fournit le texte qu'au moment où on
    //    le lit (KVMSoft, pour une copie venue de l'autre PC).
    b.vider();
    let nous = Fournisseur::new(nom, 0);
    let debut = Instant::now();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte promis par nous", |b| b.textes[1] == "promis");
    r.noter(format!(
        "coller un texte promis par nous-mêmes : {:?} (pire image {:?})",
        debut.elapsed(),
        b.pire()
    ));
    drop(nous);

    // 4. Un programme qui met 1 s à répondre : collé, sans figer.
    b.vider();
    let lent = Fournisseur::new(nom, 1_000);
    let debut = Instant::now();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte d'un programme lent", |b| b.textes[1] == "promis");
    r.noter(format!(
        "programme qui répond en 1 s : collé après {:?} (pire image {:?})",
        debut.elapsed(),
        b.pire()
    ));
    drop(lent);

    // 5. Un programme qui met 2 s et plus : rien n'est collé, rien ne fige.
    b.vider();
    let lent = Fournisseur::new(nom, 2_200);
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(3_000);
    assert_eq!(b.textes[1], "", "collé trop tard");
    r.noter(format!(
        "programme qui répond en 2,2 s : rien de collé (pire image {:?})",
        b.pire()
    ));
    drop(lent);

    // 6. Une image en 4K, sans texte : rien à lire.
    b.vider();
    garde(nom);
    poser_image_4k().expect("image posée");
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(300);
    assert_eq!(b.textes[1], "");
    r.noter(format!("image en 4K : rien de collé (pire image {:?})", b.pire()));

    // 7. Un programme figé depuis longtemps : il n'est pas lu, et le presse-papiers reste libre.
    b.vider();
    let fige = Fournisseur::fige(nom);
    b.laisser(7_000);
    // SAFETY: simple question sur une fenêtre de l'essai.
    let vu_fige = unsafe { IsHungAppWindow(HWND(fige.fenetre as *mut _)) }.as_bool();
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(300);
    let libre = ouvert(|| ()).is_some();
    assert_eq!(b.textes[1], "");
    r.noter(format!(
        "programme figé : vu par Windows {vu_fige}, presse-papiers libre {libre} (pire image {:?})",
        b.pire()
    ));
    assert_eq!(vu_fige, libre, "figé et vu, le presse-papiers doit rester libre");
    r.noter("tout est bon".into());
}

/// Deux champs, dessinés sans fenêtre.
struct Banc {
    ctx: Context,
    station: String,
    textes: [String; 2],
    pire: Duration,
}

impl Banc {
    fn new(station: &str) -> Banc {
        let ctx = Context::default();
        presse_papiers::brancher(&ctx);
        let mut b = Banc {
            ctx,
            station: station.into(),
            textes: Default::default(),
            pire: Duration::ZERO,
        };
        b.image(vec![]);
        b.choisir(0);
        b.pire();
        b
    }

    fn id(champ: usize) -> Id {
        Id::unique(("essai du presse-papiers", champ))
    }

    fn choisir(&mut self, champ: usize) {
        self.ctx.memory_mut(|m| m.request_focus(Banc::id(champ)));
        self.image(vec![]);
    }

    fn vider(&mut self) {
        self.textes = Default::default();
        self.image(vec![]);
        self.pire();
    }

    /// Le pire temps de dessin depuis la dernière question.
    fn pire(&mut self) -> Duration {
        let pire = std::mem::take(&mut self.pire);
        assert!(pire < FIGE, "une image a pris {pire:?}");
        pire
    }

    fn image(&mut self, events: Vec<Event>) {
        garde(&self.station);
        let entree = RawInput {
            events,
            focused: true,
            ..Default::default()
        };
        let debut = Instant::now();
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            ui.add(TextEdit::singleline(&mut self.textes[0]).id(Banc::id(0)));
            ui.add(TextEdit::multiline(&mut self.textes[1]).id(Banc::id(1)));
        });
        self.pire = self.pire.max(debut.elapsed());
        sortie.textures_delta.clear();
    }

    fn jusqu_a(&mut self, quoi: &str, vrai: impl Fn(&Banc) -> bool) {
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_secs(5) {
            self.image(vec![]);
            if vrai(self) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("{quoi} : jamais arrivé ({:?})", self.textes);
    }

    fn laisser(&mut self, ms: u64) {
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_millis(ms) {
            self.image(vec![]);
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn touche(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};

// ÉTAT GLOBAL : écrit par le fil de l'essai, lu par la procédure de la fenêtre : Windows l'appelle
// sans rien lui passer qui soit à nous.
/// Ce que le fournisseur attend avant de répondre, en millisecondes.
static ATTENTE: AtomicU64 = AtomicU64::new(0);

/// Un fil qui promet un texte, et ne le fournit qu'au moment où on le lit.
struct Fournisseur {
    fil: u32,
    fenetre: isize,
    fini: Option<std::thread::JoinHandle<()>>,
}

impl Fournisseur {
    fn new(station: &str, attente_ms: u64) -> Fournisseur {
        ATTENTE.store(attente_ms, Ordering::Release);
        Fournisseur::lancer(station, true)
    }

    /// Promet son texte, puis ne répond plus jamais à Windows.
    fn fige(station: &str) -> Fournisseur {
        Fournisseur::lancer(station, false)
    }

    fn lancer(station: &str, repond: bool) -> Fournisseur {
        garde(station);
        let (envoi, pret) = mpsc::channel();
        let fini = std::thread::spawn(move || {
            let fenetre = fenetre_du_fournisseur();
            promettre(fenetre);
            // SAFETY: simple question.
            let fil = unsafe { GetCurrentThreadId() };
            envoi.send((fil, fenetre.0 as isize)).expect("prêt");
            if !repond {
                // Plus long que l'essai : le programme se termine sans l'attendre.
                std::thread::sleep(DUREE_MAX);
                return;
            }
            let mut m = MSG::default();
            // SAFETY: la boucle de messages de ce fil ; la fenêtre y est détruite.
            unsafe {
                while GetMessageW(&mut m, None, 0, 0).as_bool() {
                    DispatchMessageW(&m);
                }
                let _ = DestroyWindow(fenetre);
            }
        });
        let (fil, fenetre) = pret.recv().expect("fournisseur prêt");
        Fournisseur {
            fil,
            fenetre,
            fini: repond.then_some(fini),
        }
    }
}

impl Drop for Fournisseur {
    fn drop(&mut self) {
        let Some(fini) = self.fini.take() else {
            return;
        };
        // SAFETY: un message sans rien dedans, à un fil de l'essai.
        let _ = unsafe { PostThreadMessageW(self.fil, WM_QUIT, WPARAM(0), LPARAM(0)) };
        let _ = fini.join();
    }
}

fn fenetre_du_fournisseur() -> HWND {
    let classe = WNDCLASSW {
        lpfnWndProc: Some(reponses),
        lpszClassName: w!("fournisseur de l'essai"),
        ..Default::default()
    };
    // SAFETY: classe et textes vivants ; déjà enregistrée, l'appel ne fait rien. Une fenêtre de
    // messages, jamais à l'écran.
    unsafe {
        RegisterClassW(&classe);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("fournisseur de l'essai"),
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None::<HINSTANCE>,
            None,
        )
        .expect("fenêtre du fournisseur")
    }
}

extern "system" fn reponses(h: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_RENDERFORMAT {
        std::thread::sleep(Duration::from_millis(ATTENTE.load(Ordering::Acquire)));
        poser_ouvert(CF_UNICODETEXT, &octets("promis"));
        return LRESULT(0);
    }
    // SAFETY: le traitement ordinaire de Windows.
    unsafe { DefWindowProcW(h, message, w, l) }
}

/// Promet un texte, sans le donner.
fn promettre(fenetre: HWND) {
    ouvert_par(Some(fenetre), || {
        // SAFETY: le presse-papiers est ouvert par ce fil.
        unsafe {
            EmptyClipboard().expect("vidé");
            // Une promesse rend toujours « rien » : ce n'est pas un échec.
            let _ = SetClipboardData(CF_UNICODETEXT, None);
        }
    })
    .expect("presse-papiers ouvert");
}

// --- Le presse-papiers de la station où ce programme se trouve. ---

fn octets(texte: &str) -> Vec<u8> {
    texte
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn ouvert<T>(f: impl FnOnce() -> T) -> Option<T> {
    ouvert_par(None, f)
}

fn ouvert_par<T>(fenetre: Option<HWND>, f: impl FnOnce() -> T) -> Option<T> {
    // SAFETY: refermé par ce fil, juste après.
    unsafe {
        for _ in 0..20 {
            if OpenClipboard(fenetre).is_ok() {
                let r = f();
                let _ = CloseClipboard();
                return Some(r);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    None
}

fn lire_texte() -> Option<String> {
    ouvert(|| {
        // SAFETY: le bloc est à Windows, lu pendant que le presse-papiers est ouvert.
        unsafe {
            let bloc = HGLOBAL(GetClipboardData(CF_UNICODETEXT).ok()?.0);
            let place = GlobalLock(bloc).cast::<u16>();
            if place.is_null() {
                return None;
            }
            let tout = std::slice::from_raw_parts(place, GlobalSize(bloc) / 2);
            let fin = tout.iter().position(|u| *u == 0).unwrap_or(tout.len());
            let texte = String::from_utf16_lossy(&tout[..fin]);
            let _ = GlobalUnlock(bloc);
            Some(texte)
        }
    })?
}

fn poser_texte(texte: &str) -> Option<()> {
    poser(CF_UNICODETEXT, &octets(texte))
}

/// Une image de 3840 × 2160, en 32 bits.
fn poser_image_4k() -> Option<()> {
    let (l, h) = (3840i32, 2160i32);
    let mut image = Vec::new();
    for n in [40, l, h, 1 | (32 << 16), 0, l * h * 4, 0, 0, 0, 0] {
        image.extend(n.to_le_bytes());
    }
    image.resize(40 + (l * h * 4) as usize, 0x7f);
    poser(CF_DIB, &image)
}

/// Une fenêtre à nous doit tenir le presse-papiers, sinon Windows refuse ce qu'on y pose.
fn poser(format: u32, octets: &[u8]) -> Option<()> {
    let fenetre = fenetre_du_fournisseur();
    let pose = ouvert_par(Some(fenetre), || {
        // SAFETY: le presse-papiers est ouvert par ce fil.
        unsafe { EmptyClipboard() }.is_ok() && poser_ouvert(format, octets)
    });
    // SAFETY: fenêtre créée juste au-dessus, sur ce fil.
    let _ = unsafe { DestroyWindow(fenetre) };
    pose?.then_some(())
}

fn poser_ouvert(format: u32, octets: &[u8]) -> bool {
    // SAFETY: un bloc neuf de la bonne taille (on ne vérifie pas que `GlobalLock` l'a verrouillé) ;
    // accepté, il est à Windows ; refusé, libéré ici.
    unsafe {
        let Ok(bloc) = GlobalAlloc(GMEM_MOVEABLE, octets.len()) else {
            return false;
        };
        let place = GlobalLock(bloc).cast::<u8>();
        std::ptr::copy_nonoverlapping(octets.as_ptr(), place, octets.len());
        let _ = GlobalUnlock(bloc);
        let pose = SetClipboardData(format, Some(HANDLE(bloc.0))).is_ok();
        if !pose {
            let _ = GlobalFree(Some(bloc));
        }
        pose
    }
}
