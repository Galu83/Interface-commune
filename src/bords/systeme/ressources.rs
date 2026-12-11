//! Ce que le processus tient (diagnostic des fuites) : mémoire privée, objets USER et GDI,
//! poignées.

use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::Threading::{
    GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources, GetProcessHandleCount,
};

use crate::bords::ignorer::ignorer;

/// Ce que le processus tient en ce moment, pour chercher une fuite : la mémoire privée (celle
/// que le Gestionnaire des tâches montre), les objets USER (fenêtres, menus…) et GDI, les
/// poignées. Chaque nombre vaut 0 si Windows ne l'a pas donné.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ressources {
    /// La mémoire privée (octets) : `PROCESS_MEMORY_COUNTERS_EX::PrivateUsage`.
    pub memoire_privee: u64,
    /// Le nombre d'objets USER.
    pub objets_user: u32,
    /// Le nombre d'objets GDI.
    pub objets_gdi: u32,
    /// Le nombre de poignées ouvertes.
    pub poignees: u32,
}

/// Voir [`Ressources`] : une mesure, maintenant, sans attente.
pub fn ressources() -> Ressources {
    // SAFETY: pseudo-poignée du processus courant : rien à fermer, toujours valable.
    let moi = unsafe { GetCurrentProcess() };
    let mut m = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    // SAFETY: `m` est une structure locale de la taille annoncée dans `cb` ; Windows accepte la
    // forme étendue sous le pointeur de la forme simple (son début est le même).
    let memoire = unsafe { GetProcessMemoryInfo(moi, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), m.cb) };
    let mut poignees = 0u32;
    // SAFETY: un entier local ; pseudo-poignée du processus courant.
    ignorer(
        unsafe { GetProcessHandleCount(moi, &mut poignees) },
        "refusé : le nombre reste à 0",
    );
    // SAFETY: simple question sur le processus courant (pseudo-poignée).
    let objets_user = unsafe { GetGuiResources(moi, GR_USEROBJECTS) };
    // SAFETY: simple question sur le processus courant (pseudo-poignée).
    let objets_gdi = unsafe { GetGuiResources(moi, GR_GDIOBJECTS) };
    Ressources {
        memoire_privee: memoire.map_or(0, |()| m.PrivateUsage as u64),
        objets_user,
        objets_gdi,
        poignees,
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Windows répond : ce programme d'essai tient de la mémoire et des poignées.
    #[test]
    fn windows_dit_ce_que_le_processus_tient() {
        let r = ressources();
        assert!(r.memoire_privee > 0 && r.poignees > 0, "{r:?}");
    }
}
