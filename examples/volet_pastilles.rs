//! Le volet d'un partage de clavier et de souris inventé : une rangée d'ordinateurs en
//! pastilles et des choix illustrés (une case par écran). Sans aucune fenêtre : des captures
//! PNG en clair et en sombre, avec 2 puis 4 ordinateurs, dans le dossier donné. Le choix
//! « Trois écrans » montre le vrai plan des écrans (`Case::place`) ; « Portable seul », un
//! écran débranché (`EtatCase::Debranche`), en pâle à sa place. Enfin, le Portable ne voit
//! plus ses écrans : le bandeau du volet, le badge de sa pastille, ses cases « pas vues »
//! (hachurées), la sous-ligne en jaune, et l'alerte que demande « Bureau » avant de les
//! utiliser.
//!
//! `cargo run --example volet_pastilles [dossier]` (Windows : il faut les polices Segoe).

#![allow(clippy::print_stdout, reason = "un exemple écrit ce qu'il a fait")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use interface_commune::apparence::couleurs_pastilles;
use interface_commune::bandeau::Bandeau;
use interface_commune::briques::{Badge, Brique, Case, Confirmation, EtatCase, Pastille, Ton};
use interface_commune::capture::{self, Options};
use interface_commune::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur};

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

struct Partage {
    identite: Identite,
    ordinateurs: AtomicUsize,
    /// Le Portable ne voit pas ses écrans.
    pas_vus: AtomicBool,
}

impl Reglages for Partage {
    fn identite(&self) -> &Identite {
        &self.identite
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

impl Logiciel for Partage {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Démo".into(),
            ligne: "Prêt · Bureau".into(),
            detail: Some("Clavier et souris : sur ce PC".into()),
        }
    }

    fn bandeau(&self) -> Option<Bandeau> {
        self.pas_vus.load(Ordering::Acquire).then(|| Bandeau {
            ton: Ton::Attention,
            titre: "Le Portable ne voit pas tes 2 écrans".into(),
            phrase: "Vérifie qu'ils sont bien branchés au Portable.".into(),
        })
    }

    fn briques(&self) -> Vec<Brique> {
        let pas_vus = self.pas_vus.load(Ordering::Acquire);
        let n = self.ordinateurs.load(Ordering::Acquire);
        let mut v = vec![
            ordinateurs(n, pas_vus),
            Brique::Section("Ce qu'affichent tes écrans".into()),
        ];
        v.extend(choix_a_deux_ecrans(pas_vus));
        v.extend(choix_sur_le_plan(pas_vus));
        if pas_vus && let Some(bureau) = v.get_mut(2) {
            a_confirmer(bureau);
        }
        if n == 4 {
            v.push(choix(
                "quatre",
                "Les quatre",
                "Un écran par ordinateur",
                "Ctrl+Alt+Maj+F4",
                false,
                (0..4).map(|i| ecran(i, pas_vus)).collect(),
            ));
        }
        v
    }

    fn quitter(&self) {}

    fn noter(&self, _: String) {}
}

/// Les ordinateurs inventés : leur lettre et leur nom.
const ORDINATEURS: [(char, &str); 4] = [('F', "Fixe"), ('P', "Portable"), ('T', "Tour"), ('B', "Bureau")];

/// La rangée des `n` premiers ordinateurs, en pastilles.
fn ordinateurs(n: usize, pas_vus: bool) -> Brique {
    let couleurs = couleurs_pastilles();
    let pastilles = ORDINATEURS
        .into_iter()
        .zip(couleurs)
        .take(n)
        .enumerate()
        .map(|(i, ((lettre, nom), couleur))| Pastille {
            cle: Some(format!("pc{i}")),
            lettre,
            logo: None,
            couleur,
            nom: nom.into(),
            mention: (i == 0).then(|| "ce PC".into()),
            badge: (pas_vus && i == 1).then_some(Badge::Attention),
            glyphe: (i == 0).then_some('\u{E962}'),
            absent: n == 4 && i == 3,
        })
        .collect();
    Brique::Pastilles {
        titre: Some("Ordinateurs".into()),
        pastilles,
    }
}

/// Un écran de l'ordinateur `i`. Ceux du Portable (le second) : pas vus quand il ne les voit plus.
fn ecran(i: usize, pas_vus: bool) -> Case {
    Case {
        lettre: ORDINATEURS.get(i).map(|(lettre, _)| *lettre),
        logo: None,
        couleur: couleurs_pastilles().get(i).copied(),
        etat: if pas_vus && i == 1 {
            EtatCase::PasVue
        } else {
            EtatCase::Normal
        },
        ..Default::default()
    }
}

/// Un choix illustré du volet.
fn choix(cle: &str, texte: &str, sous: &str, rac: &str, actif: bool, cases: Vec<Case>) -> Brique {
    Brique::ChoixIllustre {
        cle: cle.into(),
        texte: texte.into(),
        sous_ligne: Some(sous.into()),
        illustration: cases,
        raccourci: Some(rac.into()),
        actif,
        etiquette_active: Some("Affiché".into()),
        ton_sous_ligne: None,
        confirmer: None,
    }
}

/// Les choix à deux écrans, en rangée.
fn choix_a_deux_ecrans(pas_vus: bool) -> Vec<Brique> {
    let case = |i: usize| ecran(i, pas_vus);
    let veille = Case {
        veille: true,
        ..Default::default()
    };
    vec![
        choix(
            "bureau",
            "Bureau",
            "Fixe à gauche · Portable à droite",
            "Ctrl+Alt+Maj+F1",
            true,
            vec![case(0), case(1)],
        ),
        choix(
            "tout-fixe",
            "Tout sur le fixe",
            "Fixe sur les 2 écrans",
            "Ctrl+Alt+Maj+F2",
            false,
            vec![case(0), case(0)],
        ),
        choix(
            "soiree",
            "Soirée",
            "Fixe à gauche · droite en veille",
            "Ctrl+Alt+Maj+F3",
            false,
            vec![case(0), veille],
        ),
    ]
}

/// Les choix sur le plan des écrans (valeurs inventées) : le fixe, 2560 × 1440, à gauche ; à
/// droite le portable, 2560 × 1440 ; sous lui, son écran intégré, plus petit, 1920 × 1200.
fn choix_sur_le_plan(pas_vus: bool) -> Vec<Brique> {
    let sur_le_bureau = |i: usize, place: [i32; 4]| Case {
        place: Some(place),
        ..ecran(i, pas_vus)
    };
    vec![
        choix(
            "plan",
            "Trois écrans",
            "Fixe à gauche · Portable à droite et dessous",
            "Ctrl+Alt+Maj+F5",
            false,
            vec![
                sur_le_bureau(0, [0, 0, 2560, 1440]),
                sur_le_bureau(1, [2560, 0, 2560, 1440]),
                sur_le_bureau(1, [2560, 1440, 1920, 1200]),
            ],
        ),
        choix(
            "debranche",
            "Portable seul",
            "L'écran de droite est débranché",
            "Ctrl+Alt+Maj+F6",
            false,
            vec![
                sur_le_bureau(0, [0, 0, 2560, 1440]),
                Case {
                    etat: EtatCase::Debranche,
                    ..sur_le_bureau(1, [2560, 0, 2560, 1440])
                },
                sur_le_bureau(1, [2560, 1440, 1920, 1200]),
            ],
        ),
    ]
}

/// « Bureau » utilise les écrans que le Portable ne voit pas : sa sous-ligne le dit en jaune,
/// et il demande une confirmation.
fn a_confirmer(b: &mut Brique) {
    if let Brique::ChoixIllustre {
        sous_ligne,
        ton_sous_ligne,
        confirmer,
        ..
    } = b
    {
        *sous_ligne = Some("Écran 1 et Écran 2 : pas vus par le Portable".into());
        *ton_sous_ligne = Some(Ton::Attention);
        *confirmer = Some(Confirmation {
            titre: "Écran 1 et Écran 2 resteront noirs".into(),
            phrase: "Le Portable ne les voit pas. Vérifie qu'ils sont bien branchés à lui, puis réessaie."
                .into(),
            confirmer: "Afficher quand même".into(),
            annuler: "Annuler".into(),
        });
    }
}

fn main() -> Result<(), String> {
    let dossier = std::env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        std::env::var_os("CARGO_MANIFEST_DIR")
            .map_or_else(|| PathBuf::from("."), PathBuf::from)
            .join(".local")
            .join("essais")
            .join("volet-pastilles")
    });
    let l = Partage {
        identite: Identite {
            nom: "Démo".into(),
            version: "1.2.3".into(),
            licence: "MIT".into(),
            description: "Un logiciel inventé pour les essais.".into(),
            icone,
            logo: None,
        },
        ordinateurs: AtomicUsize::new(2),
        pas_vus: AtomicBool::new(false),
    };
    for n in [2, 4] {
        l.ordinateurs.store(n, Ordering::Release);
        for (sombre, theme) in [(false, "clair"), (true, "sombre")] {
            let image = capture::volet(&l, Options { sombre, echelle: 2.0 })?;
            let f = dossier.join(format!("volet-pastilles-{n}-pc-{theme}.png"));
            image.enregistrer(&f)?;
            println!(
                "{n} PC, {theme} : {} x {} -> {}",
                image.largeur,
                image.hauteur,
                f.display()
            );
        }
    }
    // Le Portable ne voit plus ses écrans : le volet, puis l'alerte de « Bureau ».
    l.ordinateurs.store(2, Ordering::Release);
    l.pas_vus.store(true, Ordering::Release);
    for (sombre, theme) in [(false, "clair"), (true, "sombre")] {
        let o = Options { sombre, echelle: 2.0 };
        for (nom, image) in [
            ("pas-vus", capture::volet(&l, o)?),
            ("alerte", capture::volet_alerte(&l, "bureau", o)?),
        ] {
            let f = dossier.join(format!("volet-pastilles-{nom}-{theme}.png"));
            image.enregistrer(&f)?;
            println!(
                "{nom}, {theme} : {} x {} -> {}",
                image.largeur,
                image.hauteur,
                f.display()
            );
        }
    }
    Ok(())
}
