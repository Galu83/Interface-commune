//! Le processus de `demo` et ses fils : leur temps de processeur.

use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::Threading::{
    GetProcessTimes, GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;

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
