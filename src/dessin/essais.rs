//! Ce qui sert aux essais du dessin : les polices du PC, que les bords lisent et posent dans
//! egui comme le fait chaque fenêtre.

/// Pose sur `ctx` les polices de Windows (des familles vides si le PC ne les a pas) : les essais du
/// dessin mesurent le texte comme à l'écran.
pub(crate) fn poser_les_polices(ctx: &egui::Context) {
    ctx.set_fonts(crate::bords::systeme::polices::polices_ou_vides());
}

/// Les polices de Windows sont-elles sur ce PC ? (Sans elles, le texte n'a pas de taille.)
pub(crate) fn polices_du_pc() -> bool {
    crate::bords::systeme::polices::polices().is_ok()
}
