//! Le contrôle des polices (règles : interface Windows 11, point 4) : chaque icône et chaque
//! caractère affiché existent dans les polices de Windows (bloc L de la refonte ; le mode
//! d'emploi, avec un exemple, est sur son chemin public : `interface_commune::verification`).
//! Lit les fichiers de polices du PC, sans `unsafe`.
//!
//! Polices absentes du PC, les contrôles rendent `Err` : le test le dit et saute.

use skrifa::{FontRef, MetadataProvider};

use crate::bords::systeme::polices;

/// Un caractère absent d'une police.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Absent {
    /// Le caractère qui manque.
    pub caractere: char,
    /// Le fichier de la police où il manque.
    pub police: &'static str,
    /// D'où vient le caractère (un nom de fichier source, ou « icônes »).
    pub source: String,
}

/// La police contient-elle ce caractère ?
pub fn contient(police: &[u8], c: char) -> bool {
    FontRef::new(police).is_ok_and(|f| f.charmap().map(c).is_some())
}

fn presentes(noms: &[&'static str]) -> Vec<(&'static str, Vec<u8>)> {
    noms.iter()
        .filter_map(|n| Some((*n, polices::lire(n)?)))
        .collect()
}

/// Les icônes qui manquent dans Segoe Fluent Icons ou dans Segoe MDL2 Assets (le repli).
/// `Err` : aucune des deux polices n'est sur ce PC.
pub fn icones_absentes(icones: &[char]) -> Result<Vec<Absent>, String> {
    let polices = presentes(&[polices::ICONES_FLUENT, polices::ICONES_MDL2]);
    if polices.is_empty() {
        return Err("ni Segoe Fluent Icons ni Segoe MDL2 Assets sur ce PC".into());
    }
    let mut absents = Vec::new();
    for (nom, donnees) in &polices {
        for &c in icones {
            if !contient(donnees, c) {
                absents.push(Absent {
                    caractere: c,
                    police: nom,
                    source: "icônes".into(),
                });
            }
        }
    }
    Ok(absents)
}

/// Les caractères de ces textes (nom de la source, texte) qui manquent dans une police de
/// texte de Windows présente sur ce PC (Segoe UI Variable, Segoe UI, Segoe UI Semibold). On
/// passe le texte de tout fichier qui fabrique ce qui s'affiche : chaque caractère est
/// vérifié, commentaires compris. Les caractères de commande (retour à la ligne…) ne
/// comptent pas, ni ceux de la zone privée d'Unicode (les icônes, vérifiées par
/// [`icones_absentes`]). `Err` : aucune police de texte sur ce PC.
pub fn caracteres_absents(sources: &[(&str, &str)]) -> Result<Vec<Absent>, String> {
    let polices = presentes(&[polices::SEGOE_VARIABLE, polices::SEGOE, polices::SEGOE_SEMIBOLD]);
    if polices.is_empty() {
        return Err("ni Segoe UI Variable ni Segoe UI sur ce PC".into());
    }
    let mut absents: Vec<Absent> = Vec::new();
    for (source, texte) in sources {
        for c in texte.chars().filter(|c| !c.is_control() && !zone_privee(*c)) {
            for (nom, donnees) in &polices {
                let deja = absents.iter().any(|a| a.caractere == c && a.police == *nom);
                if !deja && !contient(donnees, c) {
                    absents.push(Absent {
                        caractere: c,
                        police: nom,
                        source: (*source).to_string(),
                    });
                }
            }
        }
    }
    Ok(absents)
}

/// La zone privée d'Unicode, où sont les icônes de Segoe Fluent Icons.
fn zone_privee(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
}

/// Les logos (glyphes de pastille ou de menu) que la police d'icônes de ce PC n'a pas : à la
/// place de chacun, la **lettre** s'affiche. Le logiciel les vérifie dans ses tests comme ses
/// propres icônes ([`icones_absentes`] contrôle Segoe Fluent Icons et Segoe MDL2 Assets ;
/// celle-ci seulement la police réellement chargée, celle qui sert au dessin). `Err` : aucune
/// police d'icônes sur ce PC.
pub fn logos_absents(logos: &[char]) -> Result<Vec<char>, String> {
    if polices::polices().is_err() {
        return Err("ni Segoe Fluent Icons ni Segoe MDL2 Assets sur ce PC".into());
    }
    Ok(logos
        .iter()
        .copied()
        .filter(|&c| !polices::icone_disponible(c))
        .collect())
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::dessin::polices::icone_posee;
    use crate::pastilles::{Marque, marque};

    /// Un glyphe absent de la police d'icônes (Windows 10 : Segoe MDL2 Assets n'a pas tout)
    /// redonne la lettre : jamais un carré vide.
    #[test]
    fn glyphe_absent_redonne_la_lettre() {
        let sans_police = |_: char| false;
        let avec_police = |_: char| true;
        assert_eq!(
            marque(Some('\u{E977}'), Some('F'), sans_police),
            Some(Marque::Lettre('F'))
        );
        assert_eq!(
            marque(Some('\u{E977}'), Some('F'), avec_police),
            Some(Marque::Logo('\u{E977}'))
        );
        assert_eq!(marque(None, Some('F'), avec_police), Some(Marque::Lettre('F')));
        // Pas de lettre ni de glyphe disponible : rien, jamais un carré.
        assert_eq!(marque(Some('\u{E977}'), None, sans_police), None);
        // Seul le glyphe qui manque retombe sur la lettre.
        let seulement_fixe = |c: char| c == '\u{E977}';
        assert_eq!(
            marque(Some('\u{EC59}'), Some('B'), seulement_fixe),
            Some(Marque::Lettre('B'))
        );
    }

    /// Sur un PC sans Segoe Fluent Icons ni MDL2 Assets, rien n'est « disponible ».
    #[test]
    fn la_police_chargee_repond_comme_le_controle() {
        let logos = [
            '\u{E977}', '\u{E7F8}', '\u{E7F4}', '\u{E70A}', '\u{EC59}', '\u{E7FC}',
        ];
        match logos_absents(&logos) {
            Ok(absents) => {
                // Ce qui manque à la police chargée redonne la lettre ; le reste est dessiné.
                for c in logos {
                    assert_eq!(!absents.contains(&c), polices::icone_disponible(c));
                }
            }
            // Pas de police d'icônes ici.
            Err(_) => assert!(logos.iter().all(|&c| !polices::icone_disponible(c))),
        }
        // Un caractère qui n'existe dans aucune police d'icônes : la lettre.
        assert!(!polices::icone_disponible('\u{F8FE}'));
    }

    /// La seule réponse (la police posée dans egui, interrogée par le dessin) dit comme le
    /// fichier de la police d'icônes lue au démarrage, lu ici octet par octet ; seule la police
    /// d'icônes compte, pas celle du texte qui la complète dans sa famille (« A »). Sans police
    /// d'icônes, l'essai échoue en le disant : il ne passe jamais à vide. Et au moins un des
    /// glyphes essayés est présent : sinon les deux réponses vaudraient `false` sans rien prouver.
    #[test]
    fn la_police_posee_repond_comme_la_police_lue() {
        let Some(fichier) = polices::polices()
            .ok()
            .and_then(|d| d.font_data.get(ic_coeur::theme::polices::ICONES).cloned())
        else {
            panic!(
                "ni Segoe Fluent Icons ni Segoe MDL2 Assets sur ce PC : cet essai ne peut rien \
                 vérifier (il échoue plutôt que de passer à vide)"
            );
        };
        let lue = |c: char| contient(AsRef::<[u8]>::as_ref(&*fichier.font), c);
        let ctx = egui::Context::default();
        ctx.set_fonts(polices::polices_ou_vides());
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |_| {});
        sortie.textures_delta.clear();
        let essayes = [
            '\u{E977}', '\u{E7F8}', '\u{E7F4}', '\u{E70A}', '\u{EC59}', '\u{E7FC}', '\u{F8FE}', 'A',
        ];
        assert!(
            essayes.iter().any(|&c| lue(c)),
            "aucun des glyphes essayés n'est dans la police d'icônes : l'essai ne prouverait rien"
        );
        for c in essayes {
            assert_eq!(icone_posee(&ctx, c), lue(c), "{c:?}");
            assert_eq!(polices::icone_disponible(c), lue(c), "{c:?}");
        }
    }
}
