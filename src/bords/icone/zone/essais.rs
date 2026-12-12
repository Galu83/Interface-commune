//! Les essais de la zone (bloc M) : la fin de session et les gestes reçus par la fenêtre cachée,
//! la remise des icônes après le redémarrage de l'Explorateur, le rappel de l'icône seule et la
//! procédure de plus.
//! Les fenêtres sont cachées ; aucune icône n'est donnée à Windows (les appels à
//! `Shell_NotifyIconW` sont notés dans [`APPELS`]).

use std::rc::Rc;

use windows::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION};
use windows::Win32::UI::WindowsAndMessaging::{HICON, PostMessageW, SendMessageW, WM_APP, WM_ENDSESSION};

use super::super::image::ImageIcone;
use super::icones::{APPELS, PREMIER_MESSAGE};
use super::*;
use crate::bords::ignorer::ignorer;

#[test]
fn image_depuis_rvba() {
    let i = ImageIcone::depuis_rvba(1, vec![1, 2, 3, 4]);
    assert_eq!(i.bgra, [3, 2, 1, 4]);
}

/// La fenêtre cachée, pour de vrai : `WM_ENDSESSION` (envoyé, comme Windows le fait) appelle
/// la fonction du logiciel **avant le retour** du message, avec les options ; il reste lisible
/// ensuite par `fin_de_session` ; une fermeture annulée (`wparam` faux) n'appelle rien ; la
/// fonction est gardée d'un message à l'autre ; une fonction qui appelle la zone ne bloque rien.
#[test]
fn fin_de_session_recue_par_la_fenetre_cachee() {
    use std::rc::Rc;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
    let mut z = Zone::creer("EssaiZoneFin", "Essai").unwrap();
    assert_eq!(z.fin_de_session(), None);
    let vus: Rc<RefCell<Vec<FinDeSession>>> = Rc::default();
    let notes = vus.clone();
    z.sur_fin_de_session(move |f| notes.borrow_mut().push(*f));
    let fenetre = z.fenetre;
    let envoyer = |wp: usize, lp: isize| {
        // SAFETY: fenêtre de ce fil, message sans pointeur ; la procédure rend la main avant
        // le retour de `SendMessageW`.
        unsafe { SendMessageW(fenetre, WM_ENDSESSION, Some(WPARAM(wp)), Some(LPARAM(lp))) }
    };
    // Annulée : rien.
    assert_eq!(envoyer(0, 0).0, 0);
    assert!(vus.borrow().is_empty());
    assert_eq!(z.fin_de_session(), None);
    // Déconnexion : la fonction a déjà tout vu au retour du message.
    assert_eq!(envoyer(1, 0x8000_0000_u32 as isize).0, 0, "message traité");
    assert_eq!(
        *vus.borrow(),
        [FinDeSession {
            deconnexion: true,
            ..Default::default()
        }]
    );
    assert_eq!(z.fin_de_session().map(|f| f.deconnexion), Some(true));
    assert_eq!(z.fin_de_session(), None, "lue une seule fois");
    // La fonction est gardée : un arrêt, ensuite.
    envoyer(1, 0);
    assert_eq!(vus.borrow().len(), 2);
    // Sans fonction du logiciel : le signal reste lisible, sans erreur.
    let mut z2 = Zone::creer("EssaiZoneFin2", "Essai").unwrap();
    // SAFETY: comme ci-dessus, pour la seconde fenêtre.
    unsafe { SendMessageW(z2.fenetre, WM_ENDSESSION, Some(WPARAM(1)), Some(LPARAM(0))) };
    assert!(z2.fin_de_session().is_some());
}

/// La fenêtre cachée, pour de vrai, sans rien montrer : aucune icône n'est donnée à
/// Windows (les rappels sont inscrits à la main), des gestes lui sont postés comme
/// Windows le ferait. Chacun revient avec son icône et son point, dans l'ordre ; un
/// message d'une icône inconnue et le survol sont ignorés ; « TaskbarCreated » demande
/// de remettre les icônes.
#[test]
fn gestes_recus_par_la_fenetre_cachee() {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };
    let mut z = Zone::creer("EssaiZoneGestes", "Essai").unwrap();
    {
        let mut p = z.partage.borrow_mut();
        p.rappels
            .insert(PREMIER_MESSAGE, ("souris".into(), Ident::Guid(1)));
        p.rappels
            .insert(PREMIER_MESSAGE + 1, ("clavier".into(), Ident::Guid(2)));
    }
    let point = |x: u16, y: u16| WPARAM(usize::from(x) | (usize::from(y) << 16));
    let poster = |msg: u32, wp: WPARAM, lp: isize| {
        // SAFETY: fenêtre de ce fil, message sans pointeur.
        unsafe { PostMessageW(Some(z.fenetre), msg, wp, LPARAM(lp)) }.unwrap();
    };
    poster(PREMIER_MESSAGE, point(100, 200), 0x0400); // NIN_SELECT
    poster(PREMIER_MESSAGE + 1, point(300, 400), 0x007B); // WM_CONTEXTMENU
    poster(PREMIER_MESSAGE, point(1, 1), 0x0200); // survol : ignoré
    poster(PREMIER_MESSAGE + 7, point(1, 1), 0x0400); // icône inconnue : ignorée
    poster(PREMIER_MESSAGE + 1, point(5, 6), 0x0405); // clic sur la notification
    let barre = z.partage.borrow().taskbar_created;
    poster(barre, WPARAM(0), 0);
    let mut m = MSG::default();
    // SAFETY: boucle des messages de ce fil, sur un MSG local.
    unsafe {
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            ignorer(
                TranslateMessage(&m),
                "faux : ce message ne donne pas de caractère",
            );
            DispatchMessageW(&m);
        }
    }
    assert!(z.partage.borrow().a_remettre, "Explorateur redémarré");
    let e = z.evenements();
    assert!(!z.partage.borrow().a_remettre, "icônes remises");
    let vu: Vec<(&str, Message, [i32; 2])> =
        e.iter().map(|e| (e.icone.as_str(), e.message, e.ancre)).collect();
    assert_eq!(
        vu,
        [
            ("souris", Message::Selection, [100, 200]),
            ("clavier", Message::MenuContextuel, [300, 400]),
            ("clavier", Message::Notification, [5, 6]),
        ]
    );
    // Sans icône dans la barre, la place est un petit carré autour de la souris.
    assert!(e.iter().all(|e| e.rect[2] - e.rect[0] == 16));
    assert!(z.evenements().is_empty());
}

/// Les appels notés depuis le dernier relevé : (opération, numéro, GUID, message de rappel).
fn releve() -> Vec<(u32, u32, u128, u32)> {
    APPELS.with_borrow_mut(std::mem::take)
}

/// Vide la file des messages de ce fil, en les donnant aux fenêtres.
fn distribuer() {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };
    let mut m = MSG::default();
    // SAFETY: boucle des messages de ce fil, sur un MSG local.
    unsafe {
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            ignorer(
                TranslateMessage(&m),
                "faux : ce message ne donne pas de caractère",
            );
            DispatchMessageW(&m);
        }
    }
}

/// L'Explorateur redémarre (« TaskbarCreated ») : rien n'est refait pendant le message ;
/// au passage suivant de la boucle (`evenements`), chaque icône est remise, l'icône seule
/// par son numéro (uID 1, sans GUID), celle de la zone par son GUID, chacune avec son
/// message de rappel et la version 4 ; une seule fois. À la destruction, chacune est
/// retirée. Sans rien montrer.
#[test]
fn remise_apres_le_redemarrage_de_l_explorateur() {
    let classe = HSTRING::from("EssaiZoneRemise");
    let mut z = Zone::avec_classe(&classe, &classe, ClasseDejaLa::Reprendre, "Essai").unwrap();
    releve();
    assert!(z.poser_hicon("seule", Ident::Numero(1), WM_APP + 1, HICON::default(), "Essai"));
    assert_eq!(
        releve(),
        [
            (NIM_ADD.0, 1, 0, WM_APP + 1),
            (NIM_SETVERSION.0, 1, 0, WM_APP + 1)
        ]
    );
    let image = ImageIcone {
        taille: 16,
        bgra: vec![255; 16 * 16 * 4],
    };
    assert!(z.poser("souris", &image, "Souris"));
    let g = z.guid("souris");
    assert_eq!(
        releve(),
        [
            (NIM_DELETE.0, 0, g, 0),
            (NIM_ADD.0, 0, g, PREMIER_MESSAGE),
            (NIM_SETVERSION.0, 0, g, PREMIER_MESSAGE)
        ]
    );
    // SAFETY: fenêtre de ce fil, message sans pointeur.
    unsafe { PostMessageW(Some(z.fenetre), z.taskbar_created, WPARAM(0), LPARAM(0)) }.unwrap();
    distribuer();
    assert!(z.partage.borrow().a_remettre);
    assert!(releve().is_empty(), "rien pendant le message");
    assert!(z.evenements().is_empty());
    assert_eq!(
        releve(),
        [
            (NIM_ADD.0, 1, 0, WM_APP + 1),
            (NIM_SETVERSION.0, 1, 0, WM_APP + 1),
            (NIM_ADD.0, 0, g, PREMIER_MESSAGE),
            (NIM_SETVERSION.0, 0, g, PREMIER_MESSAGE)
        ]
    );
    z.remettre_si_besoin();
    assert!(releve().is_empty(), "une seule fois");
    // Le changement d'info-bulle de l'icône seule : une modification, par son numéro.
    assert!(z.modifier("seule", None, Some("Autre")));
    assert_eq!(releve(), [(NIM_MODIFY.0, 1, 0, 0)]);
    z.detruire();
    let mut fin = releve();
    fin.sort();
    assert_eq!(fin, [(NIM_DELETE.0, 0, g, 0), (NIM_DELETE.0, 1, 0, 0)]);
}

/// L'icône seule : ses gestes, lus par `lire_rappel`, ne passent pas par `evenements` ; une
/// icône inconnue ne donne rien.
#[test]
fn rappel_de_l_icone_seule() {
    let classe = HSTRING::from("EssaiZoneRappel");
    let mut z = Zone::avec_classe(&classe, &classe, ClasseDejaLa::Reprendre, "Essai").unwrap();
    z.poser_hicon("seule", Ident::Numero(1), WM_APP + 1, HICON::default(), "Essai");
    let point = WPARAM(100 | (200 << 16));
    let e = z.lire_rappel("seule", point, LPARAM(0x0400)).unwrap();
    assert_eq!(
        (e.icone.as_str(), e.message, e.ancre),
        ("seule", Message::Selection, [100, 200])
    );
    assert!(z.lire_rappel("autre", point, LPARAM(0x0400)).is_none());
    assert!(z.lire_rappel("seule", point, LPARAM(0x0200)).is_none(), "survol");
    // SAFETY: fenêtre de ce fil, message sans pointeur.
    unsafe { PostMessageW(Some(z.fenetre), WM_APP + 1, point, LPARAM(0x0400)) }.unwrap();
    distribuer();
    assert!(z.evenements().is_empty());
    releve();
}

/// La procédure de plus : appelée avant la zone, son résultat est rendu à Windows ; ce
/// qu'elle laisse (`None`) va à la zone (ici, la fin de session) ; un message envoyé pendant
/// son propre appel va à la zone seule ; elle est gardée d'un message à l'autre.
#[test]
fn procedure_de_plus_avant_la_zone() {
    let mut z = Zone::creer("EssaiZoneComplement", "Essai").unwrap();
    let vus: Rc<RefCell<Vec<u32>>> = Rc::default();
    let notes = vus.clone();
    z.completer(Box::new(move |h, msg, _, _| {
        notes.borrow_mut().push(msg);
        if msg == WM_APP + 51 {
            // SAFETY: fenêtre de ce fil, message sans pointeur ; envoyé pendant l'appel.
            let r = unsafe { SendMessageW(h, WM_APP + 50, None, None) };
            return Some(LRESULT(r.0 + 100));
        }
        (msg == WM_APP + 50).then_some(LRESULT(7))
    }));
    let fenetre = z.fenetre;
    let envoyer = |msg: u32, wp: usize| {
        // SAFETY: fenêtre de ce fil, message sans pointeur.
        unsafe { SendMessageW(fenetre, msg, Some(WPARAM(wp)), Some(LPARAM(0))) }.0
    };
    assert_eq!(envoyer(WM_APP + 50, 0), 7);
    assert_eq!(envoyer(WM_ENDSESSION, 1), 0);
    assert!(z.fin_de_session().is_some(), "laissé à la zone");
    // Pendant son appel, le message envoyé va à la zone seule (traitement par défaut : 0).
    assert_eq!(envoyer(WM_APP + 51, 0), 100);
    assert_eq!(envoyer(WM_APP + 50, 0), 7, "gardée");
    assert_eq!(
        *vus.borrow(),
        [WM_APP + 50, WM_ENDSESSION, WM_APP + 51, WM_APP + 50]
    );
}

/// Sécurité : le code du logiciel appelé par la procédure (son récepteur des messages, celui
/// des arguments, par la procédure de plus ; sa fonction de fin de session) panique : la
/// procédure ne tombe pas (sinon le processus entier s'arrête), le message est traité avec la
/// réponse 0, et ce code est gardé pour les messages suivants.
#[test]
fn un_recepteur_qui_panique_ne_fait_pas_tomber_la_procedure() {
    let mut z = Zone::creer("EssaiZonePanique", "Essai").unwrap();
    z.completer(Box::new(|_, msg, _, _| {
        assert_ne!(msg, WM_APP + 60, "panique voulue de l'essai");
        (msg == WM_APP + 61).then_some(LRESULT(7))
    }));
    let appels: Rc<RefCell<usize>> = Rc::default();
    let compte = appels.clone();
    z.sur_fin_de_session(move |_| {
        *compte.borrow_mut() += 1;
        panic!("panique voulue de l'essai");
    });
    let fenetre = z.fenetre;
    let envoyer = |msg: u32, wp: usize| {
        // SAFETY: fenêtre de ce fil, message sans pointeur.
        unsafe { SendMessageW(fenetre, msg, Some(WPARAM(wp)), Some(LPARAM(0))) }.0
    };
    assert_eq!(envoyer(WM_APP + 60, 0), 0, "panique : réponse 0");
    assert_eq!(envoyer(WM_APP + 61, 0), 7, "la procédure de plus est gardée");
    assert_eq!(envoyer(WM_ENDSESSION, 1), 0);
    assert_eq!(envoyer(WM_ENDSESSION, 1), 0);
    assert_eq!(*appels.borrow(), 2, "la fonction de fin de session est gardée");
    assert!(z.fin_de_session().is_some(), "la fin de session reste lisible");
}
