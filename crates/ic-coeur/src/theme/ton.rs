//! Le ton d'un texte ou d'un bandeau ([`Ton`]) : sa couleur, son glyphe, le fond d'un bandeau de
//! ce ton, et l'allure de la sous-ligne d'un choix illustré. Le dessin vit dans
//! `interface_commune::bandeau`, `pastilles` et `toutes_faites`.

use super::couleurs::{Palette, Rgb};
use super::icones;

/// Le ton d'un texte ou d'un bandeau : ce qu'il dit, par sa couleur (le statut d'une fenêtre
/// simple, la sous-ligne d'un choix illustré, le bandeau du volet).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ton {
    /// Rien à signaler : la couleur du texte courant.
    #[default]
    Normal,
    /// Bien fini (vert).
    Bon,
    /// En cours, en attente (orange).
    EnCours,
    /// À regarder : jaune foncé en clair, jaune en sombre (la couleur « attention » de
    /// Windows 11, la même que l'orange d'état).
    Attention,
    /// Un problème (rouge).
    Probleme,
}

// Des fonctions libres : des méthodes se verraient dans l'API de la bibliothèque, à travers sa
// façade.
/// La couleur d'un texte de ce ton, lisible sur le fond du thème.
pub fn couleur_du_ton(ton: Ton, p: &Palette) -> Rgb {
    match ton {
        Ton::Normal => p.texte,
        Ton::Bon => p.vert,
        Ton::EnCours | Ton::Attention => p.orange,
        Ton::Probleme => p.rouge,
    }
}

/// Le glyphe qui dit ce ton : information, coche, flèches en cercle, triangle, croix. L'état du
/// volet le prend ici aussi (`contrat::icone_et_couleur`) : une seule table.
pub fn glyphe_du_ton(ton: Ton) -> char {
    match ton {
        Ton::Normal => icones::A_PROPOS,
        Ton::Bon => icones::COCHE,
        Ton::EnCours => icones::MISE_A_JOUR,
        Ton::Attention => icones::ATTENTION,
        Ton::Probleme => icones::PROBLEME,
    }
}

/// Le fond d'un bandeau de ce ton (les « InfoBar » de Windows 11 : information, succès,
/// attention, erreur), en clair ou en sombre.
pub fn fond_bandeau(ton: Ton, sombre: bool) -> Rgb {
    match (ton, sombre) {
        (Ton::Normal | Ton::EnCours, false) => Rgb::hex(0xF6F6F6),
        (Ton::Normal | Ton::EnCours, true) => Rgb::hex(0x2E2E2E),
        (Ton::Bon, false) => Rgb::hex(0xDFF6DD),
        (Ton::Bon, true) => Rgb::hex(0x393D1B),
        (Ton::Attention, false) => Rgb::hex(0xFFF4CE),
        (Ton::Attention, true) => Rgb::hex(0x433519),
        (Ton::Probleme, false) => Rgb::hex(0xFDE7E9),
        (Ton::Probleme, true) => Rgb::hex(0x442726),
    }
}

/// La couleur du glyphe d'un bandeau : celle de son ton, l'accent pour une information.
pub fn couleur_glyphe_bandeau(ton: Ton, p: &Palette) -> Rgb {
    match ton {
        Ton::Normal => p.accent,
        Ton::Bon | Ton::EnCours | Ton::Attention | Ton::Probleme => couleur_du_ton(ton, p),
    }
}

/// La couleur de la sous-ligne d'un choix illustré et son glyphe : un ton (autre que `Normal`)
/// la colore ; les tons qui alertent mettent aussi leur glyphe devant.
pub fn style_sous_ligne(ton: Option<Ton>, p: &Palette) -> (Rgb, Option<char>) {
    let teinte = match ton {
        None | Some(Ton::Normal) => p.texte_secondaire,
        Some(t) => couleur_du_ton(t, p),
    };
    (teinte, glyphe_sous_ligne(ton))
}

/// Le glyphe devant une sous-ligne : seulement pour les tons qui alertent (`Attention`,
/// `Probleme`).
pub fn glyphe_sous_ligne(ton: Option<Ton>) -> Option<char> {
    match ton {
        Some(t @ (Ton::Attention | Ton::Probleme)) => Some(glyphe_du_ton(t)),
        None | Some(Ton::Normal | Ton::Bon | Ton::EnCours) => None,
    }
}

#[cfg(test)]
mod essais {
    use super::super::couleurs::{ChoixWindows, contraste};
    use super::*;

    fn palette(sombre: bool) -> Palette {
        Palette::de(&ChoixWindows {
            sombre,
            ..Default::default()
        })
    }

    /// Chaque ton a son fond, son glyphe et un texte lisible dessus, en clair comme en sombre
    /// (le texte à 4,5:1, le glyphe à 3:1).
    #[test]
    fn tons_lisibles_en_clair_et_en_sombre() {
        for sombre in [false, true] {
            let p = palette(sombre);
            for ton in [Ton::Normal, Ton::Bon, Ton::EnCours, Ton::Attention, Ton::Probleme] {
                let fond = fond_bandeau(ton, sombre);
                assert!(contraste(p.texte, fond) >= 4.5, "{ton:?}, sombre = {sombre}");
                assert!(
                    contraste(couleur_glyphe_bandeau(ton, &p), fond) >= 3.0,
                    "{ton:?}, sombre = {sombre}"
                );
            }
            // La bande « attention » est jaune : plus de rouge et de vert que de bleu.
            let j = fond_bandeau(Ton::Attention, sombre);
            assert!(j.0 > j.2 && j.1 > j.2, "{j:?}");
        }
    }

    /// Le ton de la sous-ligne : rien ou `Normal`, le gris d'avant sans glyphe ; `Attention`, le
    /// jaune foncé (clair) ou jaune (sombre) de Windows avec le triangle ; `Probleme`, le rouge
    /// et sa croix ; `Bon` et `EnCours`, leur couleur seule.
    #[test]
    fn ton_de_la_sous_ligne() {
        for sombre in [false, true] {
            let p = palette(sombre);
            let gris = (p.texte_secondaire, None);
            assert_eq!(style_sous_ligne(None, &p), gris);
            assert_eq!(style_sous_ligne(Some(Ton::Normal), &p), gris);
            assert_eq!(
                style_sous_ligne(Some(Ton::Attention), &p),
                (p.orange, Some(icones::ATTENTION))
            );
            assert_eq!(
                style_sous_ligne(Some(Ton::Probleme), &p),
                (p.rouge, Some(icones::PROBLEME))
            );
            assert_eq!(style_sous_ligne(Some(Ton::Bon), &p), (p.vert, None));
            assert_eq!(style_sous_ligne(Some(Ton::EnCours), &p), (p.orange, None));
            // Lisible sur le fond du volet, en clair comme en sombre.
            assert!(contraste(p.orange, p.fond_menu) >= 4.5, "sombre = {sombre}");
        }
    }
}
