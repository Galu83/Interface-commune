//! Essai de faisabilité du banc des vérifications « à la main » (docs/A-LA-MAIN.md) : `demo`
//! lancé dans une station de fenêtres à part, piloté par messages, **jamais sur le bureau de
//! l'utilisateur**.
//!
//! Lancement : `banc <dossier d'essais>` ; `demo.exe` est pris à côté de ce programme. Construit
//! par la CI avec les exemples, jamais lancé par elle.
//!
//! 1. crée une station (nom tiré au hasard) et son bureau ; vérifie leurs noms ; sinon rien
//!    n'est lancé ;
//! 2. y lance `demo --compteurs <dossier>/compteurs.txt` ;
//! 3. y relance ce programme en « pilote », qui vérifie la station, trouve la fenêtre cachée de
//!    l'icône et lui poste le message de rappel (clic gauche, puis clic droit) ;
//! 4. compte, sur le bureau d'où il est lancé, les fenêtres de `demo` (il en faut zéro) ;
//! 5. arrête `demo` par son handle et ferme le bureau et la station, même en échec.
//!
//! Premier essai : `CreateWindowStationW` refusé (accès refusé) sur un PC où le programme tourne
//! sans élévation ; rien n'a donc été lancé. Il marche sur GitHub (`presse_papiers_station`).

#![cfg_attr(not(windows), allow(missing_docs, reason = "rien hors de Windows"))]
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "un essai de faisabilité : tout échec l'arrête"
)]
#![allow(
    clippy::let_underscore_must_use,
    reason = "un appel de Windows qui échoue se voit à ce que l'essai relève ensuite"
)]
#![allow(clippy::print_stdout, reason = "l'essai dit ce qu'il fait")]
#![allow(
    unsafe_code,
    reason = "la station, le bureau et les messages passent par Windows"
)]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    banc::principal();
}

#[cfg(windows)]
mod banc {
    use std::hash::{BuildHasher, RandomState};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
    use windows::Win32::System::StationsAndDesktops::{
        CloseDesktop, CloseWindowStation, CreateDesktopW, CreateWindowStationW, DESKTOP_CONTROL_FLAGS,
        GetProcessWindowStation, GetThreadDesktop, GetUserObjectInformationW, HDESK, HWINSTA,
        SetProcessWindowStation, UOI_NAME,
    };
    use windows::Win32::System::Threading::{
        CreateProcessW, GetCurrentThreadId, GetExitCodeProcess, PROCESS_INFORMATION, STARTUPINFOW,
        TerminateProcess, WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowW, GetClassNameW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        IsWindowVisible, PostMessageW, WM_APP,
    };
    use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

    /// `GENERIC_ALL` : tous les droits, sur la station que l'essai vient de créer.
    const TOUS_LES_DROITS: u32 = 0x1000_0000;
    /// Le message de rappel de l'icône seule (`decodage::WM_ICONE`) et son numéro (`ID_ICONE`).
    const WM_ICONE: u32 = WM_APP + 1;
    const ID_ICONE: isize = 1;

    pub fn principal() {
        let mots: Vec<String> = std::env::args().collect();
        match mots.as_slice() {
            [_, role, station, bureau, pid, rapport] if role == "pilote" => {
                let pid = pid.parse().expect("pid");
                std::process::exit(pilote(station, bureau, pid, Path::new(rapport)));
            }
            [_, dossier] => dehors(Path::new(dossier)),
            _ => println!("banc <dossier d'essais>"),
        }
    }

    // --- Le programme lancé par l'utilisateur : station, bureau, demo, et le relevé chez lui. ---

    /// Ferme tout ce qui a été ouvert, même en échec : `demo` par son handle, puis le bureau et
    /// la station.
    struct Garde {
        demo: Option<PROCESS_INFORMATION>,
        bureau: Option<HDESK>,
        station: Option<HWINSTA>,
    }

    impl Drop for Garde {
        fn drop(&mut self) {
            // SAFETY: poignées ouvertes par cet essai, fermées une seule fois.
            unsafe {
                if let Some(p) = self.demo.take() {
                    let _ = TerminateProcess(p.hProcess, 0);
                    let _ = WaitForSingleObject(p.hProcess, 5_000);
                    let _ = CloseHandle(p.hThread);
                    let _ = CloseHandle(p.hProcess);
                    println!("demo arrêté par son handle");
                }
                if let Some(b) = self.bureau.take() {
                    println!("bureau fermé : {:?}", CloseDesktop(b).is_ok());
                }
                if let Some(s) = self.station.take() {
                    println!("station fermée : {:?}", CloseWindowStation(s).is_ok());
                }
            }
        }
    }

    fn dehors(dossier: &Path) {
        let depart = Instant::now();
        let ici = format!("{}\\{}", nom_station_courante(), nom_bureau_courant());
        println!("lancé depuis : {ici}");
        let avant = fenetres(|_, classe, _| classe.starts_with("Exemple-interface-commune"));
        println!(
            "avant : {} fenêtre(s) de l'exemple chez l'utilisateur",
            avant.len()
        );

        let nom = format!("banc-{:016x}", RandomState::new().hash_one(std::process::id()));
        let mut garde = Garde {
            demo: None,
            bureau: None,
            station: None,
        };
        // SAFETY: la station et le bureau neufs restent ouverts jusqu'à la fin (la garde) ; la
        // station d'origine est remise tout de suite.
        let station = unsafe { CreateWindowStationW(&HSTRING::from(nom.as_str()), 0, TOUS_LES_DROITS, None) };
        let station = match station {
            Ok(s) => s,
            Err(e) => {
                println!("station refusée ({e}) : rien n'est lancé");
                return;
            }
        };
        garde.station = Some(station);
        // SAFETY: voir ci-dessus.
        unsafe {
            let origine = GetProcessWindowStation().expect("station d'origine");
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
            garde.bureau = Some(bureau.expect("bureau neuf : rien n'est lancé"));
        }
        // Les noms, relus sur les poignées, avant tout lancement.
        let lus = (
            nom_objet(HANDLE(garde.station.expect("station").0)),
            nom_objet(HANDLE(garde.bureau.expect("bureau").0)),
        );
        assert!(
            lus.0 == nom && lus.1 == "bureau" && nom.starts_with("banc-"),
            "noms inattendus {lus:?} : rien n'est lancé"
        );
        let ou = format!("{nom}\\bureau");
        println!("station et bureau vérifiés : {ou}");
        suite(dossier, garde, &nom, "bureau", &ou, depart);
    }

    fn suite(dossier: &Path, mut garde: Garde, station: &str, bureau: &str, ou: &str, depart: Instant) {
        let exe = std::env::current_exe().expect("ce programme");
        let demo = exe.with_file_name("demo.exe");
        let compteurs = dossier.join("compteurs.txt");
        let p = lancer(
            &format!("\"{}\" --compteurs \"{}\"", demo.display(), compteurs.display()),
            ou,
        );
        let pid = p.dwProcessId;
        garde.demo = Some(p);
        println!(
            "+{:>4.1} s demo lancé (pid {pid})",
            depart.elapsed().as_secs_f32()
        );
        std::thread::sleep(Duration::from_secs(6));
        releve_chez_l_utilisateur(pid, depart);

        let rapport = dossier.join("pilote.txt");
        let pilote = lancer(
            &format!(
                "\"{}\" pilote {station} {bureau} {pid} \"{}\"",
                exe.display(),
                rapport.display()
            ),
            ou,
        );
        println!("+{:>4.1} s pilote lancé", depart.elapsed().as_secs_f32());
        // SAFETY: poignées rendues par CreateProcessW, fermées ici.
        let code = unsafe {
            let fini = WaitForSingleObject(pilote.hProcess, 120_000) == WAIT_OBJECT_0;
            let mut code = u32::MAX;
            if fini {
                let _ = GetExitCodeProcess(pilote.hProcess, &mut code);
            } else {
                let _ = TerminateProcess(pilote.hProcess, 99);
                let _ = WaitForSingleObject(pilote.hProcess, 5_000);
            }
            let _ = CloseHandle(pilote.hThread);
            let _ = CloseHandle(pilote.hProcess);
            code
        };
        println!(
            "+{:>4.1} s pilote fini (code {code})",
            depart.elapsed().as_secs_f32()
        );
        // Une ligne de compteurs de plus après le dernier geste.
        std::thread::sleep(Duration::from_secs(6));
        releve_chez_l_utilisateur(pid, depart);
        // SAFETY: simple question sur le processus de demo, encore ouvert.
        let vivant = garde
            .demo
            .as_ref()
            .is_some_and(|p| unsafe { WaitForSingleObject(p.hProcess, 0) } != WAIT_OBJECT_0);
        println!("demo encore en marche : {vivant}");
        println!(
            "--- pilote ---\n{}",
            std::fs::read_to_string(&rapport).unwrap_or_default()
        );
        println!(
            "--- compteurs ---\n{}",
            std::fs::read_to_string(&compteurs).unwrap_or_default()
        );
        drop(garde);
    }

    fn releve_chez_l_utilisateur(pid: u32, depart: Instant) {
        let chez_lui = fenetres(|p, _, _| p == pid);
        println!(
            "+{:>4.1} s chez l'utilisateur : {} fenêtre(s) du pid de demo",
            depart.elapsed().as_secs_f32(),
            chez_lui.len()
        );
    }

    fn lancer(ligne: &str, ou: &str) -> PROCESS_INFORMATION {
        let mut ligne: Vec<u16> = ligne.encode_utf16().chain([0]).collect();
        let mut ou: Vec<u16> = ou.encode_utf16().chain([0]).collect();
        let depart = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(ou.as_mut_ptr()),
            ..Default::default()
        };
        let mut p = PROCESS_INFORMATION::default();
        // SAFETY: textes terminés par zéro et structures vivantes pendant l'appel.
        unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(ligne.as_mut_ptr())),
                None,
                None,
                false,
                Default::default(),
                None,
                PCWSTR::null(),
                &depart,
                &mut p,
            )
            .expect("lancement");
        }
        p
    }

    // --- Le pilote, né dans la station : lui seul poste les gestes. ---

    fn pilote(station: &str, bureau_voulu: &str, pid: u32, rapport: &Path) -> i32 {
        let mut r = Rapport {
            fichier: rapport.to_path_buf(),
            lignes: Vec::new(),
            depart: Instant::now(),
        };
        let ici = nom_station_courante();
        let bureau = nom_bureau_courant();
        let a_part = station.starts_with("banc-") && bureau_voulu == "bureau";
        if !(a_part && ici == station && bureau == bureau_voulu) {
            r.noter(format!("mauvaise station ({ici}\\{bureau}) : aucun geste"));
            return 2;
        }
        r.noter(format!("dans {ici}\\{bureau}"));
        // SAFETY: simple recherche, sur ce bureau.
        let barre = unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.is_ok();
        r.noter(format!(
            "barre des tâches (Shell_TrayWnd) ici : {barre} ; sans elle, Shell_NotifyIcon échoue"
        ));
        decrire(&mut r, pid, "au départ");
        let cachee = fenetres(|p, classe, _| p == pid && classe == "Exemple-interface-commune-principal");
        let Some(&(h, _, _)) = cachee.first() else {
            r.noter("fenêtre cachée de l'icône : introuvable".into());
            return 1;
        };
        r.noter(format!(
            "fenêtre cachée de l'icône : trouvée ({:#x})",
            h.0 as usize
        ));
        let point = WPARAM(800 | (600 << 16));
        let poster = |evenement: isize| {
            // SAFETY: fenêtre de ce bureau, message sans pointeur.
            unsafe { PostMessageW(Some(h), WM_ICONE, point, LPARAM(evenement | (ID_ICONE << 16))) }.is_ok()
        };
        // Clic gauche : WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT.
        let ok = [0x0201, 0x0202, 0x0400].map(poster);
        r.noter(format!("clic gauche posté : {ok:?}"));
        std::thread::sleep(Duration::from_secs(7));
        decrire(&mut r, pid, "après le clic gauche");
        // Clic droit : WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU.
        let ok = [0x0204, 0x0205, 0x007B].map(poster);
        r.noter(format!("clic droit posté : {ok:?}"));
        std::thread::sleep(Duration::from_secs(7));
        decrire(&mut r, pid, "après le clic droit");
        0
    }

    fn decrire(r: &mut Rapport, pid: u32, quand: &str) {
        let toutes = fenetres(|p, _, _| p == pid);
        let visibles: Vec<String> = toutes
            .iter()
            .filter(|(h, _, _)| {
                // SAFETY: simple question.
                unsafe { IsWindowVisible(*h) }.as_bool()
            })
            .map(|(h, classe, titre)| {
                let mut rect = Default::default();
                // SAFETY: RECT local.
                let _ = unsafe { GetWindowRect(*h, &mut rect) };
                format!(
                    "« {titre} » [{classe}] {}x{}",
                    rect.right - rect.left,
                    rect.bottom - rect.top
                )
            })
            .collect();
        r.noter(format!(
            "{quand} : {} fenêtre(s) de demo, {} visible(s) {visibles:?}",
            toutes.len(),
            visibles.len()
        ));
    }

    struct Rapport {
        fichier: PathBuf,
        lignes: Vec<String>,
        depart: Instant,
    }

    impl Rapport {
        fn noter(&mut self, ligne: String) {
            self.lignes
                .push(format!("+{:>4.1} s {ligne}", self.depart.elapsed().as_secs_f32()));
            let _ = std::fs::write(&self.fichier, self.lignes.join("\n"));
        }
    }

    // --- Communs ---

    /// Les fenêtres de premier niveau du bureau de ce fil qui passent `garder(pid, classe, titre)`.
    fn fenetres(garder: impl Fn(u32, &str, &str) -> bool) -> Vec<(HWND, String, String)> {
        let mut toutes: Vec<HWND> = Vec::new();
        unsafe extern "system" fn une(h: HWND, l: LPARAM) -> BOOL {
            // SAFETY: `l` est l'adresse du Vec ci-dessus, vivant pendant EnumWindows.
            unsafe { (*(l.0 as *mut Vec<HWND>)).push(h) };
            BOOL(1)
        }
        // SAFETY: le rappel ne fait que remplir le Vec local.
        let _ = unsafe { EnumWindows(Some(une), LPARAM(&mut toutes as *mut Vec<HWND> as isize)) };
        toutes
            .into_iter()
            .filter_map(|h| {
                let mut pid = 0u32;
                let mut c = [0u16; 256];
                let mut t = [0u16; 256];
                // SAFETY: tampons locaux.
                let (nc, nt) = unsafe {
                    GetWindowThreadProcessId(h, Some(&mut pid));
                    (GetClassNameW(h, &mut c), GetWindowTextW(h, &mut t))
                };
                let classe = String::from_utf16_lossy(c.get(..nc.max(0) as usize).unwrap_or_default());
                let titre = String::from_utf16_lossy(t.get(..nt.max(0) as usize).unwrap_or_default());
                garder(pid, &classe, &titre).then_some((h, classe, titre))
            })
            .collect()
    }

    fn nom_objet(h: HANDLE) -> String {
        let mut texte = [0u16; 256];
        let mut octets = 0u32;
        // SAFETY: un tableau local, dont la taille est donnée en octets.
        let _ = unsafe {
            GetUserObjectInformationW(
                h,
                UOI_NAME,
                Some(texte.as_mut_ptr().cast()),
                size_of_val(&texte) as u32,
                Some(&mut octets),
            )
        };
        let fin = texte.iter().position(|u| *u == 0).unwrap_or(0);
        String::from_utf16_lossy(texte.get(..fin).unwrap_or_default())
    }

    fn nom_station_courante() -> String {
        // SAFETY: poignée de ce processus, non fermée (elle ne doit pas l'être).
        let s = unsafe { GetProcessWindowStation() }.expect("station courante");
        nom_objet(HANDLE(s.0))
    }

    fn nom_bureau_courant() -> String {
        // SAFETY: poignée de ce fil, non fermée (elle ne doit pas l'être).
        let b = unsafe { GetThreadDesktop(GetCurrentThreadId()) }.expect("bureau courant");
        nom_objet(HANDLE(b.0))
    }
}
