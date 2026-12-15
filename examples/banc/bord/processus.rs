//! Le processus de `demo` et ses fils : leur temps de processeur.

use windows::Win32::Foundation::{
    CloseHandle, ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, FILETIME, HANDLE,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;
use windows::core::{Error, HRESULT};

use super::Mesure;

/// Pourquoi Windows n'a pas donné cette mesure.
fn refus(quoi: &str, e: &Error) -> String {
    format!("{quoi} (erreur 0x{:08X})", e.code().0)
}

/// Le temps de processeur (noyau et utilisateur) du processus, en secondes.
pub fn processeur(h: HANDLE) -> Mesure<f64> {
    let (mut a, mut b, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: poignée du processus lancé par le banc ; structures locales.
    unsafe { GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) }
        .map_err(|e| refus("temps de processeur non lu", &e))?;
    let t = |f: FILETIME| ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7;
    Ok(t(k) + t(u))
}

/// Un fil d'un processus : son numéro, son nom (celui que Rust lui donne), son temps de
/// processeur (secondes) et ses cycles.
pub struct Fil {
    pub id: u32,
    pub nom: String,
    pub temps: f64,
    pub cycles: u64,
}

/// Les fils du processus `pid`, avec leur temps de processeur : tous, ou une erreur (un fil
/// manquant passerait pour « aucun fil de plus », C-131). Un fil fini depuis l'instantané n'en est
/// plus un.
pub fn fils(pid: u32) -> Mesure<Vec<Fil>> {
    // SAFETY: instantané rendu par `fils_de`, qui ne fait que le parcourir.
    let vue = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }
        .map_err(|e| refus("liste des fils non lue", &e))?;
    let tous = fils_de(vue, pid);
    // SAFETY: l'instantané pris ci-dessus, rendu une seule fois.
    let _ = unsafe { CloseHandle(vue) };
    tous.and_then(|t| {
        if t.is_empty() {
            Err("liste des fils vide : le processus est fini, ou pas lu".into())
        } else {
            Ok(t)
        }
    })
}

/// Les fils de `pid` dans cet instantané.
fn fils_de(vue: HANDLE, pid: u32) -> Mesure<Vec<Fil>> {
    let mut tous = Vec::new();
    let fini = |r: windows::core::Result<()>| match r {
        Ok(()) => Ok(false),
        Err(e) if e.code() == HRESULT::from_win32(ERROR_NO_MORE_FILES.0) => Ok(true),
        Err(e) => Err(refus("liste des fils coupée", &e)),
    };
    let mut e = THREADENTRY32 {
        dwSize: size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    // SAFETY: instantané vivant ; structure locale de la bonne taille.
    let mut dernier = fini(unsafe { Thread32First(vue, &mut e) })?;
    while !dernier {
        if e.th32OwnerProcessID == pid
            && let Some(f) = un_fil(e.th32ThreadID)?
        {
            tous.push(f);
        }
        // SAFETY: comme au premier.
        dernier = fini(unsafe { Thread32Next(vue, &mut e) })?;
    }
    Ok(tous)
}

/// Le fil `id` ; `None` s'il est fini.
fn un_fil(id: u32) -> Mesure<Option<Fil>> {
    // SAFETY: simple demande ; la poignée est rendue plus bas, une seule fois.
    let f = match unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, id) } {
        Ok(f) => f,
        Err(e) if e.code() == HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) => return Ok(None),
        Err(e) => return Err(refus("un fil non lu", &e)),
    };
    let (mut a, mut b, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let mut cycles = 0u64;
    // SAFETY: poignée ouverte ci-dessus ; structures locales ; le nom est copié, puis rendu à
    // Windows une seule fois.
    let (temps, tours, nom) = unsafe {
        let temps = GetThreadTimes(f, &mut a, &mut b, &mut k, &mut u);
        let tours = QueryThreadCycleTime(f, &mut cycles);
        let nom = GetThreadDescription(f).map(|p| {
            let n = p.to_string();
            let _ =
                windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(p.0.cast())));
            n
        });
        let _ = CloseHandle(f);
        (temps, tours, nom)
    };
    temps.map_err(|e| refus("temps d'un fil non lu", &e))?;
    tours.map_err(|e| refus("cycles d'un fil non lus", &e))?;
    let nom = nom
        .map_err(|e| refus("nom d'un fil non lu", &e))?
        .map_err(|e| format!("nom d'un fil illisible ({e})"))?;
    let t = |f: FILETIME| ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7;
    Ok(Some(Fil {
        id,
        nom: if nom.is_empty() { "sans nom".into() } else { nom },
        temps: t(k) + t(u),
        cycles,
    }))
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
