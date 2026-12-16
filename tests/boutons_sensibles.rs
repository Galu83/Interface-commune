//! Les boutons sensibles (C-145, `docs/SECURITE.md`) : un clic demandé par un autre programme, par
//! le pont des lecteurs d'écran (AccessKit), ne fait rien sur un bouton sensible et marche sur un
//! bouton ordinaire ; la souris et le clavier marchent sur les deux.
//!
//! Sans fenêtre : l'arbre des contrôles est celui qu'egui donnerait à un lecteur d'écran, et la
//! demande est l'événement qu'eframe lui passerait. Chaque bouton est trouvé dans cet arbre par son
//! nom, comme le ferait un autre programme.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "dans un essai, un échec doit arrêter l'essai"
)]

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

use egui::accesskit::{Action, ActionData, ActionRequest, Node, NodeId, Role, TreeId};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Ui, ViewportId, ViewportInfo};
use interface_commune::alerte::Alerte;
use interface_commune::briques::{self, Brique, Case, GesteBrique, PlusAppareil};
use interface_commune::dessin::{self, Genre};
use interface_commune::parametres::{Contexte, Parametres};
use interface_commune::surface::{self, Choisi};
use interface_commune::theme::Surface;
use interface_commune::toutes_faites::{BoutonSimple, Champ, EtatSimple, Simple, dessiner_simple};
use interface_commune::{
    Communs, Etat, EtatMiseAJour, GenreEtat, Identite, Logiciel, Page, Palette, Reglages, Valeur, apparence,
    cles, polices, sonde, textes,
};

/// Ce que dessine une fenêtre imitée.
type Dessin<'a> = Box<dyn FnMut(&mut Ui, &Palette) + 'a>;

#[path = "boutons_sensibles/delai.rs"]
mod delai;

/// Une fenêtre imitée : le contexte d'egui, ce qu'elle dessine, et l'arbre de ses contrôles à la
/// dernière image.
struct Fenetre<'a> {
    ctx: egui::Context,
    palette: Palette,
    dessin: Dessin<'a>,
    noeuds: Vec<(NodeId, Node)>,
    focus: Option<NodeId>,
    temps: f64,
    /// La fenêtre d'egui où passent les images.
    laquelle: ViewportId,
}

impl<'a> Fenetre<'a> {
    fn new(dessin: impl FnMut(&mut Ui, &Palette) + 'a) -> Fenetre<'a> {
        let ctx = egui::Context::default();
        ctx.set_fonts(polices::polices_ou_vides());
        let a = apparence::Apparence::de(Default::default(), Some(false));
        a.appliquer(&ctx);
        ctx.enable_accesskit();
        let mut f = Fenetre {
            ctx,
            palette: a.palette.clone(),
            dessin: Box::new(dessin),
            noeuds: Vec::new(),
            focus: None,
            temps: 0.0,
            laquelle: ViewportId::ROOT,
        };
        f.calme();
        f
    }

    /// Une image avec ces événements, 0,1 s après la précédente.
    fn image(&mut self, events: Vec<Event>) {
        self.temps += 0.1;
        let entree = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(920.0, 1600.0))),
            time: Some(self.temps),
            events,
            viewport_id: self.laquelle,
            viewports: [ViewportId::ROOT, autre_fenetre()]
                .map(|v| (v, ViewportInfo::default()))
                .into_iter()
                .collect(),
            ..Default::default()
        };
        let (p, dessin) = (&self.palette, &mut self.dessin);
        let mut sortie = self.ctx.run_ui(entree, |ui| dessin(ui, p));
        sortie.textures_delta.clear();
        let arbre = sortie.platform_output.accesskit_update.expect("un arbre");
        self.noeuds = arbre.nodes;
        self.focus = Some(arbre.focus);
    }

    /// Dix images sans rien faire : la mise en page se fixe, les boutons d'une alerte se réveillent.
    fn calme(&mut self) {
        (0..10).for_each(|_| self.image(Vec::new()));
    }

    /// Le contrôle de ce nom, s'il est à l'écran : son numéro et son milieu.
    fn cherche(&self, nom: &str) -> Option<(NodeId, Pos2)> {
        let (id, noeud) = self.noeuds.iter().find(|(_, n)| n.label() == Some(nom))?;
        let b = noeud.bounds().expect("une place");
        Some((
            *id,
            egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32),
        ))
    }

    fn trouve(&self, nom: &str) -> (NodeId, Pos2) {
        self.cherche(nom)
            .unwrap_or_else(|| panic!("« {nom} » n'est pas à l'écran"))
    }

    /// Un autre programme demande « clique » sur le contrôle de ce nom.
    fn clic_d_un_programme(&mut self, nom: &str) {
        let demande = demande(self.trouve(nom).0, Action::Click, None);
        self.image(vec![demande]);
        self.calme();
    }

    /// L'utilisateur clique à la souris.
    fn souris(&mut self, nom: &str) {
        let pos = self.trouve(nom).1;
        let bouton = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.image(vec![Event::PointerMoved(pos)]);
        self.image(vec![bouton(true)]);
        self.image(vec![bouton(false)]);
        self.image(vec![Event::PointerGone]);
        self.calme();
    }

    /// L'utilisateur va au contrôle par Tab, puis appuie sur cette touche.
    fn clavier(&mut self, nom: &str, touche: Key) {
        let but = self.trouve(nom).0;
        for _ in 0..60 {
            if self.focus == Some(but) {
                self.image(appui(touche));
                self.calme();
                return;
            }
            self.image(appui(Key::Tab));
            self.image(Vec::new());
        }
        panic!("Tab n'atteint pas « {nom} »");
    }
}

fn appui(key: Key) -> Vec<Event> {
    appui_avec(key, Modifiers::NONE)
}

fn appui_avec(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}

fn demande(target_node: NodeId, action: Action, data: Option<ActionData>) -> Event {
    Event::AccessKitActionRequest(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node,
        data,
    })
}

/// Trois boutons, « Avant » et « Après » ordinaires, « Sensible » entre eux ; `clics` les compte.
fn trois_boutons<'a>(clics: &'a [Cell<u32>; 3], sensible_montre: &'a Cell<bool>) -> Fenetre<'a> {
    Fenetre::new(move |ui, p| {
        let [avant, sensible, apres] = clics;
        let bouton = |ui: &mut Ui, nom| dessin::bouton(ui, p, None, nom, Genre::Normal);
        avant.set(avant.get() + u32::from(bouton(ui, "Avant").clicked()));
        if sensible_montre.get() {
            let r = dessin::sensible(ui, |ui| bouton(ui, "Sensible"));
            // Relu après coup, hors de la garde : la demande refusée n'est pas revenue.
            let relu = ui.ctx().read_response(r.id).is_some_and(|r| r.clicked());
            sensible.set(sensible.get() + u32::from(r.clicked() || relu));
        }
        apres.set(apres.get() + u32::from(bouton(ui, "Après").clicked()));
    })
}

#[test]
fn un_programme_ne_clique_que_les_boutons_ordinaires() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    f.clic_d_un_programme("Sensible");
    assert_eq!(clics.each_ref().map(Cell::get), [0, 0, 0]);
    f.clic_d_un_programme("Avant");
    f.clic_d_un_programme("Après");
    assert_eq!(clics.each_ref().map(Cell::get), [1, 0, 1]);
    // Les trois à la même image : la garde rend aux autres ce qu'elle a retenu.
    let tous = ["Sensible", "Après", "Avant"].map(|n| demande(f.trouve(n).0, Action::Click, None));
    f.image(tous.to_vec());
    assert_eq!(clics.each_ref().map(Cell::get), [2, 0, 2]);
}

#[test]
fn l_utilisateur_clique_les_deux() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    for nom in ["Avant", "Sensible"] {
        f.souris(nom);
        f.clavier(nom, Key::Enter);
        f.clavier(nom, Key::Space);
    }
    assert_eq!(clics.each_ref().map(Cell::get), [3, 3, 0]);
}

/// La demande arrive à l'image même où le bouton revient à l'écran : déjà refusée.
#[test]
fn la_garde_tient_des_la_premiere_image() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    let (sensible, _) = f.trouve("Sensible");
    montre.set(false);
    f.calme();
    assert!(f.cherche("Sensible").is_none());
    montre.set(true);
    f.image(vec![demande(sensible, Action::Click, None)]);
    assert!(f.cherche("Sensible").is_some());
    assert_eq!(clics.each_ref().map(Cell::get), [0, 0, 0]);
}

/// Un lecteur d'écran atteint quand même le bouton : le focus passe, et Entrée est à l'utilisateur.
#[test]
fn le_focus_passe() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    let (sensible, _) = f.trouve("Sensible");
    f.image(vec![demande(sensible, Action::Focus, None)]);
    f.calme();
    assert_eq!(f.focus, Some(sensible));
    assert_eq!(clics[1].get(), 0);
    f.image(appui(Key::Enter));
    assert_eq!(clics[1].get(), 1);
}

/// Une seconde fenêtre du même contexte.
fn autre_fenetre() -> ViewportId {
    ViewportId::from_hash_of("une autre")
}

/// Chaque fenêtre a son focus : celui qu'un programme pose dans l'une ne retient rien dans l'autre,
/// et n'y est pas oublié.
#[test]
fn le_delai_ne_vaut_que_dans_sa_fenetre() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    f.laquelle = autre_fenetre();
    f.calme();
    // Par Tab, l'utilisateur est sur « Sensible » dans l'autre fenêtre.
    f.image(appui(Key::Tab));
    f.image(appui(Key::Tab));
    assert_eq!(f.focus, Some(f.trouve("Sensible").0));
    // Chaque fenêtre a ses numéros : une image dans la première, pour y viser son bouton.
    f.laquelle = ViewportId::ROOT;
    f.image(Vec::new());
    focus_d_un_programme(&mut f, Vec::new());
    let sensible = f.trouve("Sensible").0;
    assert_eq!(f.focus, Some(sensible), "le focus est posé dans la première");
    f.laquelle = autre_fenetre();
    f.image(appui(Key::Enter));
    assert_eq!(clics[1].get(), 1, "rien à attendre dans l'autre fenêtre");
    f.laquelle = ViewportId::ROOT;
    f.image(appui(Key::Enter));
    assert_eq!(f.focus, Some(sensible));
    assert_eq!(clics[1].get(), 1, "toujours retenu dans la première");
}

/// Une touche tenue : Windows répète l'appui.
fn enfoncee(key: Key) -> Vec<Event> {
    appui(key).into_iter().take(1).collect()
}

/// Un autre programme pose le focus sur « Sensible », cette fenêtre déjà ouverte.
fn focus_d_un_programme(f: &mut Fenetre, avec: Vec<Event>) {
    let mut events = vec![demande(f.trouve("Sensible").0, Action::Focus, None)];
    events.extend(avec);
    f.image(events);
}

/// Le focus et la touche dans la même image, puis pendant tout le délai : rien ne part. Un nouvel
/// appui après le délai marche, et le bouton ordinaire n'attend jamais.
#[test]
fn le_focus_d_un_programme_fait_attendre_entree_et_espace() {
    for touche in [Key::Enter, Key::Space] {
        let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
        let mut f = trois_boutons(&clics, &montre);
        focus_d_un_programme(&mut f, appui(touche));
        // 0,1 s par image : 0,1 à 0,4 s après la demande.
        (0..4).for_each(|_| f.image(appui(touche)));
        assert_eq!(clics[1].get(), 0, "{touche:?} avant le délai");
        f.image(Vec::new());
        f.image(appui(touche));
        assert_eq!(clics[1].get(), 1, "{touche:?} après le délai");
        // Dessinés avant et après le bouton sensible : la garde leur rend leurs touches.
        for ordinaire in ["Avant", "Après"] {
            let but = f.trouve(ordinaire).0;
            f.image([vec![demande(but, Action::Focus, None)], appui(touche)].concat());
        }
        assert_eq!(clics.each_ref().map(Cell::get), [1, 1, 1], "{touche:?}");
    }
}

/// Une touche déjà enfoncée quand le focus arrive ne compte jamais, même répétée longtemps après
/// le délai ; relâchée puis pressée de nouveau, elle compte.
#[test]
fn une_touche_tenue_ne_clique_pas_apres_le_delai() {
    for touche in [Key::Enter, Key::Space] {
        for avant_le_focus in [true, false] {
            let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
            let mut f = trois_boutons(&clics, &montre);
            if avant_le_focus {
                f.image(enfoncee(touche));
            }
            focus_d_un_programme(&mut f, enfoncee(touche));
            (0..20).for_each(|_| f.image(enfoncee(touche)));
            assert_eq!(clics[1].get(), 0, "{touche:?} tenue");
            f.image(appui(touche).into_iter().skip(1).collect());
            f.image(appui(touche));
            assert_eq!(clics[1].get(), 1, "{touche:?} pressée de nouveau");
        }
    }
}

/// Un programme qui redemande le focus en boucle fait repartir le délai : rien ne part tant qu'il
/// insiste.
#[test]
fn le_focus_redemande_en_boucle_fait_repartir_le_delai() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    (0..10).for_each(|_| {
        focus_d_un_programme(&mut f, Vec::new());
        (0..3).for_each(|_| f.image(appui(Key::Enter)));
    });
    assert_eq!(clics[1].get(), 0);
    f.calme();
    f.image(appui(Key::Enter));
    assert_eq!(clics[1].get(), 1);
}

/// La demande arrive à une image où le bouton n'est pas dessiné : le délai compte quand même.
#[test]
fn le_focus_demande_pendant_que_le_bouton_est_cache() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    let (sensible, _) = f.trouve("Sensible");
    montre.set(false);
    f.image(vec![demande(sensible, Action::Focus, None)]);
    montre.set(true);
    f.image(appui(Key::Enter));
    assert_eq!(f.focus, Some(sensible), "le bouton revient avec le focus");
    assert_eq!(clics[1].get(), 0);
}

/// Le focus de l'utilisateur n'attend pas : par Tab, dès l'image d'après ; à la souris, pas de
/// délai non plus. Et celui qu'il reprend par Tab efface celui du programme.
#[test]
fn le_focus_de_l_utilisateur_n_attend_pas() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    f.clavier("Sensible", Key::Enter);
    assert_eq!(clics[1].get(), 1, "par Tab");
    let pos = f.trouve("Sensible").1;
    focus_d_un_programme(&mut f, Vec::new());
    let bouton = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    f.image(vec![Event::PointerMoved(pos), bouton(true)]);
    f.image(vec![bouton(false)]);
    assert_eq!(clics[1].get(), 2, "un clic de souris passe pendant le délai");
    // Le programme pose le focus, l'utilisateur en part par Tab et y revient aussitôt.
    let (sensible, _) = f.trouve("Sensible");
    focus_d_un_programme(&mut f, Vec::new());
    f.image(appui(Key::Tab));
    assert_ne!(f.focus, Some(sensible));
    f.image(appui_avec(Key::Tab, Modifiers::SHIFT));
    f.image(appui(Key::Enter));
    assert_eq!(f.focus, Some(sensible));
    assert_eq!(clics[1].get(), 3, "revenu par Tab, 0,3 s après la demande");
}

/// L'arbre donné aux lecteurs d'écran n'annonce pas ce qui est refusé, et garde le focus.
#[test]
fn un_bouton_sensible_n_annonce_plus_cliquer() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let f = trois_boutons(&clics, &montre);
    for (nom, clic) in [("Avant", true), ("Sensible", false), ("Après", true)] {
        let but = f.trouve(nom).0;
        let (_, n) = f.noeuds.iter().find(|(id, _)| *id == but).expect("un nœud");
        assert_eq!(n.supports_action(Action::Click), clic, "« {nom} »");
        assert!(n.supports_action(Action::Focus), "« {nom} »");
    }
}

/// Un champ de mot de passe n'annonce que des points, partout dans l'arbre ; un champ ordinaire
/// annonce son texte. Les deux textes sont inventés.
#[test]
fn un_mot_de_passe_ne_se_lit_pas_dans_l_arbre() {
    let textes = RefCell::new(["mimosa".to_string(), "tulipe".to_string()]);
    let mut f = Fenetre::new(|ui, _| {
        let [clair, secret] = &mut *textes.borrow_mut();
        ui.add(egui::TextEdit::singleline(clair));
        ui.add(egui::TextEdit::singleline(secret).password(true));
    });
    let arbre = format!("{:?}", f.noeuds);
    assert!(arbre.contains("mimosa"), "le champ ordinaire se lit");
    assert!(!arbre.contains("tulipe"), "{arbre}");
    // Pendant et après la frappe non plus.
    for _ in 0..2 {
        f.image(appui(Key::Tab));
        f.image(Vec::new());
    }
    f.image(vec![Event::Text("rouge".into())]);
    assert!(textes.borrow()[1].contains("rouge"), "on écrit dans le secret");
    let arbre = format!("{:?}", f.noeuds);
    assert!(!arbre.contains("tulipe") && !arbre.contains("rouge"), "{arbre}");
}

/// Ce qui change une valeur sans la souris vaut un clic.
#[test]
fn les_autres_actions_qui_agissent_sont_refusees() {
    let valeurs = [Cell::new(5.0), Cell::new(5.0)];
    let mut f = Fenetre::new(|ui, _| {
        let reglette = |ui: &mut Ui, valeur: &Cell<f64>, nom: &str| {
            let mut v = valeur.get();
            ui.add(egui::Slider::new(&mut v, 0.0..=10.0).step_by(1.0))
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, nom));
            valeur.set(v);
        };
        reglette(ui, &valeurs[0], "Ordinaire");
        dessin::sensible(ui, |ui| reglette(ui, &valeurs[1], "Sensible"));
    });
    for nom in ["Ordinaire", "Sensible"] {
        let (but, _) = f.trouve(nom);
        f.image(vec![demande(but, Action::Increment, None)]);
        f.image(vec![demande(but, Action::Increment, None)]);
        f.image(vec![demande(but, Action::Decrement, None)]);
    }
    assert_eq!(valeurs.each_ref().map(Cell::get), [6.0, 5.0]);
    for nom in ["Ordinaire", "Sensible"] {
        let valeur = Some(ActionData::NumericValue(9.0));
        f.image(vec![demande(f.trouve(nom).0, Action::SetValue, valeur)]);
    }
    assert_eq!(valeurs.each_ref().map(Cell::get), [9.0, 5.0]);
}

/// Un champ de texte placé dans `sensible` : un autre programme n'y écrit rien, l'utilisateur si.
#[test]
fn un_champ_sensible_ne_s_ecrit_que_par_l_utilisateur() {
    let textes = RefCell::new(["mimosa".to_string(), "mimosa".to_string()]);
    let mut f = Fenetre::new(|ui, _| {
        let [ordinaire, protege] = &mut *textes.borrow_mut();
        ui.add(egui::TextEdit::singleline(ordinaire));
        dessin::sensible(ui, |ui| ui.add(egui::TextEdit::singleline(protege)));
    });
    let mut champs: Vec<_> = f
        .noeuds
        .iter()
        .filter(|(_, n)| n.role() == Role::TextInput)
        .collect();
    // L'arbre n'a pas d'ordre : de haut en bas.
    champs.sort_by(|(_, a), (_, b)| {
        let haut = |n: &Node| n.bounds().expect("une place").y0;
        haut(a).total_cmp(&haut(b))
    });
    let annonce = |a| {
        champs
            .iter()
            .map(|(_, n)| n.supports_action(a))
            .collect::<Vec<_>>()
    };
    assert_eq!(annonce(Action::SetValue), [true, false], "l'écriture annoncée");
    let buts: Vec<NodeId> = champs.iter().map(|(id, _)| *id).collect();
    for (action, ecrit) in [
        (Action::SetValue, "tulipe"),
        (Action::ReplaceSelectedText, "lilas"),
    ] {
        for but in &buts {
            let texte = Some(ActionData::Value(ecrit.into()));
            f.image(vec![demande(*but, Action::Focus, None)]);
            f.image(vec![demande(*but, action, texte)]);
            f.calme();
        }
        let [ordinaire, protege] = &*textes.borrow();
        assert!(ordinaire.contains(ecrit), "{action:?} : {ordinaire}");
        assert_eq!(protege, "mimosa", "{action:?}");
    }
    f.image(vec![demande(buts[1], Action::Focus, None)]);
    f.image(vec![Event::Text("rose".into())]);
    assert!(textes.borrow()[1].contains("rose"), "l'utilisateur écrit");
}

/// Un refus s'écrit au journal branché, sans le texte du bouton ; un clic ordinaire ou le
/// focus n'écrivent rien.
#[test]
fn un_refus_va_au_journal_sans_le_texte_du_bouton() {
    let lignes: Arc<Mutex<Vec<(ThreadId, String)>>> = Arc::default();
    let journal = lignes.clone();
    // Le journal est à tout le programme : chaque essai retrouve ses lignes par son fil.
    sonde::brancher_le_journal(move |l| {
        journal.lock().expect("verrou").push((thread::current().id(), l));
    });
    let de_ce_fil = || -> Vec<String> {
        let toutes = lignes.lock().expect("verrou");
        let moi = thread::current().id();
        toutes
            .iter()
            .filter(|(f, _)| *f == moi)
            .map(|(_, l)| l.clone())
            .collect()
    };
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    f.clic_d_un_programme("Avant");
    f.clic_d_un_programme("Après");
    // Aller au bouton n'est pas le cliquer.
    let (sensible, _) = f.trouve("Sensible");
    f.image(vec![demande(sensible, Action::Focus, None)]);
    // Une touche de l'utilisateur, arrivée trop tôt, n'est pas la demande d'un programme.
    f.image(appui(Key::Enter));
    assert!(de_ce_fil().is_empty(), "{:?}", de_ce_fil());
    (0..5).for_each(|_| f.clic_d_un_programme("Sensible"));
    let notees = de_ce_fil();
    let totaux = ["1 en tout", "2 en tout", "4 en tout"];
    assert_eq!(notees.len(), totaux.len(), "{notees:?}");
    for (ligne, total) in notees.iter().zip(totaux) {
        assert!(ligne.ends_with(total) && !ligne.contains("Sensible"), "{ligne}");
    }
}

/// Un logiciel inventé : il note ses actions, et ce qu'il change.
struct Essai {
    identite: Identite,
    actions: Mutex<Vec<String>>,
    mise_a_jour: EtatMiseAJour,
    /// Y a-t-il un journal à effacer ?
    journal_effacable: AtomicBool,
}

impl Essai {
    fn new(mise_a_jour: EtatMiseAJour) -> Essai {
        Essai {
            identite: Identite {
                nom: "Exemple".into(),
                version: "1.2.3".into(),
                licence: "MIT".into(),
                description: "Un logiciel inventé.".into(),
                icone: |t, _| vec![255; (t * t * 4) as usize],
                logo: None,
            },
            actions: Mutex::default(),
            mise_a_jour,
            journal_effacable: AtomicBool::new(true),
        }
    }

    fn noter_l_action(&self, cle: &str) {
        self.actions.lock().expect("verrou").push(cle.into());
    }

    /// Les actions reçues depuis le dernier appel.
    fn recues(&self) -> Vec<String> {
        std::mem::take(&mut *self.actions.lock().expect("verrou"))
    }
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, cle: &str) {
        self.noter_l_action(cle);
    }
    fn rechercher_mise_a_jour(&self) {
        self.noter_l_action("rechercher");
    }
    fn pages(&self) -> Vec<Page> {
        vec![
            Page::new("ecran", "Écran", '\u{E7F4}'),
            Page::new("autre", "Autre", '\u{E7F4}'),
        ]
    }
    fn dessiner_page(&self, _: &str, ui: &mut Ui, page: &mut Contexte) {
        if dessin::bouton(ui, page.palette, None, "Cloner", Genre::Normal).clicked() {
            let valeur = |v: &str| Valeur::Texte(v.into());
            page.changer_a_confirmer("mode", "Mode", valeur("étendu"), valeur("cloné"));
        }
        if dessin::bouton(ui, page.palette, None, "Plus tard", Genre::Normal).clicked() {
            page.redemarrage_necessaire("Un redémarrage est nécessaire.");
        }
    }
    fn communs(&self) -> Communs {
        Communs {
            mise_a_jour: self.mise_a_jour.clone(),
            journal_effacable: self.journal_effacable.load(Ordering::Relaxed),
            recherches: Some(true),
            ..Default::default()
        }
    }
    fn changer(&self, cle: &str, valeur: Valeur) {
        self.noter_l_action(&format!("{cle} = {valeur:?}"));
    }
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Exemple".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn briques(&self) -> Vec<Brique> {
        vec![Brique::ChoixIllustre {
            cle: "bureau".into(),
            texte: "Bureau".into(),
            sous_ligne: None,
            illustration: vec![Case::default(); 2],
            raccourci: None,
            actif: false,
            etiquette_active: None,
            ton_sous_ligne: None,
            confirmer: Some(Alerte {
                titre: "Un écran restera noir".into(),
                phrase: "Vérifie qu'il est bien branché.".into(),
                confirmer: "Afficher quand même".into(),
                annuler: "Annuler".into(),
            }),
        }]
    }
    fn quitter(&self) {}
    fn noter(&self, _: String) {}
}

/// Ces Paramètres, à cette page.
fn parametres<'a>(l: &'a Essai, s: &'a RefCell<Parametres>) -> Fenetre<'a> {
    Fenetre::new(move |ui, p| s.borrow_mut().dessiner(ui, p, l))
}

/// Dans cette fenêtre, un programme n'obtient rien de ce bouton ; la souris en obtient `attendue`.
fn sensible(f: &mut Fenetre, l: &Essai, nom: &str, attendue: &str) {
    l.recues();
    f.clic_d_un_programme(nom);
    assert!(l.recues().is_empty(), "« {nom} » cliqué par un autre programme");
    f.souris(nom);
    assert_eq!(l.recues(), [attendue], "« {nom} » à la souris");
}

#[test]
fn parametres_effacer_et_retablir_sont_sensibles() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("general")));
    let mut f = parametres(&l, &s);
    // Le premier bouton ne fait que poser la question : ordinaire.
    for (question, oui, cle) in [
        (t.effacer_le_journal, t.oui_effacer, cles::JOURNAL_EFFACER),
        (t.retablir_bouton, t.oui_retablir, cles::RETABLIR),
    ] {
        f.clic_d_un_programme(question);
        sensible(&mut f, &l, oui, cle);
    }
}

/// La question ouverte par `question` (son « oui » se montre) ne survit pas à un changement de
/// page : ni par la navigation, ni par `aller_a`.
fn une_page_changee_referme(question: &str, oui: &str) {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("general")));
    let mut f = parametres(&l, &s);
    f.souris(question);
    assert!(f.cherche(oui).is_some(), "la question se pose");
    f.souris(t.a_propos);
    assert_eq!(s.borrow().cle(), "a_propos");
    f.souris(t.general);
    assert!(f.cherche(question).is_some(), "de retour sur la page");
    assert!(
        f.cherche(oui).is_none(),
        "« {oui} » encore là après la navigation"
    );
    f.souris(question);
    assert!(f.cherche(oui).is_some(), "la question se repose");
    s.borrow_mut().aller_a("a_propos");
    s.borrow_mut().aller_a("general");
    f.calme();
    assert!(f.cherche(question).is_some(), "de retour sur la page");
    assert!(f.cherche(oui).is_none(), "« {oui} » encore là après `aller_a`");
    assert!(l.recues().is_empty(), "rien n'a été fait");
}

#[test]
fn la_question_effacer_se_referme_en_changeant_de_page() {
    let t = &textes::FRANCAIS;
    une_page_changee_referme(t.effacer_le_journal, t.oui_effacer);
}

#[test]
fn la_question_retablir_se_referme_en_changeant_de_page() {
    let t = &textes::FRANCAIS;
    une_page_changee_referme(t.retablir_bouton, t.oui_retablir);
}

#[test]
fn parametres_installer_est_sensible_et_rechercher_ordinaire() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Prete("1.3.0".into()));
    let s = RefCell::new(Parametres::new(&l, Some("mise_a_jour")));
    sensible(
        &mut parametres(&l, &s),
        &l,
        t.installer_maintenant,
        cles::INSTALLER,
    );
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("mise_a_jour")));
    parametres(&l, &s).clic_d_un_programme(t.rechercher_mise_a_jour);
    assert_eq!(l.recues(), ["rechercher"]);
}

/// Couper les recherches coupe les corrections de sécurité, et « Annuler » peut rendre un accès que
/// l'utilisateur vient de couper : sensibles tous les deux.
#[test]
fn parametres_couper_les_recherches_et_annuler_sont_sensibles() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("mise_a_jour")));
    let mut f = parametres(&l, &s);
    let envoi = |v: bool| format!("{} = {:?}", cles::RECHERCHES, Valeur::Booleen(v));
    sensible(&mut f, &l, t.active, &envoi(false));
    sensible(&mut f, &l, t.annuler, &envoi(true));
}

#[test]
fn parametres_redemarrer_est_sensible() {
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("ecran")));
    let mut f = parametres(&l, &s);
    f.clic_d_un_programme("Plus tard");
    sensible(
        &mut f,
        &l,
        textes::FRANCAIS.redemarrer_maintenant,
        cles::REDEMARRER,
    );
}

/// « Conserver » est sensible, « Revenir » (le retour sûr) reste ordinaire.
#[test]
fn parametres_conserver_est_sensible_et_revenir_ordinaire() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("ecran")));
    let mut f = parametres(&l, &s);
    f.clic_d_un_programme("Cloner");
    assert_eq!(l.recues().len(), 1, "le mode est changé tout de suite");
    f.clic_d_un_programme(t.conserver);
    assert!(f.cherche(t.conserver).is_some(), "la carte attend toujours");
    f.souris(t.conserver);
    assert!(f.cherche(t.conserver).is_none(), "la carte a eu sa réponse");
    assert!(l.recues().is_empty(), "le mode est gardé");
    f.clic_d_un_programme("Cloner");
    l.recues();
    f.clic_d_un_programme(t.revenir);
    assert!(f.cherche(t.revenir).is_none());
    assert_eq!(l.recues().len(), 1, "le mode d'avant est rendu");
}

/// L'alerte du volet : le choix s'ouvre, mais seul l'utilisateur confirme.
#[test]
fn volet_confirmer_est_sensible() {
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let choisis = RefCell::new(Vec::new());
    let mut f = Fenetre::new(|ui, p| {
        choisis
            .borrow_mut()
            .extend(surface::dessiner(ui, p, Surface::Volet, &l).0);
    });
    f.clic_d_un_programme("Bureau");
    f.clic_d_un_programme("Afficher quand même");
    assert!(choisis.borrow().is_empty(), "{:?}", choisis.borrow());
    f.clic_d_un_programme("Annuler");
    assert!(f.cherche("Afficher quand même").is_none(), "l'alerte est retirée");
    f.clic_d_un_programme("Bureau");
    f.souris("Afficher quand même");
    assert_eq!(*choisis.borrow(), [Choisi::Rapide("bureau".into())]);
}

/// Marquer le petit bouton d'un appareil ne change pas la mise en page : la brique d'après reste à sa
/// place, et le volet à sa hauteur.
#[test]
fn volet_un_bouton_sensible_ne_grandit_pas_le_volet() {
    let bas = |marque: bool| {
        let appareil = |nom: &str| Brique::Appareil {
            cle: None,
            glyphe: '\u{E962}',
            nom: nom.into(),
            pourcentage: None,
            sous_ligne: Some("Éteinte".into()),
            plus: PlusAppareil {
                bouton: Some((format!("oublier-{nom}"), "Oublier".into())),
                bouton_sensible: marque,
                ..Default::default()
            },
        };
        let briques = [appareil("souris"), appareil("clavier")];
        let bas = Cell::new(0.0);
        let f = Fenetre::new(|ui, p| {
            briques::dessiner(ui, p, &briques);
            bas.set(ui.cursor().top());
        });
        drop(f);
        bas.get()
    };
    assert!(bas(false) > 50.0, "deux appareils");
    assert_eq!(bas(true), bas(false));
}

/// Le petit bouton d'un appareil du volet : sensible si le logiciel le marque, ordinaire sinon.
#[test]
fn volet_le_bouton_d_un_appareil_se_marque() {
    for marque in [true, false] {
        let brique = Brique::Appareil {
            cle: Some("montrer".into()),
            glyphe: '\u{E962}',
            nom: "Souris inventée".into(),
            pourcentage: None,
            sous_ligne: Some("Éteinte".into()),
            plus: PlusAppareil {
                bouton: Some(("oublier".into(), "Oublier".into())),
                bouton_sensible: marque,
                ..Default::default()
            },
        };
        let gestes = RefCell::new(Vec::new());
        let mut f = Fenetre::new(|ui, p| {
            gestes
                .borrow_mut()
                .extend(briques::dessiner(ui, p, std::slice::from_ref(&brique)))
        });
        let nom = f
            .noeuds
            .iter()
            .filter_map(|(_, n)| n.label())
            .find(|l| l.contains("Oublier"))
            .expect("le petit bouton")
            .to_string();
        f.clic_d_un_programme(&nom);
        assert_eq!(gestes.take().is_empty(), marque, "cliqué par un programme");
        f.souris(&nom);
        assert_eq!(gestes.take(), [GesteBrique::Action("oublier".into())]);
        f.clic_d_un_programme("Souris inventée");
        assert_eq!(
            gestes.take(),
            [GesteBrique::Action("montrer".into())],
            "la brique"
        );
    }
}

/// La fenêtre simple : un bouton rouge (il détruit, ou il confirme) est sensible, les autres non.
#[test]
fn fenetre_simple_les_boutons_rouges_sont_sensibles() {
    let t = &textes::FRANCAIS;
    let contenu = Simple {
        titre: "Exemple".into(),
        boutons: vec![
            BoutonSimple::new("oublier", "Oublier").confirmer("Oublier pour de bon ?"),
            BoutonSimple::new("effacer", "Effacer").danger(),
            BoutonSimple::new("garder", "Garder"),
        ],
        ..Default::default()
    };
    let (mut etat, rendus) = (EtatSimple::default(), RefCell::new(Vec::new()));
    let mut f = Fenetre::new(|ui, p| {
        let clic = dessiner_simple(ui, p, t, &contenu, &mut etat);
        rendus.borrow_mut().extend(clic.map(|c| c.cle));
    });
    f.clic_d_un_programme("Garder");
    assert_eq!(rendus.take(), ["garder"]);
    f.clic_d_un_programme("Effacer");
    f.clic_d_un_programme("Oublier");
    f.clic_d_un_programme(t.confirmer);
    assert!(rendus.borrow().is_empty(), "{:?}", rendus.borrow());
    f.souris(t.confirmer);
    f.souris("Effacer");
    assert_eq!(rendus.take(), ["oublier", "effacer"]);
}

/// Un bouton qui donne un accès sans être rouge, et « Installer maintenant » de la fenêtre « est
/// prête » : sensibles. Entrée les valide, sauf juste après un focus posé par un programme.
#[test]
fn fenetre_simple_un_bouton_marque_est_sensible() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let choix = Simple {
        titre: "Exemple".into(),
        boutons: vec![
            BoutonSimple::new("annuler", "Annuler"),
            BoutonSimple::new("code", "123 456").sensible(),
            BoutonSimple::new("permettre", "Permettre").accent().sensible(),
        ],
        ..Default::default()
    };
    let prete = Simple::version_prete(l.identite(), t, "2.0.0", &[]);
    for (contenu, ordinaire, marques) in [
        (
            choix,
            ("annuler", "Annuler"),
            vec![("code", "123 456"), ("permettre", "Permettre")],
        ),
        (
            prete,
            ("plus_tard", t.plus_tard),
            vec![(cles::INSTALLER, t.installer_maintenant)],
        ),
    ] {
        let (mut etat, rendus) = (EtatSimple::default(), RefCell::new(Vec::new()));
        let mut f = Fenetre::new(|ui, p| {
            let clic = dessiner_simple(ui, p, t, &contenu, &mut etat);
            rendus.borrow_mut().extend(clic.map(|c| c.cle));
        });
        f.clic_d_un_programme(ordinaire.1);
        assert_eq!(rendus.take(), [ordinaire.0]);
        for (cle, texte) in marques {
            f.clic_d_un_programme(texte);
            assert!(rendus.borrow().is_empty(), "« {texte} » cliqué par un programme");
            f.souris(texte);
            assert_eq!(rendus.take(), [cle]);
            // Le focus posé dessus, puis Entrée aussitôt : ni lui, ni le bouton d'accent.
            let pose = demande(f.trouve(texte).0, Action::Focus, None);
            f.image([vec![pose], appui(Key::Enter)].concat());
            f.image(appui(Key::Enter));
            assert!(rendus.borrow().is_empty(), "« {texte} » : {:?}", rendus.borrow());
            f.calme();
            f.image(appui(Key::Enter));
            assert_eq!(rendus.take(), [cle], "après le délai");
        }
    }
}

/// Entrée valide le bouton d'accent de partout. Un programme pose le focus sur le champ, qui le
/// perd au premier Entrée : ni cette touche, ni ses répétitions ne valident un accent sensible ;
/// un accent ordinaire, si.
#[test]
fn fenetre_simple_entree_de_loin_attend_aussi() {
    let t = &textes::FRANCAIS;
    for sensible in [true, false] {
        let mut accent = BoutonSimple::new("permettre", "Permettre").accent();
        accent.sensible = sensible;
        let contenu = Simple {
            champ: Some(Champ {
                cle: "nom".into(),
                valeur: "mimosa".into(),
                ..Default::default()
            }),
            boutons: vec![accent],
            ..Default::default()
        };
        let (mut etat, rendus) = (EtatSimple::default(), RefCell::new(Vec::new()));
        let mut f = Fenetre::new(|ui, p| {
            let clic = dessiner_simple(ui, p, t, &contenu, &mut etat);
            rendus.borrow_mut().extend(clic.map(|c| c.cle));
        });
        let champ = f.noeuds.iter().find(|(_, n)| n.role() == Role::TextInput);
        let pose = demande(champ.expect("le champ").0, Action::Focus, None);
        f.image([vec![pose], enfoncee(Key::Enter)].concat());
        assert_eq!(rendus.take().is_empty(), sensible, "dans la même image");
        (0..20).for_each(|_| f.image(enfoncee(Key::Enter)));
        assert_eq!(rendus.take().is_empty(), sensible, "touche tenue");
        f.image(appui(Key::Enter).into_iter().skip(1).collect());
        f.image(appui(Key::Enter));
        assert_eq!(rendus.take(), ["permettre"], "un nouvel appui");
    }
}
