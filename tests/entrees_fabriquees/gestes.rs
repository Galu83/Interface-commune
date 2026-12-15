//! Ce que l'essai des entrées fabriquées demande à Windows : les touches et les clics, les autres
//! logiciels imités, les fenêtres et leurs photos.

use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEINPUT, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_DELETE,
    VK_DOWN, VK_INSERT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetSystemMetrics, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, SM_CXSCREEN,
    SM_CYSCREEN,
};
use windows::core::BOOL;

fn envoyer(entrees: &[INPUT]) {
    // SAFETY: des `INPUT` complets, lus pendant l'appel ; la taille donnée est la leur.
    let n = unsafe { SendInput(entrees, std::mem::size_of::<INPUT>() as i32) };
    assert_eq!(
        n as usize,
        entrees.len(),
        "SendInput n'a pas accepté toutes les entrées"
    );
}

fn touche_entree(vk: VIRTUAL_KEY, relache: bool) -> INPUT {
    // Les flèches (et quelques autres) sont des touches « étendues ».
    let etendue = matches!(vk, VK_DOWN | VK_INSERT | VK_DELETE);
    let mut drapeaux = KEYBD_EVENT_FLAGS(0);
    if etendue {
        drapeaux |= KEYEVENTF_EXTENDEDKEY;
    }
    if relache {
        drapeaux |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                // SAFETY: simple question, sans pointeur.
                wScan: unsafe { MapVirtualKeyW(u32::from(vk.0), MAPVK_VK_TO_VSC) } as u16,
                dwFlags: drapeaux,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Appuie puis relâche une touche, comme un vrai clavier.
pub fn touche(vk: VIRTUAL_KEY) {
    envoyer(&[touche_entree(vk, false)]);
    std::thread::sleep(Duration::from_millis(40));
    envoyer(&[touche_entree(vk, true)]);
    std::thread::sleep(Duration::from_millis(150));
}

/// Une touche pendant qu'une autre est tenue (Alt+F4, Ctrl+V…).
pub fn touche_avec(tenue: VIRTUAL_KEY, vk: VIRTUAL_KEY) {
    envoyer(&[touche_entree(tenue, false)]);
    std::thread::sleep(Duration::from_millis(40));
    envoyer(&[touche_entree(vk, false)]);
    std::thread::sleep(Duration::from_millis(40));
    envoyer(&[touche_entree(vk, true)]);
    envoyer(&[touche_entree(tenue, true)]);
    std::thread::sleep(Duration::from_millis(150));
}

/// Un autre logiciel copie ce texte (sans accent : `clip` ne les comprend pas).
pub fn un_autre_logiciel_copie(texte: &str) {
    use std::io::Write;
    let mut clip = std::process::Command::new("clip.exe")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("clip.exe");
    let mut entree = clip.stdin.take().expect("entrée de clip.exe");
    entree
        .write_all(texte.as_bytes())
        .expect("texte donné à clip.exe");
    drop(entree);
    assert!(clip.wait().expect("clip.exe fini").success());
}

/// Ce qu'un autre logiciel lit dans le presse-papiers.
pub fn un_autre_logiciel_lit() -> String {
    let lu = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard -Raw"])
        .output()
        .expect("powershell.exe");
    String::from_utf8_lossy(&lu.stdout).trim().to_owned()
}

fn souris(dx: i32, dy: i32, drapeaux: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: 0,
                dwFlags: drapeaux,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Déplace la souris à ce point de l'écran (pixels).
pub fn aller_a(x: i32, y: i32) {
    // SAFETY: simple question, sans pointeur.
    let (l, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let norme =
        |v: i32, max: i32| ((i64::from(v.clamp(0, max - 1)) * 65_535) / i64::from((max - 1).max(1))) as i32;
    envoyer(&[souris(
        norme(x, l),
        norme(y, h),
        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
    )]);
    std::thread::sleep(Duration::from_millis(80));
}

/// Un clic gauche à ce point de l'écran (pixels).
pub fn cliquer(x: i32, y: i32) {
    aller_a(x, y);
    envoyer(&[souris(0, 0, MOUSEEVENTF_LEFTDOWN)]);
    std::thread::sleep(Duration::from_millis(60));
    envoyer(&[souris(0, 0, MOUSEEVENTF_LEFTUP)]);
    std::thread::sleep(Duration::from_millis(150));
}

// ---- Les fenêtres du programme ----------------------------------------------------------

struct Recherche {
    pid: u32,
    titre: String,
    trouvee: Option<HWND>,
}

/// Ce que fait `sans_panique` de la bibliothèque (non publique), pour cet essai : une panique ne
/// traverse jamais la procédure que Windows appelle ; `sure` est rendue à sa place.
fn sans_panique<R>(sure: R, f: impl FnOnce() -> R) -> R {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(sure)
}

/// Appelée par `EnumWindows` pour chaque fenêtre.
///
/// # Safety
///
/// `lp` est l'adresse d'une [`Recherche`] vivante, que rien d'autre n'emprunte.
unsafe extern "system" fn examiner(h: HWND, lp: LPARAM) -> BOOL {
    sans_panique(BOOL(0), || {
        // SAFETY: promis par l'appelant (`fenetre`, seul à l'employer).
        let r = unsafe { &mut *(lp.0 as *mut Recherche) };
        let mut pid = 0u32;
        // SAFETY: `pid` est local ; si la fenêtre a disparu, il reste à 0.
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pid != r.pid {
            return BOOL(1);
        }
        let mut tampon = [0u16; 256];
        // SAFETY: un tampon local, donné avec sa taille.
        let n = unsafe { GetWindowTextW(h, &mut tampon) };
        let titre = String::from_utf16_lossy(tampon.get(..n.max(0) as usize).unwrap_or_default());
        if titre == r.titre {
            r.trouvee = Some(h);
            return BOOL(0);
        }
        BOOL(1)
    })
}

/// La fenêtre de ce programme qui porte ce titre.
pub fn fenetre(titre: &str) -> Option<HWND> {
    let mut r = Recherche {
        // SAFETY: simple question, sans pointeur.
        pid: unsafe { GetCurrentProcessId() },
        titre: titre.to_string(),
        trouvee: None,
    };
    // SAFETY: `examiner` n'est appelée que pendant cet appel, et `r`, dont elle reçoit l'adresse,
    // n'est pas touchée d'ici là.
    let _ = unsafe { EnumWindows(Some(examiner), LPARAM(&mut r as *mut Recherche as isize)) };
    r.trouvee
}

/// Le rectangle de la fenêtre (pixels) : gauche, haut, droite, bas.
pub fn rectangle(h: HWND) -> [i32; 4] {
    let mut r = RECT::default();
    // SAFETY: `r` est un RECT local ; si la fenêtre a disparu, l'appel échoue.
    unsafe { GetWindowRect(h, &mut r).expect("rectangle de la fenêtre") };
    [r.left, r.top, r.right, r.bottom]
}

/// L'échelle de l'écran de la fenêtre (1,0 à 96 ppp).
pub fn echelle(h: HWND) -> f32 {
    // SAFETY: simple question ; si la fenêtre a disparu, 0.
    let dpi = unsafe { GetDpiForWindow(h) };
    if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
}

/// Où est chargé ce module (diagnostic : quel OpenGL sert ?).
pub fn module_charge(nom: &str) -> String {
    use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
    let n: Vec<u16> = nom.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `n` finit par un zéro et vit pendant l'appel.
    let Ok(m) = (unsafe { GetModuleHandleW(windows::core::PCWSTR(n.as_ptr())) }) else {
        return "non chargé".into();
    };
    let mut tampon = [0u16; 512];
    // SAFETY: un tampon local, donné avec sa taille ; un module qui ne serait plus chargé donne 0.
    let long = unsafe { GetModuleFileNameW(Some(m), &mut tampon) } as usize;
    String::from_utf16_lossy(tampon.get(..long.min(512)).unwrap_or_default())
}

/// Une photo de la fenêtre (pixels de l'écran) dans `captures/`, pour comprendre un échec :
/// le workflow la garde avec le rapport. Rien n'est capturé hors de la fenêtre de l'essai.
pub fn photographier(h: HWND, nom: &str) {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    let [g, hh, d, b] = rectangle(h);
    let (l, ha) = (d - g, b - hh);
    if l <= 0 || ha <= 0 {
        return;
    }
    let mut px = vec![0u8; (l * ha * 4) as usize];
    // SAFETY: `px` a la place des `l × ha` points de 4 octets que `GetDIBits` y écrit ; ce qui est
    // créé ici (contexte, image) est rendu ici.
    unsafe {
        let ecran = GetDC(None);
        let mem = CreateCompatibleDC(Some(ecran));
        let bmp = CreateCompatibleBitmap(ecran, l, ha);
        let ancien = SelectObject(mem, bmp.into());
        let _ = BitBlt(mem, 0, 0, l, ha, Some(ecran), g, hh, SRCCOPY | CAPTUREBLT);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: l,
                biHeight: -ha,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        // Rendue au contexte d'abord : `GetDIBits` veut une image choisie dans aucun contexte.
        SelectObject(mem, ancien);
        GetDIBits(
            mem,
            bmp,
            0,
            ha as u32,
            Some(px.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, ecran);
    }
    for p in px.chunks_mut(4) {
        if let [bleu, _, rouge, opacite] = p {
            std::mem::swap(bleu, rouge);
            *opacite = 255;
        }
    }
    let dossier = std::path::Path::new("captures");
    let _ = std::fs::create_dir_all(dossier);
    if let Some(img) = image::RgbaImage::from_raw(l as u32, ha as u32, px) {
        let _ = img.save(dossier.join(format!("{nom}.png")));
    }
}
