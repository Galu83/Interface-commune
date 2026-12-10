//! Le dessin de la fenêtre « Signaler un problème » : ses deux écrans, ce qu'ils retiennent
//! ([`EtatSignaler`]) et ce que l'utilisateur y fait ([`Geste`]). Ne touche ni au presse-papiers, ni
//! au disque, ni au logiciel.

use egui::text_edit::TextEditState;
use egui::{Event, Id, Label, OutputCommand, Rect, RichText, ScrollArea, Stroke, StrokeKind, Ui, vec2};

use super::sortie;
use crate::apparence::couleur;
use crate::dessin::{self, Genre};
use crate::theme::{ARRONDI_CONTROLE, Palette, Ton};
use crate::{Textes, polices};

/// Ce que l'utilisateur peut décrire, au plus (caractères).
pub const DESCRIPTION_MAX: usize = 4_000;

/// Marges de la fenêtre (gauche et droite, haut et bas).
const MARGE: [i8; 2] = [24, 20];
/// Le champ ne descend pas sous cette hauteur (points) : dans une fenêtre trop petite, la page
/// entière défile.
const CHAMP_MIN: f32 = 96.0;
/// L'écart entre deux boutons.
const ECART_BOUTONS: f32 = 8.0;

/// L'écran montré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ecran {
    /// « Que s'est-il passé ? »
    Description,
    /// Le rapport, à relire.
    Rapport,
}

/// Un travail en cours, hors du fil des fenêtres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Attente {
    Preparation,
    Enregistrement,
}

/// Ce que la fenêtre dit sous ses boutons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Avis {
    Preparation,
    /// Le logiciel n'a pas pu préparer le rapport : sa raison, vide s'il n'en donne pas.
    Echec(String),
    Copie,
    CopieRefusee,
    Enregistre,
    EnregistrementRefuse,
}

impl Avis {
    fn ton(&self) -> Ton {
        match self {
            Avis::Preparation => Ton::EnCours,
            Avis::Copie | Avis::Enregistre => Ton::Bon,
            Avis::Echec(_) | Avis::CopieRefusee | Avis::EnregistrementRefuse => Ton::Probleme,
        }
    }

    pub(super) fn texte(&self, t: &Textes) -> String {
        match self {
            Avis::Preparation => t.signaler_preparation.into(),
            Avis::Echec(raison) => format!("{} {}", t.signaler_echec, raison.trim()).trim().into(),
            Avis::Copie => t.signaler_copie.into(),
            Avis::CopieRefusee => t.signaler_copie_refusee.into(),
            Avis::Enregistre => t.signaler_enregistre.into(),
            Avis::EnregistrementRefuse => t.signaler_enregistrement_refuse.into(),
        }
    }
}

/// Les boutons des deux écrans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoutonSignaler {
    Continuer,
    Annuler,
    Copier,
    Enregistrer,
    Fermer,
}

/// Ce que l'utilisateur demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Geste {
    /// Préparer le rapport avec la description écrite.
    Continuer,
    /// Copier ce texte : tout le rapport (le bouton), ou le morceau choisi (Ctrl+C, Ctrl+X).
    Copier(String),
    Enregistrer,
    Fermer,
}

/// Le champ, avant et après un Ctrl+X : si Windows refuse la copie, le morceau coupé revient.
#[derive(Debug)]
struct Coupe {
    avant: String,
    apres: String,
}

/// Ce que la fenêtre retient d'une image à l'autre.
#[derive(Debug)]
pub struct EtatSignaler {
    ecran: Ecran,
    /// Ce que l'utilisateur décrit.
    pub description: String,
    /// Le rapport, tel que l'utilisateur l'a laissé.
    pub rapport: String,
    pub(super) avis: Option<Avis>,
    pub(super) attente: Option<Attente>,
    coupe: Option<Coupe>,
    /// Le champ avait le clavier à la dernière image.
    champ_actif: bool,
    /// Le champ du premier écran a pris le clavier (une fois, à l'ouverture).
    focus_pris: bool,
    /// Mesurés à la dernière image : tout ce qui n'est pas le champ, et la largeur des boutons.
    autour: f32,
    largeur_boutons: f32,
    /// Les boutons dessinés à la dernière image et leur place, puis celle du champ.
    pub boutons_dessines: Vec<(BoutonSignaler, Rect)>,
    pub champ_dessine: Rect,
}

impl Default for EtatSignaler {
    fn default() -> Self {
        EtatSignaler {
            ecran: Ecran::Description,
            description: String::new(),
            rapport: String::new(),
            avis: None,
            attente: None,
            coupe: None,
            champ_actif: false,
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
        self.ecran
    }

    /// Le rapport est prêt : le second écran le montre, en entier.
    pub fn rapport_pret(&mut self, texte: &str) {
        self.rapport = sortie::normaliser(texte);
        self.ecran = Ecran::Rapport;
        self.attente = None;
        self.avis = None;
        self.coupe = None;
        self.champ_actif = false;
    }

    /// Le rapport n'a pas pu être préparé ; `raison` : ce que dit le logiciel (vide : rien). Le
    /// premier écran reste, avec ce qui a été écrit.
    pub fn preparation_ratee(&mut self, raison: &str) {
        self.attente = None;
        self.avis = Some(Avis::Echec(raison.into()));
    }

    /// Une copie est finie. Refusée, le morceau qu'un Ctrl+X avait retiré revient (si le texte n'a
    /// pas changé depuis).
    pub(super) fn copie_finie(&mut self, faite: bool) {
        self.avis = Some(if faite { Avis::Copie } else { Avis::CopieRefusee });
        if let Some(c) = self.coupe.take()
            && !faite
            && *self.champ() == c.apres
        {
            *self.champ_mut() = c.avant;
        }
    }

    /// Échap ; vrai s'il a servi (dans le rapport, il quitte d'abord le texte : une touche
    /// machinale ne jette pas ce qu'on vient de relire).
    pub(super) fn echap(&mut self) -> bool {
        self.ecran == Ecran::Rapport && std::mem::take(&mut self.champ_actif)
    }

    /// Fait oublier à egui ce qu'il retient des champs (leur historique d'annulation garderait le
    /// texte une fois la fenêtre fermée, et le rendrait à la suivante) ; le premier champ reprend
    /// le clavier.
    pub(super) fn oublier_les_champs(&mut self, ctx: &egui::Context) {
        for ecran in [Ecran::Description, Ecran::Rapport] {
            TextEditState::default().store(ctx, id_du_champ(ecran));
        }
        self.focus_pris = false;
    }

    fn champ(&self) -> &String {
        match self.ecran {
            Ecran::Description => &self.description,
            Ecran::Rapport => &self.rapport,
        }
    }

    fn champ_mut(&mut self) -> &mut String {
        match self.ecran {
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
/// par [`Geste::Copier`].
pub fn dessiner(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<Geste> {
    let commandes = ui.ctx().output(|o| o.commands.len());
    let coupe = ui.input(|i| i.events.iter().any(|ev| matches!(ev, Event::Cut)));
    let avant = coupe.then(|| e.champ().clone());
    // Un nom par écran : le clavier ne passe pas d'un bouton du premier à un bouton du second.
    let clic = ui.push_id(e.ecran, |ui| page(ui, p, t, e)).inner;
    let Some(morceau) = retenir_la_copie(ui.ctx(), commandes) else {
        return clic;
    };
    e.coupe = avant.filter(|a| a != e.champ()).map(|avant| Coupe {
        avant,
        apres: e.champ().clone(),
    });
    Some(Geste::Copier(morceau))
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

fn page(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<Geste> {
    e.boutons_dessines.clear();
    // Le champ prend la hauteur que le reste lui laisse.
    let hauteur = (ui.available_height() - e.autour).max(CHAMP_MIN).floor();
    let mut geste = None;
    let totale = ScrollArea::vertical()
        .id_salt("page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(MARGE[0], MARGE[1]))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let titre = entete(ui, p, t, e.ecran);
                    ui.add_space(4.0);
                    champ(ui, p, t, e, hauteur, titre);
                    ui.add_space(4.0);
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
    let titre = RichText::new(dessin::insecables(titre)).font(polices::semibold(20.0));
    let id = ui.add(Label::new(titre).wrap()).id;
    let phrase = RichText::new(dessin::insecables(phrase)).color(couleur(p.texte_secondaire));
    ui.add(Label::new(phrase).wrap());
    id
}

/// Le champ de l'écran : il défile, et garde son cadre autour de lui.
fn champ(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler, hauteur: f32, titre: Id) {
    let ecran = e.ecran;
    let id = id_du_champ(ecran);
    let modifiable = e.attente != Some(Attente::Preparation);
    if ecran == Ecran::Description && !e.focus_pris {
        e.focus_pris = true;
        ui.memory_mut(|m| m.request_focus(id));
    }
    let cadre = egui::Frame::new()
        .fill(couleur(p.controle))
        .corner_radius(ARRONDI_CONTROLE)
        .inner_margin(2.0)
        .show(ui, |ui| {
            ui.set_height(hauteur - 4.0);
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
        Stroke::new(2.0, couleur(p.accent))
    } else {
        Stroke::new(1.0, couleur(p.bord_controle))
    };
    let rect = cadre.response.rect;
    ui.painter()
        .rect_stroke(rect, ARRONDI_CONTROLE, trait_, StrokeKind::Inside);
    if reponse.changed() {
        // « Copié » ne vaut plus pour le texte changé.
        e.avis = None;
    }
    e.champ_actif = actif;
    e.champ_dessine = rect;
}

/// Les boutons, à droite, dans l'ordre où Tab les suit.
fn boutons(ui: &mut Ui, p: &Palette, t: &Textes, e: &mut EtatSignaler) -> Option<Geste> {
    use BoutonSignaler as B;
    let libre = e.attente.is_none();
    let liste: &[(B, &str, Genre, bool)] = match e.ecran {
        Ecran::Description => &[
            (B::Continuer, t.signaler_continuer, Genre::Accent, libre),
            (B::Annuler, t.signaler_annuler, Genre::Normal, true),
        ],
        Ecran::Rapport => &[
            (B::Copier, t.signaler_copier, Genre::Accent, true),
            (B::Enregistrer, t.signaler_enregistrer, Genre::Normal, libre),
            (B::Fermer, t.fermer, Genre::Normal, true),
        ],
    };
    let mut clique = None;
    // Côte à côte, à droite ; l'un sous l'autre quand la fenêtre est trop étroite.
    let gauche = ui.available_width() - e.largeur_boutons;
    let poser = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = vec2(ECART_BOUTONS, ECART_BOUTONS);
        if gauche > 0.0 {
            ui.add_space(gauche);
        }
        let mut largeur = -ECART_BOUTONS;
        for &(b, texte, genre, actif) in liste {
            let r = ui
                .add_enabled_ui(actif, |ui| dessin::bouton(ui, p, None, texte, genre))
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
    Some(match clique? {
        B::Continuer => Geste::Continuer,
        B::Copier => Geste::Copier(e.rapport.clone()),
        B::Enregistrer => Geste::Enregistrer,
        B::Annuler | B::Fermer => Geste::Fermer,
    })
}

/// Sous les boutons : un refus, une réussite, ou le champ qui est plein. Sa ligne est gardée même
/// vide : les boutons ne bougent pas sous la souris quand un avis vient ou s'en va.
fn avis(ui: &mut Ui, p: &Palette, t: &Textes, e: &EtatSignaler) {
    let (ton, texte) = match &e.avis {
        Some(a) => (a.ton(), a.texte(t)),
        None if e.ecran == Ecran::Description && e.description.chars().count() >= DESCRIPTION_MAX => {
            (Ton::Normal, t.signaler_limite.into())
        }
        None => (Ton::Normal, " ".into()),
    };
    let texte = RichText::new(dessin::insecables(&texte)).color(couleur(ton.couleur(p)));
    ui.add(Label::new(texte).wrap());
}
