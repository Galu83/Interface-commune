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
#![allow(
    clippy::let_underscore_must_use,
    reason = "un appel de Windows qui échoue se voit à ce que l'essai vérifie ensuite"
)]
#![allow(clippy::print_stdout, reason = "l'essai dit ce qu'il fait")]
// Pourquoi c'est sûr : les appels Windows de ce fichier ne reçoivent que des structures locales
// bien remplies et des poignées qu'il vient d'ouvrir.
#![allow(
    unsafe_code,
    reason = "la station, le bureau et le presse-papiers passent par Windows"
)]

use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Context, Event, Id, Key, Modifiers, RawInput, TextEdit};
use interface_commune::presse_papiers;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, WAIT_OBJECT_0};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::System::StationsAndDesktops::{
    CreateDesktopW, CreateWindowStationW, DESKTOP_CONTROL_FLAGS, GetProcessWindowStation,
    GetUserObjectInformationW, SetProcessWindowStation, UOI_NAME,
};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, GetExitCodeProcess, PROCESS_INFORMATION, STARTUPINFOW,
    TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::IsHungAppWindow;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

#[path = "presse_papiers_station/fournisseur.rs"]
mod fournisseur;
#[path = "presse_papiers_station/presse.rs"]
mod presse;

use fournisseur::Fournisseur;
use presse::{lire_texte, ouvert, poser_image_4k, poser_texte};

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
    let dossier = std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
        .join(".local")
        .join("essais");
    std::fs::create_dir_all(&dossier).expect("dossier des essais");
    let rapport = dossier.join(format!("{nom}.txt"));
    let sortie = lancer_dans_une_station(&nom, &rapport);
    println!("{}", std::fs::read_to_string(&rapport).unwrap_or_default());
    let _ = std::fs::remove_file(&rapport);

    // SAFETY: simple question.
    let apres = unsafe { GetClipboardSequenceNumber() };
    // Sans montrer ce qu'on y lit : c'est peut-être à quelqu'un d'autre.
    assert!(lire_texte().as_deref() == Some(TEMOIN), "le témoin a changé");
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
    let ici = String::from_utf16_lossy(texte.get(..fin).unwrap_or_default());
    assert!(
        nom.starts_with("essai-") && ici == nom,
        "mauvaise station : le presse-papiers n'est pas touché"
    );
}

fn essais(nom: &str, r: &mut Rapport) {
    garde(nom);
    r.noter("dans la station de l'essai".into());
    let mut b = Banc::new(nom);
    copier_coller_couper(&mut b, r);
    coller_un_texte_d_ailleurs(&mut b, r);
    coller_un_texte_promis(&mut b, r);
    coller_d_un_programme_lent(&mut b, r);
    rien_d_un_programme_trop_lent(&mut b, r);
    rien_d_une_image(&mut b, r);
    rien_d_un_programme_fige(&mut b, r);
    r.noter("tout est bon".into());
}

/// Étape 1 : copier d'un champ vers les autres logiciels, couper, puis coller.
fn copier_coller_couper(b: &mut Banc, r: &mut Rapport) {
    b.textes[0] = "aller é😀".into();
    b.image(vec![touche(Key::A, CTRL), touche(Key::C, CTRL)]);
    b.jusqu_a("la copie arrive dans Windows", |_| {
        lire_texte().as_deref() == Some("aller é😀")
    });
    b.textes[0].clear();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte revient", |b| b.textes[0] == "aller é😀");
    b.image(vec![touche(Key::A, CTRL), touche(Key::X, CTRL)]);
    assert!(b.textes[0].is_empty(), "coupé, le texte est encore là");
    r.noter(format!(
        "copier, coller, couper : oui (pire image {:?})",
        b.pire()
    ));
}

/// Étape 2 : un texte d'un autre logiciel, avec ses fins de ligne.
fn coller_un_texte_d_ailleurs(b: &mut Banc, r: &mut Rapport) {
    garde(&b.station);
    poser_texte("un\r\ndeux").expect("texte posé");
    b.choisir(1);
    b.image(vec![touche(Key::Insert, Modifiers::SHIFT)]);
    b.jusqu_a("le texte venu d'ailleurs", |b| b.textes[1] == "un\ndeux");
    r.noter(format!(
        "coller un texte d'ailleurs : oui (pire image {:?})",
        b.pire()
    ));
}

/// Étape 3 : le presse-papiers tenu par ce programme même, qui ne fournit le texte qu'au moment où on le
/// lit (KVMSoft, pour une copie venue de l'autre PC).
fn coller_un_texte_promis(b: &mut Banc, r: &mut Rapport) {
    b.vider();
    let nous = Fournisseur::new(&b.station, 0);
    let debut = Instant::now();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte promis par nous", |b| b.textes[1] == "promis");
    r.noter(format!(
        "coller un texte promis par nous-mêmes : {:?} (pire image {:?})",
        debut.elapsed(),
        b.pire()
    ));
    drop(nous);
}

/// Étape 4 : un programme qui met 1 s à répondre : collé, sans figer.
fn coller_d_un_programme_lent(b: &mut Banc, r: &mut Rapport) {
    b.vider();
    let lent = Fournisseur::new(&b.station, 1_000);
    let debut = Instant::now();
    b.image(vec![touche(Key::V, CTRL)]);
    b.jusqu_a("le texte d'un programme lent", |b| b.textes[1] == "promis");
    r.noter(format!(
        "programme qui répond en 1 s : collé après {:?} (pire image {:?})",
        debut.elapsed(),
        b.pire()
    ));
    drop(lent);
}

/// Étape 5 : un programme qui met 2 s et plus : rien n'est collé, rien ne fige.
fn rien_d_un_programme_trop_lent(b: &mut Banc, r: &mut Rapport) {
    b.vider();
    let lent = Fournisseur::new(&b.station, 2_200);
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(3_000);
    assert!(b.textes[1].is_empty(), "collé trop tard");
    r.noter(format!(
        "programme qui répond en 2,2 s : rien de collé (pire image {:?})",
        b.pire()
    ));
    drop(lent);
}

/// Étape 6 : une image en 4K, sans texte : rien à lire.
fn rien_d_une_image(b: &mut Banc, r: &mut Rapport) {
    b.vider();
    garde(&b.station);
    poser_image_4k().expect("image posée");
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(300);
    assert!(b.textes[1].is_empty(), "collé d'une image");
    r.noter(format!("image en 4K : rien de collé (pire image {:?})", b.pire()));
}

/// Étape 7 : un programme figé depuis longtemps : il n'est pas lu, et le presse-papiers reste libre.
fn rien_d_un_programme_fige(b: &mut Banc, r: &mut Rapport) {
    b.vider();
    let fige = Fournisseur::fige(&b.station);
    b.laisser(7_000);
    // SAFETY: simple question sur une fenêtre de l'essai.
    let vu_fige = unsafe { IsHungAppWindow(HWND(fige.fenetre as *mut _)) }.as_bool();
    b.image(vec![touche(Key::V, CTRL)]);
    b.laisser(300);
    let libre = ouvert(|| ()).is_some();
    assert!(b.textes[1].is_empty(), "collé d'un programme figé");
    r.noter(format!(
        "programme figé : vu par Windows {vu_fige}, presse-papiers libre {libre} (pire image {:?})",
        b.pire()
    ));
    assert_eq!(vu_fige, libre, "figé et vu, le presse-papiers doit rester libre");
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
        panic!("{quoi} : jamais arrivé");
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
