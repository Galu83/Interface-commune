//! Les images de référence de la fenêtre « Signaler un problème » (C-140).

use interface_commune::capture::{self, Image, Options};
use interface_commune::signaler::{self, EtatSignaler};
use interface_commune::textes;

use super::{a_150, clair, sombre, theme};

/// La fenêtre « Signaler un problème » : ses deux écrans, un échec, le texte agrandi (150 %, et
/// 200 % dans la plus petite fenêtre), en anglais.
pub fn images() -> Vec<(String, Result<Image, String>)> {
    let fenetre = |t: &textes::Textes, taille: [f32; 2], o: Options, mut e: EtatSignaler| {
        capture::dessin(taille.into(), o, |ui, p| {
            signaler::dessiner(ui, p, t, &mut e);
        })
    };
    let decrit = || {
        let mut e = EtatSignaler::default();
        e.description = "Le volet ne s'ouvre plus après une mise en veille.\nLe menu, lui, marche.".into();
        e
    };
    let rapport = || {
        let mut e = EtatSignaler::default();
        e.rapport_pret(RAPPORT);
        e
    };
    let mut echec = decrit();
    echec.preparation_ratee("Le journal ne peut pas être lu pour l'instant.");
    let (fr, taille, petite) = (&textes::FRANCAIS, signaler::TAILLE, signaler::TAILLE_MIN);
    let a_200 = Options {
        echelle: 2.0,
        ..clair()
    };
    let mut images = vec![
        ("signaler-echec-clair".into(), fenetre(fr, taille, clair(), echec)),
        (
            "signaler-rapport-clair-150".into(),
            fenetre(fr, taille, a_150(clair()), rapport()),
        ),
        (
            "signaler-rapport-petite-clair-200".into(),
            fenetre(fr, petite, a_200, rapport()),
        ),
        (
            "signaler-description-anglais-clair".into(),
            fenetre(&textes::ANGLAIS, taille, clair(), EtatSignaler::default()),
        ),
    ];
    for o in [clair(), sombre()] {
        let th = theme(o);
        images.push((
            format!("signaler-description-{th}"),
            fenetre(fr, taille, o, decrit()),
        ));
        images.push((
            format!("signaler-rapport-{th}"),
            fenetre(fr, taille, o, rapport()),
        ));
    }
    images
}

/// Un rapport inventé.
const RAPPORT: &str = "Fictif 2.4.0
Windows 11

Ce qui s'est passé :
Le volet ne s'ouvre plus après une mise en veille.

Les dernières lignes du journal :
+00:00:00 [info] demarrage : Fictif 2.4.0 démarre.
+00:00:01 [info] ecrans : 2 écrans trouvés.
+00:12:31 [info] veille : le PC se met en veille.
+00:47:02 [info] veille : Windows sort de veille.
+00:47:03 [attention] ecrans : 1 écran trouvé au lieu de 2, celui de <nom#4f2a> ne répond pas ; nouvel essai dans 2 secondes.
+00:47:05 [erreur] volet : le dessin du volet a échoué (répété 12 fois).
+00:48:40 [info] menu : « Ouvrir le journal » choisi.
";
