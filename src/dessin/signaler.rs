//! Le dessin de la fenêtre « Signaler un problème » : ses deux écrans, ce qu'ils retiennent
//! ([`EtatSignaler`]) et ce que l'utilisateur y fait ([`GesteSignaler`]). Ne touche ni au presse-papiers,
//! ni au disque, ni au logiciel : `crate::bords::fenetres::signaler` s'en charge. Ce qui se décide
//! (les écrans, les boutons, les avis, le morceau coupé) est dans le cœur
//! (`ic_coeur::gestes::signaler`).

#[cfg(test)]
pub(crate) mod essais;

use egui::text_edit::TextEditState;
use egui::{Event, Id, Label, OutputCommand, Rect, RichText, ScrollArea, Stroke, StrokeKind, Ui, vec2};

use ic_coeur::gestes::signaler::{SuiviSignaler, geste, sortie};

pub use ic_coeur::gestes::signaler::{BoutonSignaler, DESCRIPTION_MAX, Ecran, GesteSignaler};

use crate::Textes;
use crate::dessin::couleur::couleur;
use crate::dessin::polices;
use crate::dessin::{self, Genre};
use crate::mesures::FENETRE_MARGES;
use crate::theme::{ARRONDI_CONTROLE, Palette, Ton};

/// Le champ ne descend pas sous cette hauteur (points) : dans une fenêtre trop petite, la page
/// entière défile.
const CHAMP_MIN: f32 = 96.0;
/// L'écart entre deux boutons.
const ECART_BOUTONS: f32 = crate::mesures::ESPACEMENT;
/// L'espace ajouté au-dessus et au-dessous du champ.
const AUTOUR_DU_CHAMP: f32 = 4.0;
/// Le cadre du champ, entre son bord et le texte.
const CADRE_DU_CHAMP: f32 = 2.0;

/// Ce que la fenêtre retient d'une image à l'autre.
#[derive(Debug)]
pub struct EtatSignaler {
    /// Où elle en est (dans le cœur).
    pub(crate) suivi: SuiviSignaler,
    /// Ce que l'utilisateur décrit.
    pub description: String,
    /// Le rapport, tel que l'utilisateur l'a laissé.
    pub rapport: String,
    /// Le champ du premier écran a pris le clavier (une fois, à l'ouverture).
    focus_pris: bool,
    /// Mesurés à la dernière image : tout ce qui n'est pas le champ, et la largeur des boutons.
    autour: f32,
    largeur_boutons: f32,
    /// Les boutons dessinés à la dernière image et leur place, puis celle du champ.
    pub boutons_dessines: Vec<(BoutonSignaler, Rect)>,
    /// La place du champ de l'écran montré.
    pub champ_dessine: Rect,
}

impl Default for EtatSignaler {
    fn default() -> Self {
        EtatSignaler {
            suivi: SuiviSignaler::default(),
            description: String::new(),
            rapport: String::new(),
            focus_pris: false,
            autour: 0.0,
            largeur_boutons: 0.0,
            boutons_dessines: Vec::new(),
            champ_dessine: Rect::NOTHING,
        }
    }
}

impl EtatSignaler {
    /// L'écran montré.
    pub fn ecran(&self) -> Ecran {
        self.suivi.ecran()
    }

    /// Le rapport est prêt : le second écran le montre, en entier.
    pub fn rapport_pret(&mut self, texte: &str) {
        self.rapport = sortie::normaliser(texte);
        self.suivi.rapport_pret();
    }

    /// Le rapport n'a pas pu être préparé ; `raison` : ce que dit le logiciel (vide : rien). Le
    /// premier écran reste, avec ce qui a été écrit.
    pub fn preparation_ratee(&mut self, raison: &str) {
        self.suivi.preparation_ratee(raison);
    }

    /// Une copie est finie. Refusée, le morceau qu'un Ctrl+X avait retiré revient.
    pub(crate) fn copie_finie(&mut self, faite: bool) {
        let champ = match self.suivi.ecran() {
            Ecran::Description => &mut self.description,
            Ecran::Rapport => &mut self.rapport,
        };
        self.suivi.copie_finie(faite, champ);
    }

    /// Fait oublier à egui ce qu'il retient des champs (leur historique d'annulation garderait le
    /// texte une fois la fenêtre fermée, et le rendrait à la suivante) ; le premier champ reprend
    /// le clavier.
    pub(crate) fn oublier_les_champs(&mut self, ctx: &egui::Context) {
        for ecran in [Ecran::Description, Ecran::Rapport] {
            TextEditState::default().store(ctx, id_du_champ(ecran));
        }
        self.focus_pris = false;
    }

    fn champ(&self) -> &String {
        match self.suivi.ecran() {
            Ecran::Description => &self.description,
            Ecran::Rapport => &self.rapport,
        }
    }

    fn champ_mut(&mut self) -> &mut String {
        match self.suivi.ecran() {
            Ecran::Description => &mut self.description,
            Ecran::Rapport => &mut self.rapport,
        }
    }
}

fn id_du_champ(ecran: Ecran) -> Id {
    Id::unique(("interface-commune : signaler", ecran))
}

/// Dessine la fenêtre dans ce `Ui`, dont elle prend toute la place ; rend ce que l'utilisateur
/// demande.
///
/// **Aucune copie ne part d'ici par egui** : Ctrl+C et Ctrl+X, que le champ d'egui enverrait au
/// presse-papiers ordinaire (historique et presse-papiers en ligne compris), sont retenus et rendus
/// par [`GesteSignaler::Copier`].
pub fn dessiner(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<GesteSignaler> {
    let commandes = ui.ctx().output(|o| o.commands.len());
    let coupe = ui.input(|i| i.events.iter().any(|ev| matches!(ev, Event::Cut)));
    let avant = coupe.then(|| e.champ().clone());
    // Un nom par écran : le clavier ne passe pas d'un bouton du premier à un bouton du second.
    let clic = ui.push_id(e.ecran(), |ui| page(ui, p, t, e)).inner;
    let Some(morceau) = retenir_la_copie(ui.ctx(), commandes) else {
        return clic;
    };
    let apres = e.champ().clone();
    e.suivi.copie_du_champ(avant, &apres);
    Some(GesteSignaler::Copier(morceau))
}

/// Retire ce qu'egui allait copier depuis que cette fenêtre se dessine (`avant` : le nombre de
/// commandes au début) ; rend le dernier texte.
fn retenir_la_copie(ctx: &egui::Context, avant: usize) -> Option<String> {
    ctx.output_mut(|o| {
        let mut retenu = None;
        let miennes = o.commands.split_off(avant.min(o.commands.len()));
        for commande in miennes {
            if let OutputCommand::CopyText(texte) = commande {
                retenu = Some(texte);
            } else {
                o.commands.push(commande);
            }
        }
        retenu
    })
}

fn page(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<GesteSignaler> {
    e.boutons_dessines.clear();
    // Le champ prend la hauteur que le reste lui laisse.
    let hauteur = (ui.available_height() - e.autour).max(CHAMP_MIN).floor();
    let mut geste = None;
    let totale = ScrollArea::vertical()
        .id_salt("page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(FENETRE_MARGES[0], FENETRE_MARGES[1]))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = crate::mesures::ESPACEMENT;
                    let titre = entete(ui, p, t, e.ecran());
                    ui.add_space(AUTOUR_DU_CHAMP);
                    champ(ui, p, t, e, hauteur, titre);
                    ui.add_space(AUTOUR_DU_CHAMP);
                    geste = boutons(ui, p, t, e);
                    avis(ui, p, t, e);
                })
                .response
                .rect
                .height()
        })
        .inner;
    let autour = totale - e.champ_dessine.height();
    if (autour - e.autour).abs() > 0.5 {
        e.autour = autour;
        ui.ctx().request_repaint();
    }
    geste
}

/// Le titre de l'écran et sa phrase ; rend l'identifiant du titre (le nom du champ, pour un
/// lecteur d'écran).
fn entete(ui: &mut Ui, p: &Palette, t: &Textes, ecran: Ecran) -> Id {
    let (titre, phrase) = match ecran {
        Ecran::Description => (t.signaler_question, t.signaler_rien_envoye),
        Ecran::Rapport => (t.signaler_rapport, t.signaler_relire),
    };
    let titre = RichText::new(dessin::insecables(titre)).font(polices::titre_de_fenetre());
    let id = ui.add(Label::new(titre).wrap()).id;
    let phrase = RichText::new(dessin::insecables(phrase)).color(couleur(p.texte_secondaire));
    ui.add(Label::new(phrase).wrap());
    id
}

/// Le champ de l'écran : il défile, et garde son cadre autour de lui.
fn champ(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler, hauteur: f32, titre: Id) {
    let ecran = e.ecran();
    let id = id_du_champ(ecran);
    let modifiable = e.suivi.champ_modifiable();
    if ecran == Ecran::Description && !e.focus_pris {
        e.focus_pris = true;
        ui.memory_mut(|m| m.request_focus(id));
    }
    let cadre = egui::Frame::new()
        .fill(couleur(p.controle))
        .corner_radius(ARRONDI_CONTROLE)
        .inner_margin(CADRE_DU_CHAMP)
        .show(ui, |ui| {
            ui.set_height(hauteur - 2.0 * CADRE_DU_CHAMP);
            // La barre de défilement se voit sans y passer la souris : le rapport est à relire en
            // entier, et il faut voir qu'il continue.
            let barre = &mut ui.spacing_mut().scroll;
            barre.floating_width = 4.0;
            barre.dormant_handle_opacity = 0.6;
            ScrollArea::vertical()
                .id_salt("champ")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let place = vec2(0.0, ui.available_height());
                    let mut champ = egui::TextEdit::multiline(e.champ_mut())
                        .id(id)
                        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 8)))
                        .desired_width(f32::INFINITY)
                        .desired_rows(1)
                        .min_size(place)
                        .interactive(modifiable);
                    if ecran == Ecran::Description {
                        champ = champ.char_limit(DESCRIPTION_MAX).hint_text(t.signaler_indice);
                    }
                    ui.add(champ)
                })
                .inner
        });
    let reponse = cadre.inner.labelled_by(titre);
    let actif = reponse.has_focus();
    let trait_ = if actif {
        Stroke::new(crate::mesures::FOCUS_TRAIT, couleur(p.accent))
    } else {
        Stroke::new(1.0, couleur(p.bord_controle))
    };
    let rect = cadre.response.rect;
    ui.painter()
        .rect_stroke(rect, ARRONDI_CONTROLE, trait_, StrokeKind::Inside);
    if reponse.changed() {
        e.suivi.texte_change();
    }
    e.suivi.champ_actif(actif);
    e.champ_dessine = rect;
}

/// Les boutons, à droite, dans l'ordre où Tab les suit.
fn boutons(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<GesteSignaler> {
    let mut clique = None;
    // Côte à côte, à droite ; l'un sous l'autre quand la fenêtre est trop étroite.
    let gauche = ui.available_width() - e.largeur_boutons;
    let poser = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = vec2(ECART_BOUTONS, ECART_BOUTONS);
        if gauche > 0.0 {
            ui.add_space(gauche);
        }
        let mut largeur = -ECART_BOUTONS;
        for &b in e.suivi.boutons() {
            let (texte, genre) = allure(b, t);
            let r = ui
                .add_enabled_ui(e.suivi.bouton_actif(b), |ui| {
                    dessin::bouton(ui, p, None, texte, genre)
                })
                .inner;
            if r.clicked() {
                clique = Some(b);
            }
            largeur += ECART_BOUTONS + r.rect.width();
            e.boutons_dessines.push((b, r.rect));
        }
        if (largeur - e.largeur_boutons).abs() > 0.5 {
            e.largeur_boutons = largeur;
            ui.ctx().request_repaint();
        }
    };
    if gauche >= 0.0 {
        ui.horizontal(poser);
    } else {
        ui.vertical(poser);
    }
    clique.map(|b| geste(b, &e.rapport))
}

/// Le mot d'un bouton et son allure : en accent, celui qui mène plus loin.
fn allure(bouton: BoutonSignaler, t: &Textes) -> (&'static str, Genre) {
    match bouton {
        BoutonSignaler::Continuer => (t.signaler_continuer, Genre::Accent),
        BoutonSignaler::Annuler => (t.signaler_annuler, Genre::Normal),
        BoutonSignaler::Copier => (t.signaler_copier, Genre::Accent),
        BoutonSignaler::Enregistrer => (t.signaler_enregistrer, Genre::Normal),
        BoutonSignaler::Fermer => (t.fermer, Genre::Normal),
    }
}

/// Sous les boutons : un refus, une réussite, ou le champ qui est plein. Sa ligne est gardée même
/// vide : les boutons ne bougent pas sous la souris quand un avis vient ou s'en va.
fn avis(ui: &mut Ui, p: &Palette, t: &Textes, e: &EtatSignaler) {
    let vide = || (Ton::Normal, " ".into());
    let (ton, texte) = e.suivi.ligne_d_avis(t, &e.description).unwrap_or_else(vide);
    let texte =
        RichText::new(dessin::insecables(&texte)).color(couleur(ic_coeur::theme::couleur_du_ton(ton, p)));
    ui.add(Label::new(texte).wrap());
}
