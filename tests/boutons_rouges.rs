//! Un bouton rouge (`Genre::Danger`) ajouté sans `dessin::sensible` ne passe pas (C-145,
//! `docs/SECURITE.md`). L'oubli ne se voit ni à l'écran, ni à la compilation : cet essai lit tout
//! `src/` et demande que chaque `Danger` soit dans les parenthèses d'un `sensible(…)`, ou dans la
//! liste ci-dessous avec sa raison.
//!
//! Hors de portée : un bouton qui détruit sans être rouge (« Installer maintenant »), ou un texte
//! peint en rouge sans `Genre::Danger`. `tests/boutons_sensibles.rs` essaie chaque bouton connu.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "dans un essai, un échec doit arrêter l'essai"
)]

use std::fs;
use std::path::Path;

#[path = "commun/sources.rs"]
mod sources;
use sources::sources;
#[path = "commun/code_lu.rs"]
mod code_lu;
use code_lu::{code_seul, dans_sensible, mot_seul};

/// Une ligne qui nomme `Danger` hors de `sensible`, et pourquoi c'est permis.
struct Permise {
    fichier: &'static str,
    /// La ligne de code entière, sans ses espaces de bord ni ses textes entre guillemets.
    ligne: &'static str,
    #[expect(dead_code, reason = "écrite pour qui relit la liste")]
    raison: &'static str,
}

/// Les seules lignes permises. Un bouton qui **fait** l'action n'a rien à faire ici : il se met
/// dans `sensible`. Jamais une aide qui dessine un bouton rouge (`bouton_rouge(…)`) : permise une
/// fois ici, elle servirait ensuite partout sans être vue.
const PERMISES: [Permise; 8] = [
    Permise {
        fichier: "src/dessin/controles/base.rs",
        ligne: "Danger,",
        raison: "la définition du genre",
    },
    Permise {
        fichier: "src/dessin/controles/base.rs",
        ligne: "Genre::Normal | Genre::Danger => (",
        raison: "le dessin d'un bouton : le fond",
    },
    Permise {
        fichier: "src/dessin/controles/base.rs",
        ligne: "if genre == Genre::Danger { p.rouge } else { p.texte },",
        raison: "le dessin d'un bouton : la couleur du texte",
    },
    Permise {
        fichier: "src/dessin/parametres/general.rs",
        ligne: "let r = bouton(ui, p, None, t.effacer_le_journal, Genre::Danger);",
        raison: "ne fait que poser la question ; « Oui, effacer » est sensible",
    },
    Permise {
        fichier: "src/dessin/parametres/general.rs",
        ligne: "let r = bouton(ui, p, None, t.retablir_bouton, Genre::Danger);",
        raison: "ne fait que poser la question ; « Oui, rétablir » est sensible",
    },
    Permise {
        fichier: "src/dessin/toutes_faites/simple.rs",
        ligne: "self.genre = Genre::Danger;",
        raison: "le genre choisi par le logiciel ; `boutons` le dessine dans `sensible`",
    },
    Permise {
        fichier: "src/dessin/toutes_faites/simple.rs",
        ligne: "(t.confirmer, Genre::Danger)",
        raison: "« Confirmer » : dessiné dans `sensible` par le test du genre, juste après",
    },
    Permise {
        fichier: "src/dessin/toutes_faites/simple.rs",
        ligne: "if b.sensible || g == Genre::Danger {",
        raison: "le test du genre qui choisit `sensible` (essayé par \
                 `fenetre_simple_les_boutons_rouges_sont_sensibles`)",
    },
];

/// Les lignes de ce fichier qui nomment `Danger` hors de `sensible`.
fn rouges_sans_garde(texte: &str) -> Vec<String> {
    let code = code_seul(texte);
    mot_seul(&code, "Danger")
        .filter(|&i| !dans_sensible(&code, i))
        .map(|i| {
            let (avant, suite) = code.split_at(i);
            let debut = avant.rsplit('\n').next().unwrap_or("");
            let fin = suite.lines().next().unwrap_or("");
            format!("{debut}{fin}").trim().to_string()
        })
        .collect()
}

#[test]
fn aucun_bouton_rouge_hors_de_sensible() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut trouvees = Vec::new();
    for chemin in sources(&racine.join("src")) {
        let texte = fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
        let relatif = chemin.strip_prefix(racine).unwrap_or(&chemin);
        let fichier = relatif.to_string_lossy().replace('\\', "/");
        trouvees.extend(
            rouges_sans_garde(&texte)
                .into_iter()
                .map(|ligne| (fichier.clone(), ligne)),
        );
    }
    // Chaque ligne permise ne sert qu'une fois : sa copie, ailleurs dans le fichier, est refusée.
    for p in &PERMISES {
        let rang = trouvees
            .iter()
            .position(|(fichier, ligne)| fichier == p.fichier && ligne == p.ligne);
        let rang = rang.unwrap_or_else(|| {
            panic!(
                "ligne permise introuvable dans {} (à retirer ou à corriger ici) : {}",
                p.fichier, p.ligne
            )
        });
        trouvees.remove(rang);
    }
    assert!(
        trouvees.is_empty(),
        "bouton rouge hors de `dessin::sensible` : un autre programme pourrait le cliquer (C-145). \
         L'entourer de `sensible(ui, |ui| …)` ; s'il ne fait que poser une question, l'ajouter à \
         PERMISES avec sa raison : {trouvees:#?}"
    );
}

/// L'essai voit le bouton fautif, où qu'il soit, et laisse les autres.
#[test]
fn un_bouton_rouge_oublie_se_voit() {
    let fautif = "if bouton(ui, p, None, t.oui, Genre::Danger).clicked() {";
    assert_eq!(rouges_sans_garde(fautif), [fautif]);
    for garde in [
        "if sensible(ui, |ui| bouton(ui, p, None, t.oui, Genre::Danger)).clicked() {",
        "dessin::sensible(ui, |ui| {\n    f(a);\n    bouton(ui, p, None, \")\", Genre::Danger)\n})",
        "// Genre::Danger\n/* Danger */ f(\"Danger\", r#\"a\" Danger\"#, 'D', '\"');",
        "f(Dangereux, EnDanger, Danger_);",
    ] {
        assert_eq!(rouges_sans_garde(garde), [""; 0], "{garde}");
    }
    // Après un bouton gardé, derrière un texte trompeur, dans un autre appel, sous un autre nom.
    for (code, ligne) in [
        ("sensible(ui, f);\nbouton(Genre::Danger)", "bouton(Genre::Danger)"),
        (
            "sensible(ui, \"(\");\nbouton(Genre::Danger)",
            "bouton(Genre::Danger)",
        ),
        ("f(\"// sensible(\", Genre::Danger)", "f( , Genre::Danger)"),
        ("insensible(ui, Genre::Danger)", "insensible(ui, Genre::Danger)"),
        (
            "fn f<'a>(x: &'a str) { b(Danger) }",
            "fn f<'a>(x: &'a str) { b(Danger) }",
        ),
        ("use Genre::{Danger as G};", "use Genre::{Danger as G};"),
    ] {
        assert_eq!(rouges_sans_garde(code), [ligne], "{code}");
    }
}
