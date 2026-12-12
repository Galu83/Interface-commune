//! Les essais du repos (C-126) et du signe de vie (C-132), sur de vrais fils surveillés :
//! l'heure est donnée à la main, sauf pour un message traité pendant l'attente.

use super::*;

/// Un tour de plus toutes les 5 s à partir de `t`, `n` fois : le nombre de réveils envoyés et
/// les lignes écrites.
fn tours(s: &mut SurveillanceDesFils, t: Instant, n: u32, fils: &[Arc<Fil>]) -> (usize, Vec<String>) {
    let mut lignes = Vec::new();
    let mut signaux = 0;
    for i in 0..n {
        let heure = t + Duration::from_secs(5) * i;
        signaux += s.tour_et_reveils(heure, fils, &mut |l| lignes.push(l));
    }
    (signaux, lignes)
}

/// C-126 : un fil au repos (il attend son prochain message) n'est jamais réveillé ni dit
/// bloqué, même des heures durant ; dès qu'il repart (un battement) puis reste pris, il est
/// de nouveau réveillé à chaque tour et dit bloqué après le délai, comme avant.
#[test]
fn un_fil_au_repos_n_est_ni_reveille_ni_dit_bloque() {
    let t0 = Instant::now();
    let sec = Duration::from_secs;
    let f = Fil::nouveau("fenêtres", Some(Box::new(|| {})));
    f.battre();
    f.reposer();
    let fils = [f.clone()];
    let mut s = SurveillanceDesFils::avec_pas(sec(15), sec(5));
    // Une heure de repos, un tour toutes les 5 s.
    let (signaux, lignes) = tours(&mut s, t0, 720, &fils);
    assert_eq!(signaux, 0, "un fil au repos a été réveillé");
    assert!(lignes.is_empty(), "{lignes:?}");
    // Un message arrive : il repart, puis reste pris dans son travail.
    f.battre();
    f.poser("volet : après le dessin, OpenGL et SwapBuffers");
    let (signaux, lignes) = tours(&mut s, t0 + sec(3_600), 4, &fils);
    assert_eq!(signaux, 4, "un fil qui travaille est réveillé à chaque tour");
    assert_eq!(
        lignes,
        [
            "Le fil « fenêtres » ne répond plus depuis 15 s : dernière étape : \
          volet : après le dessin, OpenGL et SwapBuffers."
        ]
    );
}

/// C-132 : répondre à un message vide dit que le fil n'est pas bloqué, rien de plus.
#[test]
fn un_signe_de_vie_ne_change_pas_le_repos_et_ne_cache_pas_un_travail_en_attente() {
    let fil = Fil::nouveau("essai", None);
    let lu = || fil.battements.load(Ordering::Acquire);
    // Au travail (une fenêtre ouverte) : le signe compte comme un battement.
    fil.battre();
    let n = lu();
    fil.signe();
    assert_eq!(lu(), n + 1);
    assert!(!fil.est_au_repos());
    // Au repos : il y reste (sinon la surveillance le réveillerait sans fin).
    fil.reposer();
    fil.signe();
    assert!(fil.est_au_repos());
    // Une demande l'attend : répondre ne suffit plus, il doit faire un tour de sa boucle.
    fil.attendre();
    let n = lu();
    fil.signe();
    assert_eq!(lu(), n, "un signe de vie a caché une demande pas lue");
    // Et il ne peut pas retourner au repos avec ce travail en attente (C-133).
    fil.reposer();
    assert!(!fil.est_au_repos(), "le repos a caché une demande pas lue");
    // Dans une boucle imbriquée, répondre compte : il ne peut rien faire d'autre.
    let avant = fil.entrer("sélecteur de dossier", Instant::now());
    let n = lu();
    fil.signe();
    assert_eq!(lu(), n + 1, "une boucle imbriquée qui répond serait dite bloquée");
    fil.sortir(avant);
    fil.battre();
    let n = lu();
    fil.signe();
    assert_eq!(lu(), n + 1);
}

/// C-130 : un fil au repos à qui une demande est envoyée (`attendre`) est de nouveau
/// surveillé : réveillé à chaque tour, et dit bloqué avec sa dernière étape s'il ne bat pas
/// dans le délai. Avant, il restait « au repos » tant qu'il ne battait pas : un fil des
/// fenêtres qui ne lisait plus ses demandes ne laissait aucune ligne au journal.
#[test]
fn un_fil_au_repos_attendu_est_de_nouveau_surveille() {
    let t0 = Instant::now();
    let sec = Duration::from_secs;
    let f = Fil::nouveau("fenêtres", Some(Box::new(|| {})));
    f.poser("volet : début de l'image");
    f.battre();
    f.reposer();
    let fils = [f.clone()];
    let mut s = SurveillanceDesFils::avec_pas(sec(15), sec(5));
    let (signaux, lignes) = tours(&mut s, t0, 12, &fils);
    assert_eq!((signaux, lignes.len()), (0, 0), "{lignes:?}");
    // Une demande lui est envoyée ; il ne bat plus.
    f.attendre();
    assert!(!f.est_au_repos());
    let t = t0 + sec(60);
    let (signaux, lignes) = tours(&mut s, t, 4, &fils);
    assert_eq!(signaux, 4, "le fil attendu n'est pas réveillé");
    assert_eq!(lignes.len(), 1, "{lignes:?}");
    assert!(
        lignes[0].contains("« fenêtres » ne répond plus depuis 15 s")
            && lignes[0].contains("volet : début de l'image"),
        "{lignes:?}"
    );
    // Il lit sa demande et retourne au repos : dit reparti.
    f.battre();
    f.reposer();
    let l = tour(&mut s, t + sec(25), &fils);
    assert!(l.len() == 1 && l[0].contains("« fenêtres » repart"), "{l:?}");
}

/// C-126 : un fil dit bloqué qui finit par se reposer est dit reparti ; un fil qui ne dit
/// jamais son repos (un fil d'un projet, inscrit comme avant) est réveillé à chaque tour.
#[test]
fn le_repos_apres_un_blocage_et_les_fils_d_avant() {
    let t0 = Instant::now();
    let sec = Duration::from_secs;
    let f = Fil::nouveau("icône", None);
    f.battre();
    let ancien = Fil::nouveau("fil d'un projet", Some(Box::new(|| {})));
    let fils = [f.clone(), ancien.clone()];
    let mut s = SurveillanceDesFils::new(sec(15));
    let mut lignes = Vec::new();
    let mut signaux = 0;
    for i in 0..4u64 {
        ancien.battre();
        signaux += s.tour_et_reveils(t0 + sec(5 * i), &fils, &mut |l| lignes.push(l));
    }
    assert_eq!(signaux, 4, "le fil d'avant n'est plus réveillé");
    assert_eq!(lignes.len(), 1, "{lignes:?}");
    assert!(lignes[0].contains("« icône » ne répond plus"), "{lignes:?}");
    f.reposer();
    let l = tour(&mut s, t0 + sec(25), &fils);
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("« icône » repart"), "{l:?}");
}

/// C-126 : un message traité pendant l'attente sort le fil du repos le temps du traitement,
/// puis l'y remet ; hors du repos (sa boucle, une boucle imbriquée), il n'y touche pas.
#[test]
fn un_message_traite_pendant_l_attente_est_surveille() {
    let _g = verrou(&GLOBAL);
    // La vraie surveillance est peut-être lancée ici : avec les mêmes délais que les autres.
    courts();
    std::thread::spawn(|| {
        let i = inscrire("fil du traitement", None);
        au_repos();
        assert_eq!(fil_au_repos("fil du traitement"), Some(true));
        let avant = i.fil.battements.load(Ordering::Acquire);
        {
            let _t = traitement();
            assert_eq!(fil_au_repos("fil du traitement"), Some(false));
            assert!(i.fil.battements.load(Ordering::Acquire) > avant);
        }
        assert_eq!(fil_au_repos("fil du traitement"), Some(true));
        battement();
        {
            let _t = traitement();
        }
        assert_eq!(fil_au_repos("fil du traitement"), Some(false));
        drop(i);
        assert_eq!(fil_au_repos("fil du traitement"), None);
    })
    .join()
    .unwrap();
}

/// C-126 : la fenêtre cachée d'une zone (celle de l'icône en est une) surveille ce qu'elle
/// traite pendant l'attente : pendant un message qui lui est envoyé, le fil n'est plus au
/// repos ; il y retourne ensuite.
#[cfg(windows)]
#[test]
fn un_message_envoye_a_la_zone_pendant_l_attente_est_surveille() {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_APP};
    let _g = verrou(&GLOBAL);
    courts();
    std::thread::spawn(|| {
        let nom = "fil de la zone";
        let zone = crate::zone::Zone::creer("EssaiZoneRepos", "Essai").unwrap();
        let _i = inscrire(nom, None);
        let vus = std::rc::Rc::new(std::cell::Cell::new(None));
        let notes = vus.clone();
        zone.completer(Box::new(move |_, msg, _, _| {
            if msg == WM_APP + 50 {
                notes.set(fil_au_repos(nom));
            }
            None
        }));
        au_repos();
        // SAFETY: fenêtre de ce fil, message sans pointeur.
        unsafe { SendMessageW(HWND(zone.fenetre() as *mut _), WM_APP + 50, None, None) };
        assert_eq!(vus.get(), Some(false), "traité sans être surveillé");
        assert_eq!(fil_au_repos(nom), Some(true), "pas retourné au repos");
    })
    .join()
    .unwrap();
}

/// C-133 : un réveil des autres fenêtres qui se perdrait est refait par la sonde, qui ne tient
/// plus pour au repos le fil des fenêtres que du travail attend.
#[test]
fn un_reveil_sort_le_fil_des_fenetres_du_repos() {
    use crate::bords::fenetres::surveillance::FIL_DES_FENETRES;
    let _g = verrou(&GLOBAL);
    courts();
    std::thread::spawn(|| {
        let _i = inscrire(FIL_DES_FENETRES, None);
        battement();
        au_repos();
        assert_eq!(fil_au_repos(FIL_DES_FENETRES), Some(true));
        crate::autres_fenetres::AutresFenetres::default().redessiner();
        assert_eq!(fil_au_repos(FIL_DES_FENETRES), Some(false));
    })
    .join()
    .unwrap();
}
