//! Les gestes : le message de rappel de l'icône, le clavier et la souris (`SendInput`), le premier
//! plan.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, SendInput, VIRTUAL_KEY, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    PostMessageW, SPI_SETFOREGROUNDLOCKTIMEOUT, SPIF_SENDCHANGE, SetForegroundWindow, SystemParametersInfoW,
    WM_APP,
};

use super::{au_premier_plan, ecran, pause};

/// Le message de rappel de l'icône seule (`decodage::WM_ICONE`) et son numéro (`ID_ICONE`).
const WM_ICONE: u32 = WM_APP + 1;
const ID_ICONE: isize = 1;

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
