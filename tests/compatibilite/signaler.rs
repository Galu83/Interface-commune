//! Ce que prend un logiciel de la fenêtre « Signaler un problème » (C-136 à C-140).

use interface_commune as ic;
use interface_commune::signaler::{BoutonSignaler, Ecran, EtatSignaler, Geste, Preparer};

/// Ce qu'un logiciel passe : une fonction, ou une méthode qui reçoit la description.
fn rapport(description: String) -> Result<String, String> {
    Ok(description)
}

#[test]
fn les_noms_et_les_signatures_restent() {
    let _: fn(
        &ic::autres_fenetres::AutresFenetres,
        &dyn ic::Reglages,
        fn(String) -> Result<String, String>,
    ) -> bool = |autres, reglages, preparer| ic::signaler::ouvrir(autres, reglages, preparer);
    let _: &Preparer = &rapport;
    let _: &str = ic::signaler::CLE;
    let _: [[f32; 2]; 2] = [ic::signaler::TAILLE, ic::signaler::TAILLE_MIN];
    let _: usize = ic::signaler::DESCRIPTION_MAX;
    let _: fn(&mut egui::Ui, &ic::Palette, &ic::Textes, &mut EtatSignaler) -> Option<Geste> =
        ic::signaler::dessiner;
    let _: fn(&EtatSignaler) -> Ecran = EtatSignaler::ecran;
    let _: fn(&mut EtatSignaler, &str) = EtatSignaler::rapport_pret;
    let _: fn(&mut EtatSignaler, &str) = EtatSignaler::preparation_ratee;
}

/// Ses champs publics, et chaque variante de ses types.
#[test]
fn les_champs_et_les_variantes_restent() {
    let mut e = EtatSignaler::default();
    let (_, _): (&mut String, &mut String) = (&mut e.description, &mut e.rapport);
    let (_, _): (&Vec<(BoutonSignaler, egui::Rect)>, egui::Rect) = (&e.boutons_dessines, e.champ_dessine);
    let _ = [Ecran::Description, Ecran::Rapport];
    let _ = [
        BoutonSignaler::Continuer,
        BoutonSignaler::Annuler,
        BoutonSignaler::Copier,
        BoutonSignaler::Enregistrer,
        BoutonSignaler::Fermer,
    ];
    let _ = [
        Geste::Continuer,
        Geste::Copier(String::new()),
        Geste::Enregistrer,
        Geste::Fermer,
    ];
}

#[test]
fn les_textes_restent() {
    let t = &ic::textes::FRANCAIS;
    let _: [&str; 19] = [
        t.signaler_titre,
        t.signaler_question,
        t.signaler_rien_envoye,
        t.signaler_indice,
        t.signaler_limite,
        t.signaler_continuer,
        t.signaler_annuler,
        t.signaler_preparation,
        t.signaler_echec,
        t.signaler_rapport,
        t.signaler_relire,
        t.signaler_copier,
        t.signaler_copie,
        t.signaler_copie_refusee,
        t.signaler_enregistrer,
        t.signaler_enregistre,
        t.signaler_enregistrement_refuse,
        t.signaler_fichier,
        t.signaler_genre_fichier,
    ];
}
