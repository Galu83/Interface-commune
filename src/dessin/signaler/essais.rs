//! Les essais du dessin de « Signaler un problème », sans fenêtre : ce qu'on y écrit, ce qu'il
//! rend d'un Ctrl+C, et la place de chaque chose. Les événements inventés servent aussi aux essais
//! de la fenêtre entière (`crate::bords::fenetres::signaler`).

use egui::{Key, Modifiers, Pos2, RawInput, Vec2};

use super::*;
use crate::textes::{ANGLAIS, FRANCAIS};
use ic_coeur::gestes::signaler::Avis;
use ic_coeur::gestes::signaler::{TAILLE, TAILLE_MIN};

// ---------------------------------------------------------------------------------------
// Les événements inventés

pub(crate) const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};

/// Une touche enfoncée, puis relâchée : une image chacune.
pub(crate) fn touche(key: Key, modifiers: Modifiers) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    })
}

/// La souris vient là, appuie, relâche : une image chacune.
pub(crate) fn clic(pos: Pos2) -> [Event; 3] {
    let bouton = |pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    };
    [Event::PointerMoved(pos), bouton(true), bouton(false)]
}

/// Un contexte egui sans fenêtre, au style de la bibliothèque, en clair ; et sa palette.
pub(crate) fn contexte() -> (egui::Context, Palette) {
    let ctx = egui::Context::default();
    crate::dessin::essais::poser_les_polices(&ctx);
    let p = Palette::de(&ic_coeur::theme::impose(Default::default(), Some(false)));
    crate::dessin::apparence::appliquer(&ctx, &p);
    (ctx, p)
}

/// L'entrée de l'image de ce rang, dans une fenêtre de cette taille ; l'heure inventée avance d'un
/// dixième de seconde par image.
pub(crate) fn entree(taille: Vec2, image: u32, events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, taille)),
        events,
        time: Some(f64::from(image) * 0.1),
        ..Default::default()
    }
}

pub(crate) fn copies_d_egui(commandes: &[OutputCommand]) -> usize {
    commandes
        .iter()
        .filter(|c| matches!(c, OutputCommand::CopyText(_)))
        .count()
}

/// Où cliquer pour mettre le clavier dans le champ.
pub(crate) fn dans_le_champ(e: &EtatSignaler) -> Pos2 {
    e.champ_dessine.left_top() + vec2(40.0, 18.0)
}

// ---------------------------------------------------------------------------------------
// Le banc

/// Les deux écrans, dessinés sans fenêtre.
struct Banc {
    ctx: egui::Context,
    palette: Palette,
    textes: Textes,
    etat: EtatSignaler,
    taille: Vec2,
    images: u32,
    /// Ce que l'utilisateur a demandé.
    gestes: Vec<GesteSignaler>,
}

impl Banc {
    fn new(textes: &Textes, taille: Vec2) -> Banc {
        let (ctx, palette) = contexte();
        let mut banc = Banc {
            ctx,
            palette,
            textes: textes.clone(),
            etat: EtatSignaler::default(),
            taille,
            images: 0,
            gestes: Vec::new(),
        };
        banc.images(4);
        banc
    }

    /// À la taille d'ouverture, sur le second écran.
    fn au_rapport(rapport: &str) -> Banc {
        let mut b = Banc::new(&FRANCAIS, Vec2::from(TAILLE));
        b.etat.rapport_pret(rapport);
        b.images(2);
        b
    }

    /// Une image avec ces événements ; rend ce qu'egui allait demander à Windows.
    fn image(&mut self, events: Vec<Event>) -> Vec<OutputCommand> {
        self.images += 1;
        let Banc {
            ctx,
            palette,
            textes,
            etat,
            gestes,
            ..
        } = self;
        let mut sortie = ctx.run_ui(entree(self.taille, self.images, events), |ui| {
            gestes.extend(dessiner(ui, palette, textes, etat));
        });
        sortie.textures_delta.clear();
        sortie.platform_output.commands
    }

    fn images(&mut self, combien: u32) {
        for _ in 0..combien {
            self.image(vec![]);
        }
    }

    /// Le clavier dans le champ, tout le texte choisi.
    fn tout_choisir(&mut self) {
        let evenements = clic(dans_le_champ(&self.etat)).into_iter();
        for e in evenements.chain(touche(Key::A, CTRL)) {
            self.image(vec![e]);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Écrire et copier

#[test]
fn quatre_mille_caracteres_au_plus() {
    let mut b = Banc::new(&FRANCAIS, Vec2::from(TAILLE));
    b.image(vec![Event::Paste("é".repeat(DESCRIPTION_MAX + 500))]);
    b.image(vec![Event::Text("encore".into())]);
    assert_eq!(b.etat.description.chars().count(), DESCRIPTION_MAX);
    // Le rapport, lui, n'a pas de limite.
    let mut b = Banc::au_rapport("Un rapport");
    b.tout_choisir();
    b.image(vec![Event::Paste("é".repeat(DESCRIPTION_MAX + 500))]);
    assert!(b.etat.rapport.chars().count() > DESCRIPTION_MAX);
}

/// Pendant que le logiciel prépare le rapport, la description ne change plus.
#[test]
fn rien_ne_s_ecrit_pendant_la_preparation() {
    let mut b = Banc::new(&FRANCAIS, Vec2::from(TAILLE));
    b.image(vec![Event::Text("avant".into())]);
    assert!(
        b.etat
            .suivi
            .commencer(ic_coeur::gestes::signaler::Attente::Preparation)
    );
    b.images(2);
    b.image(vec![Event::Text("pendant".into())]);
    assert_eq!(b.etat.description, "avant");
}

/// Ctrl+C et Ctrl+X sont rendus au logiciel, jamais à egui ; Ctrl+X retire le morceau.
#[test]
fn une_copie_au_clavier_est_rendue() {
    let mut b = Banc::au_rapport("un morceau");
    b.tout_choisir();
    assert_eq!(copies_d_egui(&b.image(vec![Event::Copy])), 0);
    assert_eq!(b.gestes, [GesteSignaler::Copier("un morceau".into())]);
    assert_eq!(copies_d_egui(&b.image(vec![Event::Cut])), 0);
    assert_eq!(b.gestes.len(), 2);
    assert_eq!(b.etat.rapport, "");
    // Rien de choisi : rien à copier.
    assert_eq!(copies_d_egui(&b.image(vec![Event::Copy])), 0);
    assert_eq!(b.gestes.len(), 2);
}

/// Ce qui était déjà demandé à egui avant elle (une autre fenêtre dessinée dans la même image) n'est
/// pas touché.
#[test]
fn les_autres_demandes_d_egui_restent() {
    let mut b = Banc::au_rapport("Un rapport");
    b.tout_choisir();
    let copie = RawInput {
        events: vec![Event::Copy],
        ..Default::default()
    };
    let mut sortie = b.ctx.run_ui(copie, |ui| {
        ui.ctx().copy_text("une autre fenêtre".into());
        dessiner(ui, &b.palette, &FRANCAIS, &mut b.etat);
    });
    sortie.textures_delta.clear();
    let gardees: Vec<_> = sortie.platform_output.commands.iter().collect();
    assert!(
        gardees
            .iter()
            .any(|c| matches!(c, OutputCommand::CopyText(t) if t == "une autre fenêtre")),
        "{gardees:?}"
    );
    assert!(
        !gardees
            .iter()
            .any(|c| matches!(c, OutputCommand::CopyText(t) if t == "Un rapport")),
        "{gardees:?}"
    );
}

// ---------------------------------------------------------------------------------------
// La place de chaque chose

/// À la taille d'ouverture, à la plus petite, et dans la fenêtre d'un texte agrandi une fois et
/// demie ou deux fois : aucun bouton ne dépasse ni n'en couvre un autre, le champ garde sa place,
/// et tout s'atteint (en défilant dans les plus petites).
#[test]
fn rien_n_est_coupe_quand_le_texte_est_agrandi() {
    let taille = Vec2::from(TAILLE);
    for textes in [&FRANCAIS, &ANGLAIS] {
        for (taille, defile) in [
            (taille, false),
            (Vec2::from(TAILLE_MIN), false),
            (taille / 1.5, true),
            (taille / 2.0, true),
        ] {
            let mut b = Banc::new(textes, taille);
            verifier_la_place(&mut b, defile);
            b.etat
                .preparation_ratee("Une raison inventée, un peu longue, qui passe à la ligne.");
            b.images(4);
            verifier_la_place(&mut b, defile);
            b.etat.rapport_pret("Un rapport");
            b.images(2);
            b.etat.suivi.avis = Some(Avis::EnregistrementRefuse);
            b.images(3);
            assert_eq!(b.etat.ecran(), Ecran::Rapport);
            verifier_la_place(&mut b, defile);
        }
    }
}

fn verifier_la_place(b: &mut Banc, defile: bool) {
    let fenetre = Rect::from_min_size(Pos2::ZERO, b.taille);
    if defile {
        // Tout en bas de la page, la souris dans la marge (le champ défile pour lui seul).
        b.image(vec![Event::PointerMoved(egui::pos2(4.0, 4.0))]);
        for _ in 0..20 {
            b.image(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -200.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::default(),
            }]);
        }
    }
    let etat = &b.etat;
    let quoi = format!("{:?}, {:?}", b.taille, etat.ecran());
    assert!(etat.champ_dessine.height() >= 90.0, "{quoi}");
    assert!(
        etat.champ_dessine.left() >= 0.0 && etat.champ_dessine.right() <= fenetre.right(),
        "{quoi}"
    );
    for (rang, (bouton, place)) in etat.boutons_dessines.iter().enumerate() {
        assert!(fenetre.contains_rect(*place), "{quoi} : {bouton:?} {place:?}");
        assert!(!place.intersects(etat.champ_dessine), "{quoi} : {bouton:?}");
        for (autre, a) in &etat.boutons_dessines[rang + 1..] {
            assert!(!place.intersects(*a), "{quoi} : {bouton:?} et {autre:?}");
        }
    }
    if defile {
        b.image(vec![Event::PointerGone]);
    }
}

/// Les boutons sont à droite, dans l'ordre de Tab, et ne bougent plus d'une image à l'autre.
#[test]
fn les_boutons_sont_a_droite_et_ne_bougent_pas() {
    let mut b = Banc::au_rapport("Un rapport");
    b.images(2);
    let avant = b.etat.boutons_dessines.clone();
    let droite = avant.last().expect("boutons").1.right();
    assert!((droite - (TAILLE[0] - 24.0)).abs() < 1.5, "{droite}");
    assert!(avant.windows(2).all(|d| d[0].1.right() < d[1].1.left()));
    b.images(3);
    assert_eq!(avant, b.etat.boutons_dessines);
    // Un avis vient, puis s'en va : ils restent sous la souris.
    for avis in [Some(Avis::Copie), Some(Avis::EnregistrementRefuse), None] {
        b.etat.suivi.avis = avis;
        b.images(3);
        assert_eq!(avant, b.etat.boutons_dessines);
    }
}
