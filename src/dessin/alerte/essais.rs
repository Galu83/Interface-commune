//! Les essais de l'alerte du volet : la confirmation ne rend la clé du choix que sur
//! « confirmer » (la place des boutons et leur délai : essais du cœur, `gestes::alerte`).

use egui::{Event, PointerButton, Pos2, pos2};

use super::*;
use crate::briques::{Case, GesteBrique};
use crate::dessin::volet::{milieu_du_volet, volet};
use crate::surface::Choisi;
use crate::theme::ChoixWindows;
use crate::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur};
use ic_coeur::gestes::alerte::MARGE_SOURIS;

/// Un logiciel inventé : des choix illustrés, « Bureau » à confirmer, les autres sans.
struct Partage {
    identite: Identite,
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
            genre: GenreEtat::Attention,
            titre: "Exemple".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, _: String) {}
}

fn partage() -> Partage {
    Partage {
        identite: Identite {
            nom: "Exemple".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Essai.".into(),
            icone: |t, _| vec![255; (t * t * 4) as usize],
            logo: None,
        },
    }
}

fn confirmation() -> Alerte {
    Alerte {
        titre: "Écran 1 et Écran 2 resteront noirs".into(),
        phrase: "Le Portable ne les voit pas. Vérifie qu'ils sont bien branchés à lui, puis réessaie.".into(),
        confirmer: "Afficher quand même".into(),
        annuler: "Annuler".into(),
    }
}

fn choix(cle: &str, confirmer: Option<Alerte>) -> Brique {
    Brique::ChoixIllustre {
        cle: cle.into(),
        texte: cle.into(),
        sous_ligne: Some("Écran 2 : pas vu par le Portable".into()),
        illustration: vec![Case::default(); 2],
        raccourci: None,
        actif: false,
        etiquette_active: None,
        ton_sous_ligne: Some(Ton::Attention),
        confirmer,
    }
}

fn briques() -> Vec<Brique> {
    let mut b = vec![choix("bureau", Some(confirmation())), choix("salon", None)];
    // Assez de choix pour que la liste soit plus haute que l'alerte.
    b.extend(["atelier", "cuisine", "garage"].map(|c| choix(c, None)));
    b
}

/// Le volet simulé : un contexte, son horloge (0,1 s par image).
struct Volet {
    ctx: egui::Context,
    temps: f64,
    l: Partage,
}

impl Volet {
    fn new() -> Volet {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::polices::polices_ou_vides());
        let mut v = Volet {
            ctx,
            temps: 0.0,
            l: partage(),
        };
        v.image(&briques(), vec![]);
        v
    }

    /// Une image du milieu du volet ; rend le choix, la hauteur dessinée, et si Échap est
    /// encore là pour le volet après le dessin.
    fn image(&mut self, b: &[Brique], events: Vec<Event>) -> (Option<Choisi>, f32, bool) {
        self.temps += 0.1;
        let p = Palette::de(&ChoixWindows::default());
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 600.0))),
            events,
            time: Some(self.temps),
            ..Default::default()
        };
        let mut rendu = (None, 0.0, false);
        let l = &self.l;
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            // L'écart d'egui entre deux éléments, comme dans le volet.
            let haut = ui.cursor().top();
            rendu.0 = milieu_du_volet(ui, &p, l, (b, &[]));
            rendu.1 = ui.cursor().top() - haut;
            rendu.2 = ui.input(|i| i.key_pressed(Key::Escape));
        });
        sortie.textures_delta.clear();
        rendu
    }

    fn clic(&mut self, b: &[Brique], pos: Pos2) -> Option<Choisi> {
        let bouton = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.image(b, vec![Event::PointerMoved(pos)]);
        self.image(b, vec![bouton(true)]);
        self.image(b, vec![bouton(false)]).0
    }

    fn touche(&mut self, b: &[Brique], key: Key) -> (Option<Choisi>, bool) {
        let e = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        let r = self.image(b, vec![e(true)]);
        self.image(b, vec![e(false)]);
        (r.0, r.2)
    }

    /// Laisse passer le délai des boutons.
    fn attendre(&mut self, b: &[Brique]) {
        for _ in 0..6 {
            self.image(b, vec![]);
        }
    }

    /// Une image du volet entier, briques et pied ; rend le choix et le bas de son contenu.
    fn image_du_volet(
        &mut self,
        (b, pied): (&[Brique], &[Brique]),
        events: Vec<Event>,
    ) -> (Option<Choisi>, f32) {
        self.temps += 0.1;
        let p = Palette::de(&ChoixWindows::default());
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320.0, 600.0))),
            events,
            time: Some(self.temps),
            ..Default::default()
        };
        let mut rendu = (None, 0.0);
        let l = &self.l;
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            rendu.0 = volet(ui, &p, l, (b, pied), None);
            rendu.1 = ui.min_rect().bottom();
        });
        sortie.textures_delta.clear();
        rendu
    }

    fn clic_dans_le_volet(&mut self, toutes: (&[Brique], &[Brique]), pos: Pos2) -> Option<Choisi> {
        let bouton = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.image_du_volet(toutes, vec![Event::PointerMoved(pos)]);
        self.image_du_volet(toutes, vec![bouton(true)]);
        self.image_du_volet(toutes, vec![bouton(false)]).0
    }

    fn ouverte(&self) -> Option<String> {
        montree(&self.ctx).map(|m| m.cle)
    }
}

/// Le milieu de « Bureau » (le premier choix, en haut) et de « Salon » (le second).
const BUREAU: Pos2 = pos2(200.0, 26.0);
const SALON: Pos2 = pos2(200.0, 80.0);

/// Un clic sur un choix à confirmer ouvre l'alerte sans rien rendre ; les boutons ne sont pas
/// sous la souris ; le second clic d'un double-clic ne confirme pas ; seul « confirmer » rend
/// la clé, et l'alerte se retire.
#[test]
fn seul_confirmer_rend_la_cle() {
    let b = briques();
    let mut v = Volet::new();
    let (_, h_briques, _) = v.image(&b, vec![]);
    assert_eq!(
        v.clic(&b, BUREAU),
        None,
        "le clic ouvre l'alerte, il ne choisit rien"
    );
    assert_eq!(v.ouverte().as_deref(), Some("bureau"));
    // Le double-clic : le second clic tombe au même endroit, tout de suite.
    assert_eq!(v.clic(&b, BUREAU), None);
    assert_eq!(v.ouverte().as_deref(), Some("bureau"), "toujours là");
    let (_, h_alerte, _) = v.image(&b, vec![]);
    assert!((h_alerte - h_briques).abs() < 0.5, "{h_alerte} != {h_briques}");
    let [confirmer, annuler] = boutons(&v.ctx).expect("les boutons sont dessinés");
    for r in [confirmer, annuler] {
        assert!(
            BUREAU.y < r.top() - MARGE_SOURIS || BUREAU.y > r.bottom() + MARGE_SOURIS,
            "un bouton sous la souris du clic : {r:?}"
        );
    }
    // Annuler est le principal, à droite.
    assert!(annuler.left() > confirmer.right());
    v.attendre(&b);
    assert_eq!(
        v.clic(&b, confirmer.center()),
        Some(Choisi::Rapide("bureau".into()))
    );
    assert_eq!(v.ouverte(), None);
}

/// Annuler, Entrée et Échap valent Annuler : l'alerte se retire, rien n'est rendu, les
/// briques reviennent ; Échap n'arrive pas au volet (il ne se ferme pas).
#[test]
fn annuler_entree_et_echap() {
    let b = briques();
    let mut v = Volet::new();
    v.clic(&b, BUREAU);
    v.attendre(&b);
    let [_, annuler] = boutons(&v.ctx).expect("boutons");
    assert_eq!(v.clic(&b, annuler.center()), None);
    assert_eq!(v.ouverte(), None);
    for touche in [Key::Enter, Key::Escape] {
        v.clic(&b, BUREAU);
        assert_eq!(v.ouverte().as_deref(), Some("bureau"));
        v.attendre(&b);
        let (choisi, echap_pour_le_volet) = v.touche(&b, touche);
        assert_eq!(choisi, None, "{touche:?}");
        assert!(!echap_pour_le_volet, "{touche:?}");
        assert_eq!(v.ouverte(), None, "{touche:?}");
    }
    // Les briques sont revenues : « Salon » se choisit d'un clic, sans alerte.
    assert_eq!(v.clic(&b, SALON), Some(Choisi::Rapide("salon".into())));
    // Sans alerte, Échap reste au volet (qui se ferme).
    assert!(v.touche(&b, Key::Escape).1);
}

/// L'alerte ouverte par le logiciel (sans souris) : confirmée de même. Un choix qui ne demande
/// plus de confirmation retire l'alerte, et les briques reviennent.
#[test]
fn ouverte_par_le_logiciel_puis_choix_change() {
    let b = briques();
    let mut v = Volet::new();
    montrer(&v.ctx, "bureau");
    v.attendre(&b);
    let [confirmer, _] = boutons(&v.ctx).expect("boutons");
    assert_eq!(
        v.clic(&b, confirmer.center()),
        Some(Choisi::Rapide("bureau".into()))
    );
    montrer(&v.ctx, "bureau");
    let sans = vec![choix("bureau", None), choix("salon", None)];
    v.image(&sans, vec![]);
    assert_eq!(v.ouverte(), None);
    assert_eq!(v.clic(&sans, BUREAU), Some(Choisi::Rapide("bureau".into())));
    // Une clé inconnue : rien ne s'ouvre.
    montrer(&v.ctx, "inconnu");
    v.image(&b, vec![]);
    assert_eq!(v.ouverte(), None);
}

/// La confirmation d'un choix se trouve par sa clé ; un choix sans confirmation, ou une autre
/// brique, n'en a pas.
#[test]
fn confirmation_par_la_cle() {
    let mut b = briques();
    b.push(Brique::Action {
        cle: "relire".into(),
        glyphe: 'x',
        texte: "Relire".into(),
    });
    assert_eq!(confirmation_de(&b, "bureau"), Some(&confirmation()));
    assert_eq!(confirmation_de(&b, "salon"), None);
    assert_eq!(confirmation_de(&b, "relire"), None);
    assert_eq!(confirmation_de(&b, "absent"), None);
    // Le geste d'un choix à confirmer reste une action (pour qui dessine les briques seul).
    let _ = GesteBrique::Action("bureau".into());
}

/// Un choix à confirmer dans le **pied** du volet demande la même confirmation qu'au milieu
/// (audit A12-5) : son clic ouvre l'alerte, à la place des briques, sans rien rendre ; seul
/// « confirmer » rend sa clé.
#[test]
fn le_pied_demande_aussi_la_confirmation() {
    let milieu = vec![choix("salon", None), choix("atelier", None)];
    let pied = vec![choix("bureau", Some(confirmation()))];
    let toutes = (milieu.as_slice(), pied.as_slice());
    let mut v = Volet::new();
    let (_, bas) = v.image_du_volet(toutes, vec![]);
    // Le choix du pied est le dernier dessiné : son milieu, à mi-hauteur d'un choix du bas.
    let dans_le_pied = pos2(200.0, bas - BUREAU.y);
    assert_eq!(
        v.clic_dans_le_volet(toutes, dans_le_pied),
        None,
        "le clic dans le pied ouvre l'alerte, il ne choisit rien"
    );
    assert_eq!(v.ouverte().as_deref(), Some("bureau"));
    for _ in 0..6 {
        v.image_du_volet(toutes, vec![]);
    }
    let [confirmer, _] = boutons(&v.ctx).expect("l'alerte est dessinée au milieu");
    assert_eq!(
        v.clic_dans_le_volet(toutes, confirmer.center()),
        Some(Choisi::Rapide("bureau".into()))
    );
    assert_eq!(v.ouverte(), None, "l'alerte se retire");
}

/// Pendant l'alerte, le pied se voit mais ne se clique pas, comme le milieu qu'elle remplace :
/// on répond d'abord à l'alerte.
#[test]
fn le_pied_ne_se_clique_pas_pendant_l_alerte() {
    // Assez de choix au milieu pour que l'alerte y tienne : le pied ne bouge pas.
    let milieu = ["salon", "cuisine", "garage"].map(|c| choix(c, None)).to_vec();
    let pied = vec![choix("atelier", None), choix("bureau", Some(confirmation()))];
    let toutes = (milieu.as_slice(), pied.as_slice());
    let mut v = Volet::new();
    let (_, bas) = v.image_du_volet(toutes, vec![]);
    // Les deux choix du pied, les derniers dessinés : « bureau » en bas, « atelier » au-dessus.
    assert_eq!(v.clic_dans_le_volet(toutes, pos2(200.0, bas - BUREAU.y)), None);
    assert_eq!(v.ouverte().as_deref(), Some("bureau"));
    for _ in 0..6 {
        v.image_du_volet(toutes, vec![]);
    }
    let (_, bas_alerte) = v.image_du_volet(toutes, vec![]);
    assert!((bas_alerte - bas).abs() < 0.5, "{bas_alerte} != {bas}");
    assert_eq!(
        v.clic_dans_le_volet(toutes, pos2(200.0, bas - SALON.y)),
        None,
        "un choix du pied ne se clique pas pendant l'alerte"
    );
    assert_eq!(v.ouverte().as_deref(), Some("bureau"), "l'alerte reste");
}
