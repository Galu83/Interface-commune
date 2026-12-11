//! C-130, la remarque de l'Atelier Master (docs/REPORT.md, § 4) : une demande qui **n'a pas pu
//! partir** (plus personne ne la lira) ne fait pas attendre le fil des fenêtres par la sonde.
//!
//! Le défaut : `Demandes::send` le faisait attendre même sur un envoi raté ; un fil encore inscrit
//! et au repos (un logiciel qui tient sa propre boucle, et garde l'inscription plus longtemps que
//! le récepteur) était alors dit bloqué, à tort.

use std::time::Duration;

use interface_commune::fenetres::canal;
use interface_commune::sonde;

mod faux_fil;

use faux_fil::{FauxFil, volet};

#[test]
fn une_demande_refusee_ne_fait_attendre_personne() {
    let (demandes, reception) = canal();
    let fil = FauxFil::lancer(|| {});

    // Le récepteur lâché : l'envoi rend une erreur, et le fil reste au repos.
    drop(reception);
    assert!(demandes.send(volet()).is_err(), "plus personne ne reçoit");
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(true));

    // Bien plus que le délai de blocage (500 ms) : la sonde ne le dit jamais bloqué.
    std::thread::sleep(Duration::from_millis(1_500));
    assert_eq!(fil.lignes("« fenêtres »"), Vec::<String>::new());
    assert_eq!(sonde::fil_au_repos("fenêtres"), Some(true));
}
