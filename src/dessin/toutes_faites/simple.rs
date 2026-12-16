//! La fenêtre « simple », dessinée sans fenêtre : titre, texte, nouveautés, état, barre
//! d'avancement, champ, choix, boutons (avec confirmation) ; sa hauteur suit son contenu,
//! jusqu'à un plafond ([`HAUTEUR_MAX`]) au-delà duquel on défile. Reprise de Vocalis
//! (`interface/src/simples.rs`).

use egui::text_edit::TextEditState;
use egui::{Align, RichText, Sense, TextureHandle, Ui, vec2};
use ic_coeur::gestes::simple::{self as regles, BoutonClique, BoutonVu};

use crate::dessin::couleur::couleur;
use crate::dessin::polices;
use crate::dessin::{self, Genre};
use crate::mesures::FENETRE_MARGES;
use crate::theme::Palette;
use crate::{FaireLogo, Textes};

/// Hauteur au plus d'une fenêtre simple (points) : au-delà, le contenu défile.
pub(crate) const HAUTEUR_MAX: f32 = 640.0;
/// Taille du logo d'une fenêtre simple (points).
const TAILLE_LOGO: f32 = 36.0;

/// La couleur d'un texte d'état : le ton commun ([`crate::theme::Ton`]), gardé ici sous
/// son ancien chemin.
pub use crate::theme::Ton;

/// Un bouton du bas d'une fenêtre simple.
#[derive(Debug, Clone, PartialEq)]
pub struct BoutonSimple {
    /// Ce que le rappel reçoit quand on le clique.
    pub cle: String,
    /// Ce qui s'affiche sur le bouton.
    pub texte: String,
    /// Une icône devant le texte (Segoe Fluent Icons).
    pub glyphe: Option<char>,
    /// Son allure ; Entrée valide le premier bouton d'accent actif.
    pub genre: Genre,
    /// Faux : grisé, il ne se clique pas.
    pub actif: bool,
    /// Non vide : un premier clic demande confirmation (ce texte, en rouge ; le bouton devient
    /// « Confirmer »), le second valide.
    pub confirmer: String,
    /// Aucun autre programme ne le clique ([`BoutonSimple::sensible`]). Un bouton rouge l'est
    /// toujours, quoi que dise ce champ.
    pub sensible: bool,
}

impl BoutonSimple {
    /// Un bouton ordinaire, sans icône ni confirmation.
    pub fn new(cle: &str, texte: &str) -> BoutonSimple {
        BoutonSimple {
            cle: cle.into(),
            texte: texte.into(),
            glyphe: None,
            genre: Genre::Normal,
            actif: true,
            confirmer: String::new(),
            sensible: false,
        }
    }

    /// Le bouton d'accent : celui qu'Entrée valide.
    pub fn accent(mut self) -> BoutonSimple {
        self.genre = Genre::Accent;
        self
    }

    /// Une action qui détruit (texte rouge) : sensible ([`dessin::sensible`]), comme le
    /// « Confirmer » de [`BoutonSimple::confirmer`].
    pub fn danger(mut self) -> BoutonSimple {
        self.genre = Genre::Danger;
        self
    }

    /// Aucun autre programme ne le clique ([`dessin::sensible`]), sans être rouge : pour un bouton
    /// qui donne un accès, installe ou confirme. D'accent, Entrée le valide toujours.
    pub fn sensible(mut self) -> BoutonSimple {
        self.sensible = true;
        self
    }

    /// Cette icône devant le texte.
    pub fn glyphe(mut self, g: char) -> BoutonSimple {
        self.glyphe = Some(g);
        self
    }

    /// Grisé : il ne se clique pas.
    pub fn inactif(mut self) -> BoutonSimple {
        self.actif = false;
        self
    }

    /// Ne valide qu'au second clic, après cette question.
    pub fn confirmer(mut self, question: &str) -> BoutonSimple {
        self.confirmer = question.into();
        self
    }
}

/// Un champ d'une ligne.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Champ {
    /// Changer de clé remet le champ à `valeur` ; sinon ce que l'utilisateur écrit reste.
    pub cle: String,
    /// Le texte au-dessus du champ ; vide : aucun.
    pub libelle: String,
    /// Ce que le champ contient au départ.
    pub valeur: String,
}

/// Un choix parmi quelques options (boutons ronds).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChoixSimple {
    /// Changer de clé remet le choix à `valeur` ; sinon celui de l'utilisateur reste.
    pub cle: String,
    /// Le texte au-dessus des options ; vide : aucun.
    pub libelle: String,
    /// La clé de l'option choisie au départ.
    pub valeur: String,
    /// (clé, texte) de chaque option.
    pub options: Vec<(String, String)>,
}

/// Ce que montre une fenêtre simple ; un texte vide n'est pas dessiné.
#[derive(Debug, Clone, Default)]
pub struct Simple {
    /// En gros, en haut (pas celui de la barre de titre).
    pub titre: String,
    /// Sous le titre, en texte secondaire.
    pub sous_titre: String,
    /// Le logo du logiciel à gauche du titre (`Identite::logo`).
    pub logo: Option<FaireLogo>,
    /// Une carte « Nouveautés » (elle défile au-delà de 180 points).
    pub nouveautes: String,
    /// Où en est le travail, à la couleur de `ton`.
    pub statut: String,
    /// Le ton du statut (réussite, attention, erreur…).
    pub ton: Ton,
    /// La barre d'avancement, de 0 à 1.
    pub barre: Option<f32>,
    /// Une précision en petit, sous la barre.
    pub detail: String,
    /// Un champ à remplir ; il prend le clavier à l'ouverture.
    pub champ: Option<Champ>,
    /// Un choix à faire.
    pub choix: Option<ChoixSimple>,
    /// De gauche à droite, alignés à droite.
    pub boutons: Vec<BoutonSimple>,
    /// Largeur du contenu (points) ; 0 : la largeur par défaut (440).
    pub largeur: f32,
}

impl Simple {
    /// La largeur du contenu (points), sans les marges, entre 240 et 900 (la règle :
    /// `ic_coeur::gestes::simple::largeur`).
    pub fn largeur(&self) -> f32 {
        regles::largeur(self.largeur)
    }

    /// La largeur de la fenêtre, marges comprises.
    pub fn largeur_fenetre(&self) -> f32 {
        self.largeur() + 2.0 * FENETRE_MARGES[0] as f32
    }
}

/// Un bouton cliqué, avec ce que contiennent le champ et le choix.
#[derive(Debug, Clone, PartialEq)]
pub struct ClicSimple {
    /// La clé du bouton.
    pub cle: String,
    /// Ce qui est écrit dans le champ ; `None` : la fenêtre n'en a pas.
    pub champ: Option<String>,
    /// La clé de l'option choisie ; `None` : la fenêtre n'a pas de choix.
    pub choix: Option<String>,
}

/// Ce qui ne se dessine pas d'une image à l'autre : ce que l'utilisateur écrit et choisit,
/// une confirmation qui attend, la hauteur du contenu.
#[derive(Default)]
pub struct EtatSimple {
    /// (clé du champ, texte écrit).
    champ: Option<(String, String)>,
    /// Ce champ a été dessiné : il a pris le clavier, egui n'en retient rien d'avant.
    champ_pret: bool,
    /// (clé du choix, option choisie).
    choix: Option<(String, String)>,
    logo: Option<TextureHandle>,
    /// Le bouton qui attend sa confirmation.
    confirmer: Option<String>,
    /// Le bouton d'accent **sensible** qu'Entrée valide, et depuis quand il est là (l'horloge
    /// d'egui) : une Entrée destinée à ce qu'il remplace ne compte pas.
    accent_sensible: Option<(String, f64)>,
    /// La hauteur du contenu à la dernière image (points, marges comprises, au plus
    /// [`HAUTEUR_MAX`]).
    pub(crate) hauteur: f32,
    /// Les boutons dessinés à la dernière image (clé, place).
    pub boutons_dessines: Vec<(String, egui::Rect)>,
}

impl EtatSimple {
    /// Une fenêtre de Windows neuve : le champ y prend le clavier, et le logo est à refaire (sa
    /// texture est morte avec la boucle des fenêtres, C-135).
    pub(crate) fn fenetre_neuve(&mut self) {
        self.logo = None;
        self.champ_pret = false;
        self.accent_sensible = None;
    }

    /// Depuis combien de secondes le bouton qu'Entrée valide est là ; sans fin s'il n'est pas
    /// sensible.
    fn accent_montre_depuis(&mut self, s: &Simple, maintenant: f64) -> f64 {
        let accent = s.boutons.iter().find(|b| b.genre == Genre::Accent && b.actif);
        let Some(b) = accent.filter(|b| b.sensible) else {
            self.accent_sensible = None;
            return f64::INFINITY;
        };
        let connu = self.accent_sensible.take().filter(|(cle, _)| *cle == b.cle);
        let (_, depuis) = self
            .accent_sensible
            .insert(connu.unwrap_or((b.cle.clone(), maintenant)));
        maintenant - *depuis
    }

    fn synchroniser(&mut self, s: &Simple) {
        match &s.champ {
            Some(c) if self.champ.as_ref().map(|x| &x.0) != Some(&c.cle) => {
                self.champ = Some((c.cle.clone(), c.valeur.clone()));
            }
            None => self.champ = None,
            _ => {}
        }
        match &s.choix {
            Some(c) if self.choix.as_ref().map(|x| &x.0) != Some(&c.cle) => {
                self.choix = Some((c.cle.clone(), c.valeur.clone()));
            }
            None => self.choix = None,
            _ => {}
        }
        if self
            .confirmer
            .as_ref()
            .is_some_and(|c| !s.boutons.iter().any(|b| &b.cle == c && b.actif))
        {
            self.confirmer = None;
        }
    }

    /// Ce que contient le champ.
    pub(crate) fn champ(&self) -> Option<&str> {
        self.champ.as_ref().map(|c| c.1.as_str())
    }

    /// L'option choisie.
    pub(crate) fn choix(&self) -> Option<&str> {
        self.choix.as_ref().map(|c| c.1.as_str())
    }

    /// Une confirmation attend-elle (le premier clic d'un bouton qui en demande une) ?
    pub(crate) fn confirmation_en_attente(&self) -> bool {
        self.confirmer.is_some()
    }

    /// Abandonne la confirmation qui attend (Échap, selon le cœur).
    pub(crate) fn abandonner(&mut self) {
        self.confirmer = None;
    }

    fn clic(&self, cle: String) -> ClicSimple {
        ClicSimple {
            cle,
            champ: self.champ().map(Into::into),
            choix: self.choix().map(Into::into),
        }
    }
}

/// La barre d'avancement de Windows 11 : un rail fin, rempli de la couleur d'accent.
pub(crate) fn barre_avancement(ui: &mut Ui, p: &Palette, v: f32) {
    use crate::mesures::BARRE_AVANCEMENT;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), BARRE_AVANCEMENT), Sense::hover());
    let arrondi = egui::CornerRadius::same((BARRE_AVANCEMENT / 2.0) as u8);
    ui.painter().rect_filled(r, arrondi, couleur(p.bord_controle));
    let mut plein = r;
    plein.set_width((r.width() * v.clamp(0.0, 1.0)).max(if v > 0.0 { BARRE_AVANCEMENT } else { 0.0 }));
    ui.painter().rect_filled(plein, arrondi, couleur(p.accent));
}

fn texture_logo(ui: &Ui, logo: FaireLogo) -> Option<TextureHandle> {
    let t = 64usize;
    let px = logo(t as u32).filter(|px| px.len() == t * t * 4)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([t, t], &px);
    Some(
        ui.ctx()
            .load_texture("logo-simple", image, egui::TextureOptions::LINEAR),
    )
}

fn texte_long(ui: &mut Ui, texte: RichText) {
    ui.add(egui::Label::new(texte).wrap());
}

/// Le bouton cliqué à cette image, s'il y en a un.
type ClicBrut = Option<BoutonClique>;

/// Dessine une fenêtre simple dans ce `Ui` ; rend le bouton cliqué (au plus un par image).
/// Entrée valide le bouton d'accent actif.
pub fn dessiner_simple(
    ui: &mut Ui,
    p: &Palette,
    t: &Textes,
    s: &Simple,
    e: &mut EtatSimple,
) -> Option<ClicSimple> {
    e.synchroniser(s);
    e.boutons_dessines.clear();
    let mut clic: ClicBrut = None;
    let largeur = s.largeur();
    let rep = egui::ScrollArea::vertical()
        .max_height(HAUTEUR_MAX)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(FENETRE_MARGES[0], FENETRE_MARGES[1]))
                .show(ui, |ui| {
                    ui.set_width(largeur);
                    ui.spacing_mut().item_spacing.y = crate::mesures::ESPACEMENT;
                    clic = contenu(ui, p, t, s, e);
                })
                .response
                .rect
                .height()
        });
    e.hauteur = rep.inner.min(HAUTEUR_MAX);
    valider(ui, s, e, clic)
}

/// Tout le contenu, de haut en bas ; rend le bouton cliqué.
fn contenu(ui: &mut Ui, p: &Palette, t: &Textes, s: &Simple, e: &mut EtatSimple) -> ClicBrut {
    entete(ui, p, s, e);
    nouveautes(ui, p, t, s);
    etat(ui, p, s);
    champ(ui, s, e);
    choix(ui, s, e);
    boutons(ui, p, t, s, e)
}

/// Le logo, le titre et le sous-titre.
fn entete(ui: &mut Ui, p: &Palette, s: &Simple, e: &mut EtatSimple) {
    if s.logo.is_none() && s.titre.is_empty() && s.sous_titre.is_empty() {
        return;
    }
    ui.horizontal_top(|ui| {
        if let Some(l) = s.logo {
            if e.logo.is_none() {
                e.logo = texture_logo(ui, l);
            }
            if let Some(texture) = &e.logo {
                ui.add(egui::Image::new(texture).fit_to_exact_size(vec2(TAILLE_LOGO, TAILLE_LOGO)));
            }
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = crate::mesures::ECART_TITRE_PHRASE;
            if !s.titre.is_empty() {
                texte_long(ui, RichText::new(&s.titre).font(polices::titre_de_fenetre()));
            }
            if !s.sous_titre.is_empty() {
                texte_long(
                    ui,
                    RichText::new(dessin::insecables(&s.sous_titre)).color(couleur(p.texte_secondaire)),
                );
            }
        });
    });
}

/// La carte « Nouveautés », qui défile au-delà de 180 points.
fn nouveautes(ui: &mut Ui, p: &Palette, t: &Textes, s: &Simple) {
    if s.nouveautes.trim().is_empty() {
        return;
    }
    dessin::cadre_carte(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t.nouveautes).font(polices::semibold(crate::theme::TAILLE_TEXTE)));
        egui::ScrollArea::vertical()
            .id_salt("nouveautes")
            .max_height(180.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.add(egui::Label::new(s.nouveautes.trim()).wrap());
            });
    });
}

/// L'état (dans sa couleur), la barre d'avancement et la précision en petit.
fn etat(ui: &mut Ui, p: &Palette, s: &Simple) {
    if !s.statut.is_empty() {
        texte_long(
            ui,
            RichText::new(dessin::insecables(&s.statut))
                .color(couleur(ic_coeur::theme::couleur_du_ton(s.ton, p))),
        );
    }
    if let Some(b) = s.barre {
        barre_avancement(ui, p, b);
    }
    if !s.detail.is_empty() {
        texte_long(
            ui,
            RichText::new(&s.detail)
                .size(crate::theme::TAILLE_PETIT)
                .color(couleur(p.texte_secondaire)),
        );
    }
}

/// Le champ d'une ligne ; il prend le focus à l'ouverture.
fn champ(ui: &mut Ui, s: &Simple, e: &mut EtatSimple) {
    let (Some(c), Some((_, texte))) = (&s.champ, e.champ.as_mut()) else {
        return;
    };
    if !c.libelle.is_empty() {
        ui.label(&c.libelle);
    }
    let r = ui.add(
        egui::TextEdit::singleline(texte)
            .desired_width(f32::INFINITY)
            .char_limit(200),
    );
    // À l'ouverture seulement : le champ prend le focus, et egui oublie ce qu'il en retient. Une
    // fenêtre fermée puis reprise (C-131) garde ses identifiants : Ctrl+Z y ramènerait ce qu'on
    // avait tapé à l'ouverture d'avant.
    if !std::mem::replace(&mut e.champ_pret, true) {
        TextEditState::default().store(ui.ctx(), r.id);
        r.request_focus();
    }
}

/// Le choix, un bouton rond par option.
fn choix(ui: &mut Ui, s: &Simple, e: &mut EtatSimple) {
    let (Some(c), Some((_, v))) = (&s.choix, e.choix.as_mut()) else {
        return;
    };
    if !c.libelle.is_empty() {
        ui.label(&c.libelle);
    }
    for (k, nom) in &c.options {
        // Le rond est aligné sur le bord du champ (le dessin d'egui déborde de sa case à
        // gauche).
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            ui.radio_value(v, k.clone(), dessin::insecables(nom));
        });
    }
}

/// Les boutons, alignés à droite, puis la question de confirmation qui attend (en rouge).
fn boutons(ui: &mut Ui, p: &Palette, t: &Textes, s: &Simple, e: &mut EtatSimple) -> ClicBrut {
    if s.boutons.is_empty() {
        return None;
    }
    let mut clic = None;
    ui.add_space(6.0);
    let attente = e.confirmer.clone();
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), crate::mesures::BOUTON_HAUTEUR),
        egui::Layout::right_to_left(Align::Center),
        |ui| {
            // De droite à gauche : le dernier de la liste d'abord.
            for b in s.boutons.iter().rev() {
                let attend = attente.as_deref() == Some(b.cle.as_str());
                let (texte, g) = if attend {
                    (t.confirmer, Genre::Danger)
                } else {
                    (b.texte.as_str(), b.genre)
                };
                let dessiner = |ui: &mut Ui| dessin::bouton(ui, p, b.glyphe, texte, g);
                // Chaque bouton a son numéro, et « Confirmer » le sien : il ne prend pas le focus
                // de sa question, ni un bouton celui d'un autre, montré avant à la même place.
                let numero = (b.cle.as_str(), attend);
                // En rouge, il détruit ou il confirme : toujours sensible.
                let r = ui
                    .push_id(numero, |ui| {
                        if !b.actif {
                            ui.disable();
                        }
                        if b.sensible || g == Genre::Danger {
                            dessin::sensible(ui, dessiner)
                        } else {
                            dessiner(ui)
                        }
                    })
                    .inner;
                e.boutons_dessines.push((b.cle.clone(), r.rect));
                if r.clicked() {
                    clic = Some(BoutonClique {
                        cle: b.cle.clone(),
                        question: b.confirmer.clone(),
                    });
                }
            }
        },
    );
    if let Some(q) = &attente
        && let Some(b) = s.boutons.iter().find(|b| &b.cle == q)
    {
        texte_long(
            ui,
            RichText::new(dessin::insecables(&b.confirmer)).color(couleur(p.rouge)),
        );
    }
    clic
}

/// Entrée valide le bouton d'accent actif ; un bouton à confirmer demande un second clic (la
/// règle : `ic_coeur::gestes::simple::valider`).
fn valider(ui: &Ui, s: &Simple, e: &mut EtatSimple, clic: ClicBrut) -> Option<ClicSimple> {
    let entree = ui.input(|i| i.key_pressed(egui::Key::Enter));
    // Un bouton sensible est plus exigeant : ni touche tenue, ni focus posé à l'instant par un
    // autre programme, ni bouton qui vient de paraître.
    let sure = dessin::entree_valide(ui.ctx(), e.accent_montre_depuis(s, ui.input(|i| i.time)));
    let boutons = s.boutons.iter().map(|b| BoutonVu {
        cle: &b.cle,
        par_entree: b.genre == Genre::Accent && b.actif && (sure || !b.sensible),
        question: &b.confirmer,
    });
    let cle = regles::valider(&mut e.confirmer, clic, entree, boutons)?;
    Some(e.clic(cle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dessin::toutes_faites::essais::{cliquer, entree, palette, simple, une_image};
    use crate::textes::FRANCAIS;

    /// Un clic sur un bouton le rend avec le champ et le choix ; un bouton à confirmer
    /// demande un second clic ; Entrée valide le bouton d'accent.
    #[test]
    fn boutons_champ_choix_et_confirmation() {
        let ctx = egui::Context::default();
        let p = palette();
        let s = simple();
        let mut e = EtatSimple::default();
        let mut rendu = Vec::new();
        let mut f = |ui: &mut Ui| {
            if let Some(c) = dessiner_simple(ui, &p, &FRANCAIS, &s, &mut e) {
                rendu.push(c);
            }
        };
        une_image(&ctx, vec![], &mut f);
        drop(f);
        let place = |e: &EtatSimple, cle: &str| {
            e.boutons_dessines
                .iter()
                .find(|(c, _)| c == cle)
                .map(|(_, r)| r.center())
                .expect(cle)
        };
        let garder = place(&e, "garder");
        let effacer = place(&e, "effacer");
        assert!(effacer.x < garder.x, "dans l'ordre de la liste");
        let mut f = |ui: &mut Ui| {
            if let Some(c) = dessiner_simple(ui, &p, &FRANCAIS, &s, &mut e) {
                rendu.push(c);
            }
        };
        cliquer(&ctx, garder, &mut f);
        cliquer(&ctx, effacer, &mut f);
        drop(f);
        assert_eq!(e.confirmer.as_deref(), Some("effacer"));
        let mut f = |ui: &mut Ui| {
            if let Some(c) = dessiner_simple(ui, &p, &FRANCAIS, &s, &mut e) {
                rendu.push(c);
            }
        };
        cliquer(&ctx, effacer, &mut f);
        une_image(&ctx, vec![entree()], &mut f);
        drop(f);
        let attendu = |cle: &str| ClicSimple {
            cle: cle.into(),
            champ: Some("Lecture du matin".into()),
            choix: Some("b".into()),
        };
        assert_eq!(
            rendu,
            vec![attendu("garder"), attendu("effacer"), attendu("garder")]
        );
    }

    /// Une fenêtre fermée puis rouverte : son champ reprend le clavier, et Ctrl+Z n'y ramène rien
    /// de ce qu'on y avait tapé la première fois.
    #[test]
    fn un_champ_rouvert_a_tout_oublie() {
        let ctx = egui::Context::default();
        let (p, s) = (palette(), simple());
        let ouvrir = |geste: egui::Event| {
            // Fermée, personne ne dessine plus le champ.
            une_image(&ctx, vec![], |_| {});
            let mut e = EtatSimple::default();
            for mut gestes in [vec![], vec![geste]] {
                // Plus d'une seconde : egui retient alors le texte pour Ctrl+Z.
                for _ in 0..15 {
                    une_image(&ctx, std::mem::take(&mut gestes), |ui| {
                        dessiner_simple(ui, &p, &FRANCAIS, &s, &mut e);
                    });
                }
            }
            e.champ().expect("un champ").to_string()
        };
        assert!(ouvrir(egui::Event::Text("secret".into())).contains("secret"));
        let annuler = egui::Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
        };
        assert_eq!(ouvrir(annuler), "Lecture du matin");
        assert!(ouvrir(egui::Event::Text("encore".into())).contains("encore"));
    }

    /// Le même état sert quand la fenêtre se rouvre : son bouton d'accent sensible vient de paraître,
    /// et l'horloge d'egui a pu repartir de zéro. Entrée attend, puis compte.
    #[test]
    fn rouverte_un_accent_sensible_attend_de_nouveau() {
        let p = palette();
        let s = Simple {
            boutons: vec![BoutonSimple::new("installer", "Installer").accent().sensible()],
            ..Default::default()
        };
        let mut e = EtatSimple::default();
        for images_avant in [30, 0] {
            let ctx = egui::Context::default();
            (0..images_avant).for_each(|_| une_image(&ctx, vec![], |_| {}));
            e.fenetre_neuve();
            let mut rendus = 0;
            for rang in 0..20 {
                let gestes = if rang == 1 || rang == 10 {
                    let mut relachee = entree();
                    if let egui::Event::Key { pressed, .. } = &mut relachee {
                        *pressed = false;
                    }
                    vec![entree(), relachee]
                } else {
                    vec![]
                };
                une_image(&ctx, gestes, |ui| {
                    rendus += usize::from(dessiner_simple(ui, &p, &FRANCAIS, &s, &mut e).is_some());
                });
                assert_eq!(rendus, usize::from(rang >= 10), "image {rang}");
            }
        }
    }

    /// La hauteur suit le contenu, jusqu'au plafond.
    #[test]
    fn la_hauteur_suit_le_contenu() {
        let ctx = egui::Context::default();
        let p = palette();
        let hauteur = |s: &Simple| {
            let mut e = EtatSimple::default();
            for _ in 0..2 {
                une_image(&ctx, vec![], |ui| {
                    dessiner_simple(ui, &p, &FRANCAIS, s, &mut e);
                });
            }
            e.hauteur
        };
        let court = hauteur(&Simple {
            titre: "Un titre".into(),
            ..Default::default()
        });
        let moyen = hauteur(&simple());
        let long = hauteur(&Simple {
            detail: "Une ligne inventée.\n".repeat(200),
            ..Default::default()
        });
        assert!(court > 40.0 && court < moyen, "{court} / {moyen}");
        assert!(moyen < HAUTEUR_MAX);
        assert_eq!(long, HAUTEUR_MAX);
    }
}
