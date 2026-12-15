//! Les fenêtres de `demo`, et celle que le banc pose devant les autres.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, EnumChildWindows, EnumWindows, FindWindowExW, FindWindowW, GetClassNameW,
    GetClientRect, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, HWND_MESSAGE, IsIconic, IsWindow, IsWindowVisible, PostMessageW, SM_CXSCREEN,
    SM_CYSCREEN, SW_SHOWNOACTIVATE, ShowWindow, WM_CLOSE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows::core::{BOOL, PCWSTR, w};

use super::Mesure;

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
    /// Elle se voit (pour Windows : voilée, elle compte encore).
    pub montree: bool,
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
pub fn classes_des_fenetres(pid: u32) -> Mesure<Vec<String>> {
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
    let mut toutes = premier_niveau()?;
    toutes.retain(|&h| du_processus(h));
    let mut noms: Vec<String> = Vec::new();
    for h in toutes {
        noms.push(classe(h));
        let mut enfants: Vec<HWND> = Vec::new();
        // SAFETY: le rappel ne fait que remplir le Vec local. Ce que rend cet appel ne veut rien
        // dire (Windows le documente ainsi).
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
    Ok(noms)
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

/// Toutes les fenêtres de premier niveau du bureau.
fn premier_niveau() -> Mesure<Vec<HWND>> {
    let mut toutes: Vec<HWND> = Vec::new();
    // SAFETY: le rappel ne fait que remplir le Vec local.
    unsafe { EnumWindows(Some(ramasser), LPARAM(&mut toutes as *mut Vec<HWND> as isize)) }
        .map_err(|e| format!("fenêtres non lues (erreur 0x{:08X})", e.code().0))?;
    Ok(toutes)
}

/// Les fenêtres de premier niveau du processus `pid`, montrées ou non. Une fenêtre détruite
/// pendant la lecture n'y est pas ; une fenêtre vivante que Windows ne décrit pas est une erreur.
pub fn fenetres(pid: u32) -> Mesure<Vec<Fenetre>> {
    let mut siennes = Vec::new();
    for h in premier_niveau()? {
        let mut p = 0u32;
        let mut c = [0u16; 256];
        let mut t = [0u16; 256];
        let mut r = RECT::default();
        // SAFETY: tampon local ; simple question sur une fenêtre.
        unsafe { GetWindowThreadProcessId(h, Some(&mut p)) };
        if p != pid {
            continue;
        }
        // SAFETY: tampons locaux ; simples questions sur une fenêtre.
        let (place, nc, nt, montree, icone, vivante) = unsafe {
            (
                GetWindowRect(h, &mut r).is_ok(),
                GetClassNameW(h, &mut c),
                GetWindowTextW(h, &mut t),
                IsWindowVisible(h).as_bool(),
                IsIconic(h).as_bool(),
                IsWindow(Some(h)).as_bool(),
            )
        };
        if !vivante {
            continue;
        }
        if !place || nc <= 0 {
            return Err("une fenêtre de demo non lue (place ou classe)".into());
        }
        siennes.push(Fenetre {
            h: h.0 as isize,
            classe: String::from_utf16_lossy(c.get(..nc as usize).unwrap_or_default()),
            titre: String::from_utf16_lossy(t.get(..nt.max(0) as usize).unwrap_or_default()),
            rect: [r.left, r.top, r.right, r.bottom],
            icone,
            montree,
        });
    }
    Ok(siennes)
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
    fenetres(pid)
        .ok()?
        .into_iter()
        .find(|f| f.classe == CLASSE_CACHEE)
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
pub fn zone_cliente(h: isize) -> Mesure<[i32; 4]> {
    let mut r = RECT::default();
    let mut p = POINT::default();
    // SAFETY: structures locales.
    let lue = unsafe {
        GetClientRect(HWND(h as *mut _), &mut r).is_ok()
            && ClientToScreen(HWND(h as *mut _), &mut p).as_bool()
    };
    lue.then_some([p.x, p.y, p.x + r.right, p.y + r.bottom])
        .ok_or_else(|| "zone d'une fenêtre non lue".into())
}
