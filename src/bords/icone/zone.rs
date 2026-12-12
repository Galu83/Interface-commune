//! La zone des icônes (bloc M) : **le seul moteur** des icônes près de l'horloge. Une fenêtre
//! cachée, ses icônes (`Shell_NotifyIcon`), leurs rappels, leur remise quand l'Explorateur
//! redémarre, les notifications, le menu gris de Windows. `zone::Zone` (plusieurs icônes,
//! la boucle du logiciel) et `horloge::Horloge` (l'icône seule, la boucle de la bibliothèque)
//! s'en servent tous les deux.
//!
//! L'icône seule d'`Horloge` garde son numéro (`uID` 1, sans GUID : C-09) ; les icônes d'une
//! zone gardent leur GUID stable. D'où [`Ident`].
//!
//! Ici, la fenêtre cachée et ses messages (gestes, fin de session, procédure de plus) ; les
//! icônes sont dans `zone/icones.rs`, le menu gris dans `zone/menu.rs`.

mod icones;
mod menu;

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetCursorPos, GetWindowLongPtrW, RegisterWindowMessageW,
    SetWindowLongPtrW, WM_DISPLAYCHANGE,
};
use windows::core::HSTRING;

use super::decodage::{EvenementZone, FinDeSession, Message};
use crate::bords::fenetres::supervision::cause_de_panique;
use crate::bords::ignorer::ignorer;
use crate::bords::systeme::apparence::{EcouteDeWindows, ecouter_windows, message_de_windows};
use crate::bords::systeme::cachee::{ClasseDejaLa, fenetre_cachee};
use crate::place::icone_de_repli;
pub(crate) use icones::Ident;
use icones::{Posee, rect_icone};

/// Ce que le logiciel fait de la fin de session ([`Zone::sur_fin_de_session`]).
type SurFinDeSession = Box<dyn FnMut(&FinDeSession)>;

/// Une procédure de plus, appelée **avant** celle de la zone pour chaque message de sa fenêtre
/// (sauf pendant son propre appel) : `Some(résultat)` si elle l'a traité. C'est par elle que
/// l'icône seule d'`Horloge` reçoit ses messages (commandes, menu de secours, arguments…).
pub(crate) type Complement = Box<dyn FnMut(HWND, u32, WPARAM, LPARAM) -> Option<LRESULT>>;

/// Ce que partagent la zone et la procédure de sa fenêtre (même fil).
#[derive(Default)]
struct Partage {
    evenements: VecDeque<EvenementZone>,
    /// Le message de rappel de chaque icône d'une zone → son identifiant et son GUID.
    rappels: BTreeMap<u32, (String, Ident)>,
    taskbar_created: u32,
    /// L'Explorateur a redémarré : toutes les icônes sont à remettre.
    a_remettre: bool,
    /// La session se ferme (lu par [`Zone::fin_de_session`]).
    fin_de_session: Option<FinDeSession>,
    /// Ce que le logiciel fait tout de suite de la fin de session ([`Zone::sur_fin_de_session`]).
    sur_fin_de_session: Option<SurFinDeSession>,
    /// La procédure de plus ([`Complement`]).
    complement: Option<Complement>,
}

/// Plusieurs icônes près de l'horloge, sur le fil qui l'a créée (voir `zone`).
pub struct Zone {
    fenetre: HWND,
    graine: String,
    programme: String,
    taskbar_created: u32,
    icones: BTreeMap<String, Posee>,
    partage: Box<RefCell<Partage>>,
    /// La fenêtre est déjà détruite ([`Zone::detruire`]).
    detruite: bool,
    /// Sa fenêtre de premier niveau reçoit les changements de réglage diffusés par Windows :
    /// le thème est relu sur ces messages (`apparence::message_de_windows`), plus à heure fixe.
    _ecoute: EcouteDeWindows,
}

impl Zone {
    /// Crée la fenêtre cachée des icônes sur ce fil. `nom` : le nom court du logiciel (sa
    /// classe de fenêtre en est tirée) ; `graine` : ce qui rend ses GUID uniques (gardée d'une
    /// version à l'autre, pour que Windows retienne les icônes montrées).
    pub fn creer(nom: &str, graine: &str) -> Result<Zone, String> {
        let classe = HSTRING::from(format!("{nom}-icones"));
        // Déjà enregistrée (une deuxième zone dans le même programme) : sans conséquence.
        Zone::avec_classe(&classe, &classe, ClasseDejaLa::Reprendre, graine)
    }

    /// Crée la fenêtre cachée sous cette classe et ce titre (l'icône seule d'`Horloge` : la
    /// classe de l'instance unique, qu'une deuxième instance retrouve).
    pub(crate) fn avec_classe(
        classe: &HSTRING,
        titre: &HSTRING,
        deja: ClasseDejaLa,
        graine: &str,
    ) -> Result<Zone, String> {
        let programme = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Pas `HWND_MESSAGE` : elle doit recevoir « TaskbarCreated », diffusé aux seules
        // fenêtres ordinaires.
        let fenetre = fenetre_cachee(classe, titre, procedure, deja)?;
        // SAFETY: nom constant ; « TaskbarCreated » est diffusé quand l'Explorateur redémarre.
        let taskbar_created = unsafe { RegisterWindowMessageW(windows::core::w!("TaskbarCreated")) };
        let partage = Box::new(RefCell::new(Partage {
            taskbar_created,
            ..Default::default()
        }));
        // SAFETY: fenêtre de ce fil ; l'adresse de `partage` (dans une boîte, donc fixe)
        // reste valable jusqu'à `detruire` (ou `Drop`), qui la remet à 0 avant de détruire la
        // fenêtre.
        unsafe {
            SetWindowLongPtrW(
                fenetre,
                GWLP_USERDATA,
                &*partage as *const RefCell<Partage> as isize,
            )
        };
        Ok(Zone {
            fenetre,
            graine: graine.into(),
            programme,
            taskbar_created,
            icones: BTreeMap::new(),
            partage,
            detruite: false,
            _ecoute: ecouter_windows(),
        })
    }

    /// La fenêtre cachée (son adresse) : pour y poster des messages, par exemple.
    pub fn fenetre(&self) -> isize {
        self.fenetre.0 as isize
    }

    pub(crate) fn hwnd(&self) -> HWND {
        self.fenetre
    }

    /// Le message « TaskbarCreated » (l'Explorateur a redémarré), 0 si Windows l'a refusé.
    pub(crate) fn taskbar_created(&self) -> u32 {
        self.taskbar_created
    }

    /// Les identifiants des icônes posées.
    pub fn icones(&self) -> impl Iterator<Item = &str> {
        self.icones.keys().map(String::as_str)
    }

    /// Les gestes et clics de notification reçus depuis le dernier appel, dans l'ordre. À
    /// appeler après chaque `DispatchMessageW` de la boucle du logiciel. Remet aussi les
    /// icônes si l'Explorateur a redémarré.
    pub fn evenements(&mut self) -> Vec<EvenementZone> {
        self.remettre_si_besoin();
        match self.partage.try_borrow_mut() {
            Ok(mut p) => p.evenements.drain(..).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Le geste reçu par le message de rappel de l'icône `id` (posée par
    /// [`Zone::poser_hicon`]), décodé comme ceux de [`Zone::evenements`].
    pub(crate) fn lire_rappel(&self, id: &str, wp: WPARAM, lp: LPARAM) -> Option<EvenementZone> {
        decoder(self.fenetre, id, self.icones.get(id)?.ident, wp, lp)
    }

    /// Ce que le logiciel fait **tout de suite** quand la session Windows se ferme
    /// ([`FinDeSession`]) : `f` est appelée par la procédure de la fenêtre cachée, sur ce fil,
    /// pendant `WM_ENDSESSION`, et Windows attend son retour. C'est là qu'il faut enregistrer
    /// ce qui ne l'est pas encore (rapidement : l'arrêt n'attend que quelques secondes), sans
    /// rien ouvrir ni attendre l'utilisateur. Remplace la fonction précédente, s'il y en avait
    /// une.
    ///
    /// `f` s'exécute pendant `DispatchMessageW` : elle ne touche pas à la zone (qui est
    /// empruntée par la boucle du logiciel) ; elle appelle ce que le logiciel partage déjà
    /// avec sa boucle (un `Rc<RefCell<…>>`, un fichier à écrire…).
    pub fn sur_fin_de_session(&mut self, f: impl FnMut(&FinDeSession) + 'static) {
        if let Ok(mut p) = self.partage.try_borrow_mut() {
            p.sur_fin_de_session = Some(Box::new(f));
        }
    }

    /// La fin de session reçue depuis le dernier appel, s'il y en a eu une (`None` ensuite).
    /// À lire après `DispatchMessageW`, comme [`Zone::evenements`] : c'est un simple signal,
    /// **trop tardif pour enregistrer** (voir [`FinDeSession`] et [`Zone::sur_fin_de_session`]).
    pub fn fin_de_session(&mut self) -> Option<FinDeSession> {
        self.partage.try_borrow_mut().ok()?.fin_de_session.take()
    }

    /// La procédure de plus ([`Complement`]) ; remplace la précédente.
    pub(crate) fn completer(&self, f: Complement) {
        if let Ok(mut p) = self.partage.try_borrow_mut() {
            p.complement = Some(f);
        }
    }

    /// Retire les icônes, puis détruit la fenêtre cachée (sa procédure ne lit plus rien de
    /// la zone). Sans effet la deuxième fois.
    pub(crate) fn detruire(&mut self) {
        if self.detruite {
            return;
        }
        let ids: Vec<String> = self.icones.keys().cloned().collect();
        for id in ids {
            self.retirer(&id);
        }
        self.detruite = true;
        // SAFETY: plus aucun message ne lira l'état partagé, puis la fenêtre de ce fil est
        // détruite.
        unsafe {
            SetWindowLongPtrW(self.fenetre, GWLP_USERDATA, 0);
            ignorer(DestroyWindow(self.fenetre), "fenêtre déjà détruite");
        }
    }
}

/// Le geste d'un message de rappel de l'icône `id` (`ident`, fenêtre `h`), s'il compte.
fn decoder(h: HWND, id: &str, ident: Ident, wp: WPARAM, lp: LPARAM) -> Option<EvenementZone> {
    let message = Message::de((lp.0 as u32) & 0xFFFF)?;
    // Avec la version 4, `wparam` porte le point du geste (x, y).
    let ancre = [
        i32::from(wp.0 as u16 as i16),
        i32::from((wp.0 >> 16) as u16 as i16),
    ];
    let rect = rect_icone(h, ident).unwrap_or_else(|| {
        let mut s = POINT::default();
        // SAFETY: POINT local.
        ignorer(
            unsafe { GetCursorPos(&mut s) },
            "refusé (bureau verrouillé) : le point reste à (0, 0)",
        );
        icone_de_repli([s.x, s.y]).en_rect()
    });
    Some(EvenementZone {
        icone: id.to_string(),
        message,
        ancre,
        rect,
    })
}

impl Drop for Zone {
    fn drop(&mut self) {
        self.detruire();
    }
}

/// Note la fin de session, puis appelle la fonction du logiciel ([`Zone::sur_fin_de_session`]).
/// La fonction est sortie de l'état partagé pendant l'appel : si elle appelle la zone, rien
/// n'est emprunté deux fois ; elle est remise après, sauf si elle en a posé une autre.
fn signaler_fin_de_session(partage: Option<&RefCell<Partage>>, fin: FinDeSession) {
    let Some(partage) = partage else { return };
    let mut f = {
        let Ok(mut p) = partage.try_borrow_mut() else {
            return;
        };
        p.fin_de_session = Some(fin);
        p.sur_fin_de_session.take()
    };
    if let Some(f) = f.as_mut()
        && let Err(p) = catch_unwind(AssertUnwindSafe(|| f(&fin)))
    {
        // La fonction du logiciel a paniqué : notée, et gardée pour la fois suivante.
        noter_la_panique("la fonction de fin de session", &*p);
    }
    if let Ok(mut p) = partage.try_borrow_mut()
        && p.sur_fin_de_session.is_none()
    {
        p.sur_fin_de_session = f;
    }
}

/// Appelle la procédure de plus ([`Complement`]), sortie de l'état partagé pendant l'appel
/// (les messages qui arrivent pendant ce temps vont à la zone seule). Elle est remise après,
/// sauf si la zone a été détruite entre-temps ou si une autre a été posée.
fn appeler_le_complement(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    // SAFETY: lecture d'une valeur de la fenêtre de ce fil.
    let adresse = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) };
    // SAFETY: la valeur rangée est 0 ou l'adresse du `Partage` de la zone, valable tant
    // qu'elle y est rangée (`detruire` la remet à 0 avant toute libération) ; les messages
    // arrivent sur ce même fil.
    let partage = unsafe { (adresse as *const RefCell<Partage>).as_ref() }?;
    let mut f = partage.try_borrow_mut().ok()?.complement.take()?;
    // Le code du logiciel (son récepteur des messages, celui des arguments) y est appelé : une
    // panique s'arrête ici, notée ; le message est traité (0) et la procédure de plus, remise.
    let r = catch_unwind(AssertUnwindSafe(|| f(h, msg, wp, lp))).unwrap_or_else(|p| {
        noter_la_panique(&format!("message {msg:#06x}"), &*p);
        Some(LRESULT(0))
    });
    // La zone peut avoir été détruite pendant l'appel : `partage` n'est relu que si son
    // adresse est encore rangée dans la fenêtre.
    // SAFETY: comme ci-dessus.
    if unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } == adresse
        && let Ok(mut p) = partage.try_borrow_mut()
        && p.complement.is_none()
    {
        p.complement = Some(f);
    }
    r
}

/// Note au journal une panique attrapée dans la procédure de la fenêtre cachée (`ou` : ce qui
/// était appelé).
fn noter_la_panique(ou: &str, p: &(dyn Any + Send)) {
    crate::bords::sonde::noter(format!(
        "Fenêtre cachée, {ou} : {} ; message traité, réponse 0.",
        cause_de_panique(p)
    ));
}

/// La procédure de la fenêtre cachée, la même pour une zone et pour l'icône seule. Une panique
/// ne la traverse jamais : sortie d'une fonction `extern "system"`, elle arrêterait tout le
/// processus. Elle est notée au journal, et Windows reçoit 0 (comme `fenetres/boucle.rs`).
extern "system" fn procedure(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    catch_unwind(AssertUnwindSafe(|| traiter(h, msg, wp, lp))).unwrap_or_else(|p| {
        noter_la_panique(&format!("message {msg:#06x}"), &*p);
        LRESULT(0)
    })
}

/// Ce que fait [`procedure`] : l'écoute du thème et la surveillance d'un message reçu pendant
/// l'attente se posent ici, une seule fois (`tests/etages.rs` le garde).
fn traiter(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Un message envoyé par un autre fil est traité ici pendant l'attente de la boucle (au
    // repos pour la sonde) : surveillé le temps du traitement.
    let _traitement = crate::bords::sonde::traitement();
    // Un changement de réglage de Windows : le thème est relu s'il a changé (`apparence`) ;
    // traitement ordinaire ensuite (le logiciel garde ses propres messages).
    message_de_windows(msg);
    if msg == WM_DISPLAYCHANGE {
        // Windows refait l'affichage (écran retiré, rendu, autre résolution) : les fenêtres pas
        // encore créées du logiciel attendent la fin de la reprise (1 s). Un logiciel qui n'a
        // pas sa propre procédure de fenêtre en profite aussi. Traitement par défaut ensuite.
        crate::autres_fenetres::affichage_change();
    }
    if let Some(r) = appeler_le_complement(h, msg, wp, lp) {
        return r;
    }
    // SAFETY: la valeur rangée est 0 ou l'adresse du `Partage` de la zone, valable jusqu'à
    // ce que `detruire` la remette à 0 ; les messages arrivent sur ce même fil. Relue après
    // le complément, qui a pu détruire la zone.
    let partage = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } as *const RefCell<Partage>;
    if let Some(fin) = FinDeSession::de(msg, wp.0, lp.0) {
        // La session se ferme : le logiciel enregistre maintenant, avant que Windows ne
        // reprenne la main. Zéro : message traité.
        // SAFETY: voir ci-dessus.
        signaler_fin_de_session(unsafe { partage.as_ref() }, fin);
        return LRESULT(0);
    }
    // SAFETY: voir ci-dessus.
    if let Some(p) = unsafe { partage.as_ref() }
        && let Ok(mut p) = p.try_borrow_mut()
    {
        if msg == p.taskbar_created && msg != 0 {
            p.a_remettre = true;
            return LRESULT(0);
        }
        if let Some((id, ident)) = p.rappels.get(&msg).cloned() {
            // Bornée : un logiciel qui ne lirait jamais les événements ne remplit pas la
            // mémoire.
            if let Some(e) = decoder(h, &id, ident, wp, lp)
                && p.evenements.len() < 256
            {
                p.evenements.push_back(e);
            }
            return LRESULT(0);
        }
    }
    // SAFETY: traitement par défaut de Windows, avec les paramètres reçus.
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

#[cfg(test)]
mod essais;
