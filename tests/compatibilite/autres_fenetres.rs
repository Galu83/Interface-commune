//! Ce que `main` a ajouté à `autres_fenetres` (C-124, C-131), à `systeme` (C-131) et à
//! `toutes_faites` (C-141).

use interface_commune as ic;

use ic::autres_fenetres::{AutresFenetres, Ouverture};

#[test]
fn les_noms_et_les_signatures_restent() {
    const { assert!(ic::autres_fenetres::GARAGE_MAX == 4) };
    let _: fn(&AutresFenetres) -> usize = AutresFenetres::gardees;
    let _: fn(&Ouverture, &Ouverture) -> bool = Ouverture::meme_forme;
    let _: fn(Ouverture, Option<[i32; 2]>) -> Ouverture = Ouverture::loin_de;
    let o = Ouverture::new("Exemple", [320.0, 160.0]);
    let sans: Option<[i32; 2]> = o.loin_de;
    assert_eq!(sans, None, "centrée comme avant");
    assert_eq!(o.loin_de(Some([5, 5])).loin_de, Some([5, 5]));
    let _: fn() -> ic::systeme::Ressources = ic::systeme::ressources;
    let r = ic::systeme::Ressources::default();
    let _: (u64, u32, u32, u32) = (r.memoire_privee, r.objets_user, r.objets_gdi, r.poignees);
}

/// Depuis quand une fenêtre toute faite est à l'écran (C-141).
#[test]
fn la_poignee_dit_depuis_quand_la_fenetre_est_montree() {
    use ic::toutes_faites::{FenetreLecture, FenetreSimple};
    let _: fn(&FenetreSimple) -> Option<std::time::Instant> = FenetreSimple::montree_depuis;
    let _: fn(&FenetreLecture) -> Option<std::time::Instant> = FenetreLecture::montree_depuis;
}
