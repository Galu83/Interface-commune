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
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

use egui::accesskit::{Action, ActionData, ActionRequest, Node, NodeId, TreeId};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Ui};
use interface_commune::alerte::Alerte;
use interface_commune::briques::{Brique, Case};
use interface_commune::dessin::{self, Genre};
use interface_commune::parametres::{Contexte, Parametres};
use interface_commune::surface::{self, Choisi};
use interface_commune::theme::Surface;
use interface_commune::toutes_faites::{BoutonSimple, EtatSimple, Simple, dessiner_simple};
use interface_commune::{
    Communs, Etat, EtatMiseAJour, GenreEtat, Identite, Logiciel, Page, Palette, Reglages, Valeur, apparence,
    cles, polices, sonde, textes,
};

/// Ce que dessine une fenêtre imitée.
type Dessin<'a> = Box<dyn FnMut(&mut Ui, &Palette) + 'a>;

/// Une fenêtre imitée : le contexte d'egui, ce qu'elle dessine, et l'arbre de ses contrôles à la
/// dernière image.
struct Fenetre<'a> {
    ctx: egui::Context,
    palette: Palette,
    dessin: Dessin<'a>,
    noeuds: Vec<(NodeId, Node)>,
    focus: Option<NodeId>,
    temps: f64,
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
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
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
        vec![Page::new("ecran", "Écran", '\u{E7F4}')]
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
            journal_effacable: true,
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
