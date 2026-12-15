//! Ce que le banc demande à Windows : les fenêtres de `demo`, les gestes (messages et
//! `SendInput`), le presse-papiers, le registre, les points de l'écran et le temps de processeur.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Foundation::{FILETIME, HANDLE, HGLOBAL, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, ClientToScreen, CreateCompatibleBitmap,
    CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HGDIOBJ, ReleaseDC,
    SRCCOPY, SelectObject,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_BINARY, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, SendInput, VIRTUAL_KEY, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, EnumChildWindows, EnumWindows, FindWindowExW, FindWindowW, GetClassNameW,
    GetClientRect, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, HWND_BROADCAST, HWND_MESSAGE, IsIconic, IsWindowVisible, PostMessageW,
    SM_CXSCREEN, SM_CYSCREEN, SMTO_ABORTIFHUNG, SPI_SETCURSORS, SPI_SETFOREGROUNDLOCKTIMEOUT,
    SPIF_SENDCHANGE, SW_SHOWNOACTIVATE, SendMessageTimeoutW, SetForegroundWindow, ShowWindow,
    SystemParametersInfoW, WM_APP, WM_CLOSE, WM_SETTINGCHANGE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{BOOL, HSTRING, PCWSTR, w};

/// Le message de rappel de l'icône seule (`decodage::WM_ICONE`) et son numéro (`ID_ICONE`).
const WM_ICONE: u32 = WM_APP + 1;
const ID_ICONE: isize = 1;
/// La classe de la fenêtre cachée de l'icône de `demo`.
pub const CLASSE_CACHEE: &str = "Exemple-interface-commune-principal";

/// Une fenêtre de premier niveau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fenetre {
    pub h: isize,
    pub classe: String,
    pub titre: String,
    pub rect: [i32; 4],
    pub icone: bool,
}

impl Fenetre {
    pub fn largeur(&self) -> i32 {
        self.rect[2] - self.rect[0]
    }
    pub fn hauteur(&self) -> i32 {
        self.rect[3] - self.rect[1]
    }
}

/// La garde des procédures que Windows appelle (copie de `src/bords/garde.rs`, l'exemple n'y a
/// pas accès) : une panique qui en sortirait arrêterait tout le processus.
fn sans_panique<R>(sure: R, f: impl FnOnce() -> R) -> R {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(sure)
}

/// Le rappel d'`EnumWindows` et d'`EnumChildWindows` : ajoute la fenêtre à la liste donnée.
///
/// # Safety
/// `l` est l'adresse d'un `Vec<HWND>` vivant pendant l'énumération, que rien d'autre n'emprunte.
unsafe extern "system" fn ramasser(h: HWND, l: LPARAM) -> BOOL {
    sans_panique(BOOL(0), || {
        // SAFETY: promis par l'appelant.
        unsafe { (*(l.0 as *mut Vec<HWND>)).push(h) };
        BOOL(1)
    })
}

/// La classe de chaque fenêtre du processus `pid`, visible ou non : premier niveau, leurs
/// enfants, et les fenêtres « message seul » (notées « (message) … »). Pour voir ce qui est
/// apparu ou parti entre deux relevés.
pub fn classes_des_fenetres(pid: u32) -> Vec<String> {
    let classe = |h: HWND| {
        let mut c = [0u16; 256];
        // SAFETY: tampon local.
        let n = unsafe { GetClassNameW(h, &mut c) }.max(0) as usize;
        String::from_utf16_lossy(&c[..n])
    };
    let du_processus = |h: HWND| {
        let mut p = 0u32;
        // SAFETY: simple lecture.
        unsafe { GetWindowThreadProcessId(h, Some(&mut p)) };
        p == pid
    };
    let mut toutes: Vec<HWND> = Vec::new();
    let l = LPARAM(&mut toutes as *mut Vec<HWND> as isize);
    // SAFETY: le rappel ne fait que remplir le Vec local.
    let _ = unsafe { EnumWindows(Some(ramasser), l) };
    toutes.retain(|&h| du_processus(h));
    let mut noms: Vec<String> = Vec::new();
    for h in toutes {
        noms.push(classe(h));
        let mut enfants: Vec<HWND> = Vec::new();
        // SAFETY: le rappel ne fait que remplir le Vec local.
        let _ = unsafe {
            EnumChildWindows(
                Some(h),
                Some(ramasser),
                LPARAM(&mut enfants as *mut Vec<HWND> as isize),
            )
        };
        noms.extend(
            enfants
                .into_iter()
                .filter(|&e| du_processus(e))
                .map(|e| format!("{} (enfant)", classe(e))),
        );
    }
    let mut derniere: Option<HWND> = None;
    // SAFETY: simple recherche, d'une fenêtre « message seul » à la suivante.
    while let Ok(h) = unsafe { FindWindowExW(Some(HWND_MESSAGE), derniere, PCWSTR::null(), PCWSTR::null()) } {
        if h.is_invalid() {
            break;
        }
        if du_processus(h) {
            noms.push(format!("(message) {}", classe(h)));
        }
        derniere = Some(h);
    }
    noms
}

/// Y a-t-il dans `apres` quelque chose qui n'était pas dans `avant`, ou en plus grand nombre ?
pub fn en_plus(avant: &[String], apres: &[String]) -> bool {
    let nombre = |l: &[String], n: &String| l.iter().filter(|x| *x == n).count();
    apres.iter().any(|n| nombre(apres, n) > nombre(avant, n))
}

/// Ce qui est en plus (« + ») et en moins (« − ») de `avant` à `apres`, compté.
pub fn differences(avant: &[String], apres: &[String]) -> String {
    let mut compte: std::collections::BTreeMap<&str, i64> = std::collections::BTreeMap::new();
    for n in avant {
        *compte.entry(n).or_default() -= 1;
    }
    for n in apres {
        *compte.entry(n).or_default() += 1;
    }
    let d: Vec<String> = compte
        .into_iter()
        .filter(|(_, n)| *n != 0)
        .map(|(nom, n)| format!("{}{} {}", if n > 0 { "+" } else { "−" }, n.abs(), nom))
        .collect();
    if d.is_empty() { "rien".into() } else { d.join(", ") }
}

/// Les fenêtres de premier niveau du processus `pid` ; `visibles` : seulement celles qui se voient.
pub fn fenetres(pid: u32, visibles: bool) -> Vec<Fenetre> {
    let mut toutes: Vec<HWND> = Vec::new();
    // SAFETY: le rappel ne fait que remplir le Vec local.
    let _ = unsafe { EnumWindows(Some(ramasser), LPARAM(&mut toutes as *mut Vec<HWND> as isize)) };
    toutes
        .into_iter()
        .filter_map(|h| {
            let mut p = 0u32;
            let mut c = [0u16; 256];
            let mut t = [0u16; 256];
            let mut r = RECT::default();
            // SAFETY: tampons locaux ; simples questions sur une fenêtre.
            let (nc, nt, vue, icone) = unsafe {
                GetWindowThreadProcessId(h, Some(&mut p));
                let _ = GetWindowRect(h, &mut r);
                (
                    GetClassNameW(h, &mut c),
                    GetWindowTextW(h, &mut t),
                    IsWindowVisible(h).as_bool(),
                    IsIconic(h).as_bool(),
                )
            };
            if p != pid || (visibles && !vue) {
                return None;
            }
            Some(Fenetre {
                h: h.0 as isize,
                classe: String::from_utf16_lossy(c.get(..nc.max(0) as usize).unwrap_or_default()),
                titre: String::from_utf16_lossy(t.get(..nt.max(0) as usize).unwrap_or_default()),
                rect: [r.left, r.top, r.right, r.bottom],
                icone,
            })
        })
        .collect()
}

/// Windows dit-il cette fenêtre voilée (montrée, mais jamais dessinée à l'écran) ? Faux s'il ne
/// répond pas.
pub fn voilee(h: isize) -> bool {
    let mut v = 0u32;
    // SAFETY: valeur locale passée avec sa taille exacte ; simple question sur une fenêtre.
    let lu = unsafe {
        DwmGetWindowAttribute(
            HWND(h as *mut _),
            DWMWA_CLOAKED,
            (&raw mut v).cast(),
            size_of_val(&v) as u32,
        )
    };
    lu.is_ok() && v != 0
}

/// La fenêtre cachée de l'icône de `demo`.
pub fn fenetre_cachee(pid: u32) -> Option<Fenetre> {
    fenetres(pid, false)
        .into_iter()
        .find(|f| f.classe == CLASSE_CACHEE)
}

/// Attend (au plus `delai`) que `test` rende quelque chose ; essaie toutes les 30 ms.
pub fn attendre<T>(delai: Duration, mut test: impl FnMut() -> Option<T>) -> Option<(T, Duration)> {
    let depart = Instant::now();
    loop {
        if let Some(t) = test() {
            return Some((t, depart.elapsed()));
        }
        if depart.elapsed() > delai {
            return None;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

pub fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Un geste sur l'icône, par son message de rappel (ce que l'Explorateur poste au clic).
pub fn clic_icone(cachee: isize, gauche: bool) -> bool {
    let (l, h) = ecran();
    let point = WPARAM(((l - 40) as usize & 0xFFFF) | (((h - 20) as usize & 0xFFFF) << 16));
    let evenements: [isize; 3] = if gauche {
        // WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT.
        [0x0201, 0x0202, 0x0400]
    } else {
        // WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU.
        [0x0204, 0x0205, 0x007B]
    };
    evenements.iter().all(|e| {
        // SAFETY: fenêtre de ce bureau, message sans pointeur.
        unsafe {
            PostMessageW(
                Some(HWND(cachee as *mut _)),
                WM_ICONE,
                point,
                LPARAM(e | (ID_ICONE << 16)),
            )
        }
        .is_ok()
    })
}

/// Demande la fermeture d'une fenêtre, comme sa croix.
pub fn fermer(h: isize) -> bool {
    // SAFETY: message sans pointeur.
    unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
}

pub fn ecran() -> (i32, i32) {
    // SAFETY: simples questions.
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

pub fn explorateur() -> bool {
    // SAFETY: simple recherche.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.is_ok()
}

pub fn au_premier_plan() -> isize {
    // SAFETY: simple question.
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Met `h` au premier plan (Alt enfoncé puis relâché : Windows lève alors son verrou).
pub fn premier_plan(h: isize) -> bool {
    if au_premier_plan() == h {
        return true;
    }
    touche(VK_MENU.0);
    // SAFETY: simple demande sur une fenêtre de `demo`.
    let _ = unsafe { SetForegroundWindow(HWND(h as *mut _)) };
    pause(150);
    au_premier_plan() == h
}

/// Laisse une fenêtre prendre le premier plan sans délai (réglage de la machine jetable).
pub fn sans_verrou_de_premier_plan() -> bool {
    // SAFETY: le paramètre est la valeur (0 ms), pas un pointeur.
    unsafe { SystemParametersInfoW(SPI_SETFOREGROUNDLOCKTIMEOUT, 0, None, SPIF_SENDCHANGE) }.is_ok()
}

fn envoyer(entrees: &[INPUT]) -> bool {
    // SAFETY: un tableau local d'entrées complètes.
    let n = unsafe { SendInput(entrees, size_of::<INPUT>() as i32) };
    n as usize == entrees.len()
}

fn clavier(vk: u16, scan: u16, drapeaux: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: drapeaux,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Une touche, avec Ctrl ou Maj tenus si demandé.
pub fn touche_avec(vk: u16, tenues: &[u16]) -> bool {
    let mut e: Vec<INPUT> = tenues
        .iter()
        .map(|t| clavier(*t, 0, KEYBD_EVENT_FLAGS(0)))
        .collect();
    e.push(clavier(vk, 0, KEYBD_EVENT_FLAGS(0)));
    e.push(clavier(vk, 0, KEYEVENTF_KEYUP));
    e.extend(tenues.iter().rev().map(|t| clavier(*t, 0, KEYEVENTF_KEYUP)));
    let ok = envoyer(&e);
    pause(120);
    ok
}

pub fn touche(vk: u16) -> bool {
    touche_avec(vk, &[])
}

/// Tape un texte, caractère par caractère (accents compris).
pub fn taper(texte: &str) -> bool {
    texte.encode_utf16().all(|u| {
        let ok = envoyer(&[
            clavier(0, u, KEYEVENTF_UNICODE),
            clavier(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
        ]);
        pause(15);
        ok
    })
}

fn souris(x: i32, y: i32, drapeaux: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS) -> INPUT {
    let (l, h) = ecran();
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: (x * 65535) / (l - 1).max(1),
                dy: (y * 65535) / (h - 1).max(1),
                mouseData: 0,
                dwFlags: drapeaux | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE | MOUSEEVENTF_VIRTUALDESK,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Un clic gauche au point (x, y) de l'écran.
pub fn cliquer(x: i32, y: i32) -> bool {
    let none = windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(0);
    let ok = envoyer(&[souris(x, y, none)]);
    pause(60);
    let ok = ok
        && envoyer(&[
            souris(x, y, MOUSEEVENTF_LEFTDOWN),
            souris(x, y, MOUSEEVENTF_LEFTUP),
        ]);
    pause(200);
    ok
}

/// Pose la souris au point (x, y), sans cliquer.
pub fn poser_la_souris(x: i32, y: i32) -> bool {
    let none = windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(0);
    envoyer(&[souris(x, y, none)])
}

/// L'appui le plus court qui soit, là où est déjà la souris (x, y) : enfoncé et relâché d'un
/// seul envoi.
pub fn appui_court(x: i32, y: i32) -> bool {
    envoyer(&[
        souris(x, y, MOUSEEVENTF_LEFTDOWN),
        souris(x, y, MOUSEEVENTF_LEFTUP),
    ])
}

/// Une petite fenêtre du banc, devant les autres, qui ne prend jamais le focus : un clic dessus
/// ne l'enlève à personne. Détruite avec cette valeur.
pub struct SansFocus(HWND);

impl SansFocus {
    /// Autour du point (x, y).
    pub fn autour(x: i32, y: i32) -> Option<SansFocus> {
        // SAFETY: une classe de Windows, aucun pointeur gardé ; montrée sans être activée.
        unsafe {
            let h = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                x - 60,
                y - 40,
                120,
                80,
                None,
                None,
                None,
                None,
            )
            .ok()?;
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            Some(SansFocus(h))
        }
    }

    pub fn poignee(&self) -> isize {
        self.0.0 as isize
    }
}

impl Drop for SansFocus {
    fn drop(&mut self) {
        // SAFETY: fenêtre créée ici, sur ce fil.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// La zone cliente d'une fenêtre, en points de l'écran : [gauche, haut, droite, bas].
pub fn zone_cliente(h: isize) -> [i32; 4] {
    let mut r = RECT::default();
    let mut p = POINT::default();
    // SAFETY: structures locales.
    unsafe {
        let _ = GetClientRect(HWND(h as *mut _), &mut r);
        let _ = ClientToScreen(HWND(h as *mut _), &mut p);
    }
    [p.x, p.y, p.x + r.right, p.y + r.bottom]
}

// --- Le presse-papiers ---

/// Ce que le presse-papiers porte : le texte, et les trois formats de la discrétion.
#[derive(Debug, Default)]
pub struct Copie {
    pub texte: Option<String>,
    pub exclu_du_suivi: bool,
    pub historique: Option<u32>,
    pub en_ligne: Option<u32>,
}

fn ouvrir_presse_papiers() -> bool {
    attendre(Duration::from_secs(2), || {
        // SAFETY: ouvert puis fermé par l'appelant.
        unsafe { OpenClipboard(None) }.is_ok().then_some(())
    })
    .is_some()
}

pub fn vider_presse_papiers() -> bool {
    if !ouvrir_presse_papiers() {
        return false;
    }
    // SAFETY: le presse-papiers est ouvert par ce fil.
    unsafe {
        let ok = EmptyClipboard().is_ok();
        let _ = CloseClipboard();
        ok
    }
}

fn donnees(format: u32) -> Option<Vec<u8>> {
    // SAFETY: le presse-papiers est ouvert par ce fil ; la mémoire est verrouillée le temps de la
    // copie, de la taille que Windows donne.
    unsafe {
        IsClipboardFormatAvailable(format).ok()?;
        let h = GetClipboardData(format).ok()?;
        let g = HGLOBAL(h.0);
        let taille = GlobalSize(g);
        let p = GlobalLock(g) as *const u8;
        if p.is_null() {
            return None;
        }
        let octets = std::slice::from_raw_parts(p, taille).to_vec();
        let _ = GlobalUnlock(g);
        Some(octets)
    }
}

pub fn lire_presse_papiers() -> Copie {
    if !ouvrir_presse_papiers() {
        return Copie::default();
    }
    let dword = |nom: PCWSTR| {
        // SAFETY: un nom constant terminé par zéro.
        let f = unsafe { RegisterClipboardFormatW(nom) };
        donnees(f).and_then(|o| o.get(..4).map(|q| u32::from_le_bytes([q[0], q[1], q[2], q[3]])))
    };
    // SAFETY: un nom constant terminé par zéro.
    let exclu = unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
    let texte = donnees(13).map(|o| {
        let u: Vec<u16> = o
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let fin = u.iter().position(|c| *c == 0).unwrap_or(u.len());
        String::from_utf16_lossy(&u[..fin])
    });
    let copie = Copie {
        texte,
        // SAFETY: le presse-papiers est ouvert par ce fil.
        exclu_du_suivi: unsafe { IsClipboardFormatAvailable(exclu) }.is_ok(),
        historique: dword(w!("CanIncludeInClipboardHistory")),
        en_ligne: dword(w!("CanUploadToCloudClipboard")),
    };
    // SAFETY: ouvert plus haut par ce fil.
    let _ = unsafe { CloseClipboard() };
    copie
}

// --- Le registre (de l'utilisateur de la machine jetable) ---

pub fn ecrire_dword(cle: &str, valeur: &str, v: u32) -> bool {
    // SAFETY: textes terminés par zéro, donnée locale de 4 octets.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
    }
    .is_ok()
}

pub fn ecrire_octets(cle: &str, valeur: &str, v: &[u8]) -> bool {
    // SAFETY: textes terminés par zéro, données locales de la taille donnée.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            REG_BINARY.0,
            Some(v.as_ptr().cast()),
            v.len() as u32,
        )
    }
    .is_ok()
}

pub fn lire_dword(cle: &str, valeur: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut n = 4u32;
    // SAFETY: tampon local de 4 octets.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut n),
        )
    }
    .is_ok()
    .then_some(v)
}

/// Diffuse `WM_SETTINGCHANGE` à toutes les fenêtres, avec ce nom (`None` : sans nom).
pub fn diffuser(nom: Option<&str>) -> bool {
    let texte = nom.map(HSTRING::from);
    let lp = texte.as_ref().map_or(0, |t| t.as_ptr() as isize);
    // SAFETY: le texte vit jusqu'au retour ; Windows le recopie pour chaque fenêtre.
    let r = unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(lp),
            SMTO_ABORTIFHUNG,
            3000,
            None,
        )
    };
    r.0 != 0
}

/// La taille du pointeur (réglage sans rapport avec le thème), comme la page de Windows.
pub fn taille_du_pointeur(taille: u32) -> bool {
    let ecrit = ecrire_dword("Software\\Microsoft\\Accessibility", "CursorSize", taille);
    // SAFETY: SPI_SETCURSORS ne prend aucun pointeur.
    let diffuse = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE) }.is_ok();
    ecrit && diffuse
}

// --- Le processus ---

/// Le temps de processeur (noyau et utilisateur) du processus, en secondes.
pub fn processeur(h: HANDLE) -> f64 {
    let (mut a, mut b, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: poignée du processus lancé par le banc ; structures locales.
    let _ = unsafe { GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) };
    let t = |f: FILETIME| ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7;
    t(k) + t(u)
}

/// Un fil d'un processus : son numéro, son nom (celui que Rust lui donne), son temps de
/// processeur (secondes) et ses cycles.
pub struct Fil {
    pub id: u32,
    pub nom: String,
    pub temps: f64,
    pub cycles: u64,
}

/// Les fils du processus `pid`, avec leur temps de processeur.
pub fn fils(pid: u32) -> Vec<Fil> {
    let mut tous = Vec::new();
    // SAFETY: instantané rendu avant la fin ; structures locales de la bonne taille.
    unsafe {
        let Ok(vue) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else {
            return tous;
        };
        let mut e = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut encore = Thread32First(vue, &mut e).is_ok();
        while encore {
            if e.th32OwnerProcessID == pid
                && let Ok(f) = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, e.th32ThreadID)
            {
                let (mut a, mut b, mut k, mut u) = (
                    FILETIME::default(),
                    FILETIME::default(),
                    FILETIME::default(),
                    FILETIME::default(),
                );
                let _ = GetThreadTimes(f, &mut a, &mut b, &mut k, &mut u);
                let t = |f: FILETIME| {
                    ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7
                };
                let mut cycles = 0u64;
                let _ = QueryThreadCycleTime(f, &mut cycles);
                let nom = GetThreadDescription(f)
                    .ok()
                    .map(|p| {
                        let n = p.to_string().unwrap_or_default();
                        let _ = windows::Win32::Foundation::LocalFree(Some(
                            windows::Win32::Foundation::HLOCAL(p.0.cast()),
                        ));
                        n
                    })
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| "sans nom".into());
                tous.push(Fil {
                    id: e.th32ThreadID,
                    nom,
                    temps: t(k) + t(u),
                    cycles,
                });
                let _ = CloseHandle(f);
            }
            encore = Thread32Next(vue, &mut e).is_ok();
        }
        let _ = CloseHandle(vue);
    }
    tous
}

/// Ce que chaque fil a pris entre deux relevés de [`fils`], les plus gourmands d'abord :
/// « nom +0.123 s (45 M cycles) », les `n` premiers.
pub fn fils_gourmands(avant: &[Fil], apres: &[Fil], n: usize) -> String {
    let mut gains: Vec<(String, f64, u64)> = apres
        .iter()
        .map(|f| {
            let a = avant.iter().find(|a| a.id == f.id);
            (
                f.nom.clone(),
                f.temps - a.map_or(0.0, |a| a.temps),
                f.cycles.saturating_sub(a.map_or(0, |a| a.cycles)),
            )
        })
        .collect();
    gains.sort_by_key(|g| std::cmp::Reverse(g.2));
    gains
        .iter()
        .take(n)
        .map(|(nom, t, c)| format!("{nom} +{t:.3} s ({} M cycles)", c / 1_000_000))
        .collect::<Vec<_>>()
        .join(", ")
}

// --- Les points de l'écran (gardés en mémoire, jamais écrits ni envoyés) ---

/// Les points d'un rectangle de l'écran, en [r, g, b].
pub fn points(r: [i32; 4]) -> Vec<[u8; 3]> {
    let (l, h) = ((r[2] - r[0]).max(1), (r[3] - r[1]).max(1));
    let mut bits = vec![0u8; (l * h * 4) as usize];
    // SAFETY: contextes et image créés ici, rendus avant la fin ; tampon de la taille demandée
    // (32 bits par point, de haut en bas).
    unsafe {
        let ecran = GetDC(None);
        let memoire = CreateCompatibleDC(Some(ecran));
        let image = CreateCompatibleBitmap(ecran, l, h);
        let avant = SelectObject(memoire, HGDIOBJ(image.0));
        let _ = BitBlt(memoire, 0, 0, l, h, Some(ecran), r[0], r[1], SRCCOPY | CAPTUREBLT);
        SelectObject(memoire, avant);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: l,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        GetDIBits(
            memoire,
            image,
            0,
            h as u32,
            Some(bits.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(HGDIOBJ(image.0));
        let _ = DeleteDC(memoire);
        ReleaseDC(None, ecran);
    }
    bits.as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[2], p[1], p[0]])
        .collect()
}

/// La clarté moyenne (0 à 255).
pub fn clarte(p: &[[u8; 3]]) -> f64 {
    if p.is_empty() {
        return 0.0;
    }
    let s: f64 = p
        .iter()
        .map(|c| 0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2]))
        .sum();
    s / p.len() as f64
}

/// Les points de la teinte d'accent posée par le banc (un magenta qu'aucun thème n'a).
pub fn points_d_accent(p: &[[u8; 3]]) -> usize {
    p.iter()
        .filter(|c| {
            let (r, g, b) = (i32::from(c[0]), i32::from(c[1]), i32::from(c[2]));
            r >= 110 && b >= 70 && r > g + 60 && b > g + 40
        })
        .count()
}

/// L'encre : les points qui s'écartent de la couleur la plus fréquente.
pub fn encre(p: &[[u8; 3]]) -> usize {
    let mut compte = std::collections::HashMap::new();
    for c in p {
        *compte.entry(*c).or_insert(0usize) += 1;
    }
    let Some((fond, _)) = compte.into_iter().max_by_key(|(_, n)| *n) else {
        return 0;
    };
    p.iter()
        .filter(|c| {
            let d: i32 = (0..3).map(|i| (i32::from(c[i]) - i32::from(fond[i])).abs()).sum();
            d > 90
        })
        .count()
}

/// Une empreinte des points (pour dire « rien n'a changé »).
pub fn empreinte(p: &[[u8; 3]]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.hash(&mut h);
    h.finish()
}

/// La part des points qui changent nettement entre deux lectures du même rectangle (1 : tailles
/// différentes).
pub fn ecart(a: &[[u8; 3]], b: &[[u8; 3]]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let changes = a
        .iter()
        .zip(b)
        .filter(|(x, y)| {
            (0..3)
                .map(|i| (i32::from(x[i]) - i32::from(y[i])).abs())
                .sum::<i32>()
                > 60
        })
        .count();
    changes as f64 / a.len() as f64
}

/// Les points rouges (un refus) et verts (une réussite) d'une ligne d'avis.
pub fn rouges_verts(p: &[[u8; 3]]) -> (usize, usize) {
    let rouge = |c: &&[u8; 3]| c[0] > 150 && c[1] < 100 && c[2] < 100;
    let vert = |c: &&[u8; 3]| c[1] > 90 && c[0] < 90 && c[2] < 90;
    (p.iter().filter(rouge).count(), p.iter().filter(vert).count())
}
