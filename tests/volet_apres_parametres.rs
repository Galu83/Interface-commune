//! C-130 : après les Paramètres ouverts puis fermés, chaque clic sur l'icône ouvre encore le
//! volet ou le petit menu, et une demande pour la surface déjà montrée n'est plus ignorée en
//! silence.
//!
//! Le défaut vu sur un PC (après des heures de marche et un écran retiré puis remis pendant la
//! nuit) : le petit menu s'ouvre, un double-clic ouvre les Paramètres, ils sont fermés ; puis
//! plus aucun clic n'ouvre rien, sans un mot au journal. Ici, la même suite : le petit menu, un
//! premier clic (le volet) suivi des Paramètres (le double-clic), les Paramètres fermés, puis des
//! clics gauche et droit en alternance ; chacun doit ouvrir sa surface, et le journal ne doit dire
//! ni demande pas lue ni ouverture annulée. En fenêtre voilée, cette suite ne reproduit pas le
//! défaut (il demande une vraie fenêtre montrée) : l'essai garde le chemin, et vérifie la ligne
//! du journal d'une demande pour la surface déjà montrée (avant C-130 : aucune).
//!
//! Le fil des fenêtres est inscrit à la sonde comme le fait `Horloge`. Rien n'est vu : la
//! fenêtre est voilée (`fenetre_voilee`) et les Paramètres restent cachés
//! (`autres_fenetres::garder_cachees`). Un seul essai dans ce fichier : winit n'accepte qu'une
//! boucle de fenêtres par programme.

#![cfg(windows)]

use std::time::Duration;

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::Ouvert;
use interface_commune::theme::Surface;
use interface_commune::{parametres, systeme};

mod fenetre_voilee;

use fenetre_voilee::Montage;

/// Ferme la surface montrée et laisse passer plus que l'anti-rebond : le clic suivant n'est pas
/// pris pour celui qui a fermé.
fn fermer(m: &Montage) {
    m.fermer();
    std::thread::sleep(Duration::from_millis(500));
}

/// Le double-clic : le volet (premier clic), puis les Paramètres, fermés ensuite ; la fenêtre du
/// volet retourne au repos.
fn ouvrir_puis_fermer_les_parametres(m: &Montage) {
    m.cliquer(Surface::Volet);
    std::thread::sleep(Duration::from_millis(300));
    m.liens.montrer_page(&m.demandes, None);
    m.attendre("les Paramètres ouverts", || !m.liens.autres.cles().is_empty());
    std::thread::sleep(Duration::from_secs(1));
    m.liens.autres.fermer(parametres::CLE_FENETRE);
    m.attendre("les Paramètres fermés", || m.liens.autres.cles().is_empty());
    m.attendre("la fenêtre du volet au repos", || {
        m.liens.ouvert() == Ouvert::Rien && systeme::vue_reduite(m.fenetre)
    });
    std::thread::sleep(Duration::from_secs(1));
}

#[test]
fn chaque_clic_ouvre_apres_les_parametres() {
    garder_cachees(true);
    let m = Montage::lancer(|_| {});

    // Le petit menu, puis les Paramètres par un double-clic.
    m.ouvrir(Surface::Menu);
    fermer(&m);
    ouvrir_puis_fermer_les_parametres(&m);

    // Les clics d'après, gauche et droit en alternance : chacun ouvre sa surface.
    for s in [Surface::Volet, Surface::Menu, Surface::Volet, Surface::Menu] {
        m.ouvrir(s);
        fermer(&m);
    }
    for perdu in ["pas lue", "annulée", "en retard"] {
        assert_eq!(m.lignes(perdu), 0, "{perdu} : {:#?}", m.tout_le_journal());
    }

    // Une demande pour la surface déjà montrée : une ligne au journal (avant : rien).
    m.ouvrir(Surface::Volet);
    m.cliquer(Surface::Volet);
    m.attendre("la demande en double notée", || {
        m.lignes("le volet est déjà montré") >= 1
    });
    assert_eq!(m.liens.ouvert(), Ouvert::Surface(Surface::Volet));
    fermer(&m);

    let _ = m.finir();
    garder_cachees(false);
}
