//! Les icônes d'une zone : posées, changées, retirées, remises quand l'Explorateur redémarre,
//! leurs notifications et leur place à l'écran. Les seuls appels à `Shell_NotifyIcon`.

#[cfg(test)]
use std::cell::RefCell;

use windows::Win32::Foundation::HWND;
#[cfg(not(test))]
use windows::Win32::UI::Shell::Shell_NotifyIconW;
use windows::Win32::UI::Shell::{
    NIF_GUID, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_ERROR, NIIF_INFO,
    NIIF_RESPECT_QUIET_TIME, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, NOTIFYICONIDENTIFIER,
    Shell_NotifyIconGetRect,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON, WM_APP};
use windows::core::GUID;

use super::super::decodage::{
    ICONES_MAX, INFOBULLE_MAX, ajouter_avec_repli, copier, guid_stable, raccourcir,
};
use super::super::image::{ImageIcone, icone_windows};
use super::Zone;
use crate::bords::ignorer::ignorer;
use crate::place::Rect;
use ic_coeur::contrat::Niveau;

/// Le premier message de rappel des icônes d'une zone : chaque icône a le sien
/// (`PREMIER_MESSAGE + n`), ce qui dit sans erreur de quelle icône vient un geste.
pub(crate) const PREMIER_MESSAGE: u32 = WM_APP + 0x200;

/// Comment Windows reconnaît une icône.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ident {
    /// Les icônes d'une zone : un GUID stable (Windows retient l'icône montrée).
    Guid(u128),
    /// L'icône seule d'`Horloge` : son numéro (`uID`), comme avant.
    Numero(u32),
}

/// Une icône posée.
pub(super) struct Posee {
    pub(super) ident: Ident,
    message: u32,
    hicon: HICON,
    infobulle: String,
    /// Windows a accepté l'icône (sinon : réessayée au prochain changement).
    dans_la_barre: bool,
}

impl Zone {
    /// Le GUID de l'icône `id` (le même d'un lancement à l'autre).
    pub(crate) fn guid(&self, id: &str) -> u128 {
        guid_stable(&self.graine, &self.programme, id)
    }

    fn donnees(&self, ident: Ident) -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.fenetre,
            ..Default::default()
        };
        match ident {
            Ident::Guid(g) => {
                d.uFlags = NIF_GUID;
                d.guidItem = GUID::from_u128(g);
            }
            Ident::Numero(n) => d.uID = n,
        }
        d
    }

    /// Ajoute l'icône `id`, ou change son image et son info-bulle. Rend faux si Windows l'a
    /// refusée (l'Explorateur redémarre…) : la redemander plus tard.
    pub fn poser(&mut self, id: &str, image: &ImageIcone, infobulle: &str) -> bool {
        self.remettre_si_besoin();
        let Some(hicon) = icone_windows(image.taille as i32, &image.bgra) else {
            return false;
        };
        let infobulle = raccourcir(infobulle, INFOBULLE_MAX);
        if self.icones.contains_key(id) {
            return self.modifier(id, Some(hicon), Some(&infobulle));
        }
        let Some(message) = self.message_libre() else {
            // SAFETY: icône créée ci-dessus, jamais donnée à Windows.
            ignorer(unsafe { DestroyIcon(hicon) }, "au pire, une image perdue");
            return false;
        };
        let ident = Ident::Guid(self.guid(id));
        // Une icône restée d'un programme arrêté brutalement a le même GUID : retirée avant.
        let reste = self.donnees(ident);
        ignorer(
            shell(NIM_DELETE, &reste),
            "échoue sans conséquence s'il n'y a rien à retirer",
        );
        let ok = self.poser_hicon(id, ident, message, hicon, &infobulle);
        if let Ok(mut p) = self.partage.try_borrow_mut() {
            p.rappels.insert(message, (id.to_string(), ident));
        }
        ok
    }

    /// Pose une nouvelle icône `id` (absente jusque-là) : `hicon` est gardée par la zone (et
    /// détruite par elle si elle n'est pas nulle) ; `infobulle` est prise telle quelle. Ses
    /// gestes arrivent par le message `message`, sans passer par [`Zone::evenements`] (voir
    /// [`Zone::lire_rappel`]).
    pub(crate) fn poser_hicon(
        &mut self,
        id: &str,
        ident: Ident,
        message: u32,
        hicon: HICON,
        infobulle: &str,
    ) -> bool {
        let mut d = self.donnees(ident);
        d.uFlags |= NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        d.hIcon = hicon;
        copier(&mut d.szTip, infobulle);
        let ok = self.ajouter(&mut d, message);
        self.icones.insert(
            id.to_string(),
            Posee {
                ident,
                message,
                hicon,
                infobulle: infobulle.to_string(),
                dans_la_barre: ok,
            },
        );
        ok
    }

    /// `NIM_ADD` puis la version 4 (gestes complets, point du geste dans `wparam`) ; si
    /// l'icône existe déjà, `NIM_MODIFY` à la place (voir [`ajouter_avec_repli`]).
    fn ajouter(&self, d: &mut NOTIFYICONDATAW, message: u32) -> bool {
        d.uFlags |= NIF_MESSAGE;
        d.uCallbackMessage = message;
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        let d: &NOTIFYICONDATAW = d;
        crate::sonde::etape("Shell_NotifyIcon (ajout de l'icône)");
        ajouter_avec_repli(
            || shell(NIM_ADD, d),
            || shell(NIM_MODIFY, d),
            || {
                if !shell(NIM_SETVERSION, d) {
                    crate::sonde::noter(
                        "Interface : Windows a refusé la version 4 de l'icône (gestes sous l'ancienne forme)."
                            .to_string(),
                    );
                }
            },
        )
    }

    /// Change l'image (`Some`) ou l'info-bulle (`Some`, prise telle quelle) de l'icône `id`.
    /// Une icône que Windows n'avait pas acceptée est ajoutée à nouveau. L'ancienne image est
    /// détruite ; la nouvelle est gardée par la zone (détruite ici si l'icône n'existe pas).
    pub(crate) fn modifier(&mut self, id: &str, hicon: Option<HICON>, infobulle: Option<&str>) -> bool {
        let Some(p) = self.icones.get_mut(id) else {
            detruire_image(hicon);
            return false;
        };
        let ancienne = hicon.map(|h| std::mem::replace(&mut p.hicon, h));
        if let Some(t) = infobulle {
            p.infobulle = t.to_string();
        }
        let (ident, message, image, texte, dans_la_barre) =
            (p.ident, p.message, p.hicon, p.infobulle.clone(), p.dans_la_barre);
        let mut d = self.donnees(ident);
        d.uFlags |= NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        d.hIcon = image;
        copier(&mut d.szTip, &texte);
        let ok = if dans_la_barre {
            crate::sonde::etape("Shell_NotifyIcon (changement de l'icône)");
            shell(NIM_MODIFY, &d)
        } else {
            self.ajouter(&mut d, message)
        };
        if let Some(p) = self.icones.get_mut(id) {
            p.dans_la_barre = ok;
        }
        detruire_image(ancienne);
        ok
    }

    fn message_libre(&self) -> Option<u32> {
        let pris: Vec<u32> = self.icones.values().map(|p| p.message).collect();
        (0..ICONES_MAX as u32)
            .map(|n| PREMIER_MESSAGE + n)
            .find(|m| !pris.contains(m))
    }

    /// Retire l'icône `id` (rien si elle n'est pas posée).
    pub fn retirer(&mut self, id: &str) {
        let Some(p) = self.icones.remove(id) else {
            return;
        };
        let d = self.donnees(p.ident);
        ignorer(
            shell(NIM_DELETE, &d),
            "déjà retirée par Windows (l'Explorateur arrêté) : rien à faire",
        );
        detruire_image(Some(p.hicon));
        if let Ok(mut s) = self.partage.try_borrow_mut()
            && s.rappels.get(&p.message).is_some_and(|(i, _)| i == id)
        {
            s.rappels.remove(&p.message);
        }
    }

    /// Une notification posée sur l'icône `id` (titre, texte, niveau). Windows la garde
    /// silencieuse quand « Ne pas déranger » est actif. Un clic dessus revient en
    /// [`Message::Notification`](crate::zone::Message::Notification) de cette icône. Rend faux si l'icône n'est pas posée ou
    /// si Windows refuse.
    pub fn notifier(&self, id: &str, titre: &str, texte: &str, niveau: Niveau) -> bool {
        let Some(p) = self.icones.get(id) else {
            return false;
        };
        let mut d = self.donnees(p.ident);
        d.uFlags |= NIF_INFO;
        copier(&mut d.szInfoTitle, titre);
        copier(&mut d.szInfo, texte);
        d.dwInfoFlags = match niveau {
            Niveau::Information => NIIF_INFO,
            Niveau::Avertissement => NIIF_WARNING,
            Niveau::Erreur => NIIF_ERROR,
        } | NIIF_RESPECT_QUIET_TIME;
        shell(NIM_MODIFY, &d)
    }

    /// Le rectangle de l'icône `id` (pixels réels), si Windows le donne.
    pub fn rect(&self, id: &str) -> Option<Rect> {
        rect_icone(self.fenetre, self.icones.get(id)?.ident)
    }

    /// L'Explorateur a redémarré (« TaskbarCreated » reçu par la procédure) : chaque icône
    /// est remise.
    pub(crate) fn remettre_si_besoin(&mut self) {
        let remettre = self
            .partage
            .try_borrow_mut()
            .map(|mut p| std::mem::take(&mut p.a_remettre))
            .unwrap_or(false);
        if remettre {
            self.remettre_tout();
        }
    }

    /// Remet chaque icône, avec son image et son info-bulle (l'Explorateur a redémarré).
    pub(crate) fn remettre_tout(&mut self) {
        let ids: Vec<String> = self.icones.keys().cloned().collect();
        for id in ids {
            let Some(p) = self.icones.get(&id) else { continue };
            let mut d = self.donnees(p.ident);
            d.uFlags |= NIF_ICON | NIF_TIP | NIF_SHOWTIP;
            d.hIcon = p.hicon;
            copier(&mut d.szTip, &p.infobulle);
            let ok = self.ajouter(&mut d, p.message);
            if let Some(p) = self.icones.get_mut(&id) {
                p.dans_la_barre = ok;
            }
        }
    }
}

// Les appels à `Shell_NotifyIconW` (opération, numéro, GUID, message de rappel) : dans les
// essais, ils sont notés ici au lieu d'être faits, et réussissent ; aucune icône n'est
// montrée.
// ÉTAT GLOBAL (essais seulement) : `shell` est appelé au fond des bords, sans poignée vers
// l'essai ; un par fil, pour que les essais parallèles ne se mêlent pas.
#[cfg(test)]
thread_local! {
    pub(crate) static APPELS: RefCell<Vec<(u32, u32, u128, u32)>> = const { RefCell::new(Vec::new()) };
}

/// `Shell_NotifyIconW` : vrai si Windows a accepté.
#[cfg(not(test))]
fn shell(op: NOTIFY_ICON_MESSAGE, d: &NOTIFYICONDATAW) -> bool {
    // SAFETY: `d` est complet et de la taille annoncée (`donnees`), et vit pendant l'appel.
    unsafe { Shell_NotifyIconW(op, d) }.as_bool()
}

/// Dans les essais : l'appel est noté ([`APPELS`]), rien n'est donné à Windows.
#[cfg(test)]
fn shell(op: NOTIFY_ICON_MESSAGE, d: &NOTIFYICONDATAW) -> bool {
    APPELS.with_borrow_mut(|a| a.push((op.0, d.uID, d.guidItem.to_u128(), d.uCallbackMessage)));
    true
}

/// Détruit une image d'icône donnée à la zone, si elle n'est pas nulle.
fn detruire_image(hicon: Option<HICON>) {
    if let Some(h) = hicon
        && !h.0.is_null()
    {
        // SAFETY: image créée pour la zone, qui n'est plus utilisée (remplacée ou retirée).
        ignorer(unsafe { DestroyIcon(h) }, "au pire, une image perdue");
    }
}

/// Le rectangle de l'icône `ident` de la fenêtre `h` (pixels réels).
pub(super) fn rect_icone(h: HWND, ident: Ident) -> Option<Rect> {
    let mut id = NOTIFYICONIDENTIFIER {
        cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
        hWnd: h,
        ..Default::default()
    };
    match ident {
        Ident::Guid(g) => id.guidItem = GUID::from_u128(g),
        Ident::Numero(n) => id.uID = n,
    }
    // SAFETY: `id` local et complet.
    unsafe { Shell_NotifyIconGetRect(&id) }
        .ok()
        .map(|r| [r.left, r.top, r.right, r.bottom])
}
