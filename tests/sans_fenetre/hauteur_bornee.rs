//! La hauteur du volet, bornée ou non : les briques qui défilent, le pied fixe, la fenêtre qui
//! suit son contenu.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use interface_commune::surface;
use interface_commune::theme::Surface;
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Palette, Reglages, Valeur, apparence, polices,
};

use crate::commun::{identite, image};

/// Un logiciel aux nombreux appareils, dont les images sont des textures chargées dans le
/// contexte egui du volet (comme celles d'un logiciel de batteries).
struct Appareils {
    identite: Identite,
    appels: std::sync::atomic::AtomicUsize,
    texture: Mutex<Option<egui::TextureHandle>>,
    /// Le nombre d'appareils montrés (il peut changer entre deux images).
    nombre: std::sync::atomic::AtomicUsize,
    /// Un pied fixe (« Rechercher les appareils ») sous la liste.
    pied: AtomicBool,
}

impl Appareils {
    fn avec(nombre: usize) -> Self {
        Appareils {
            identite: identite(),
            appels: Default::default(),
            texture: Mutex::default(),
            nombre: nombre.into(),
            pied: AtomicBool::new(false),
        }
    }
}

impl Reglages for Appareils {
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

impl Logiciel for Appareils {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Démo".into(),
            ligne: "30 appareils connectés".into(),
            detail: None,
        }
    }

    fn briques_avec_contexte(&self, ctx: &egui::Context) -> Vec<interface_commune::briques::Brique> {
        use interface_commune::briques::{Brique, ImageAppareil, PlusAppareil};
        self.appels.fetch_add(1, Ordering::AcqRel);
        let mut t = self.texture.lock().expect("verrou");
        let texture = t
            .get_or_insert_with(|| {
                ctx.load_texture(
                    "appareil",
                    egui::ColorImage::new([16, 16], vec![egui::Color32::WHITE; 256]),
                    egui::TextureOptions::LINEAR,
                )
            })
            .id();
        (0..self.nombre.load(Ordering::Acquire))
            .map(|i| Brique::Appareil {
                cle: None,
                glyphe: '\u{E7F4}',
                nom: format!("Appareil {i}"),
                pourcentage: Some(0.5),
                sous_ligne: Some("Vu à l'instant".into()),
                plus: PlusAppareil {
                    image: Some(ImageAppareil {
                        texture,
                        cote: 16.0,
                        fond: None,
                    }),
                    ..Default::default()
                },
            })
            .collect()
    }

    fn briques_du_pied(&self) -> Vec<interface_commune::briques::Brique> {
        if self.pied.load(Ordering::Acquire) {
            vec![interface_commune::briques::Brique::Action {
                cle: "rechercher".into(),
                glyphe: '\u{E72C}',
                texte: PIED.into(),
            }]
        } else {
            Vec::new()
        }
    }

    fn quitter(&self) {}

    fn noter(&self, _: String) {}
}

/// Le texte du pied fixe des essais.
const PIED: &str = "Rechercher les appareils";

/// Le volet reçoit le contexte egui pour ses briques (une fois par image) ; sans hauteur
/// maximale il est aussi haut que son contenu (comme avant) ; avec, il ne la dépasse pas et
/// garde en haut le titre, sa version et la roue dentée, les briques défilant dessous.
#[test]
fn volet_borne_et_briques_avec_contexte() {
    let l = Appareils::avec(30);
    let mut libre = egui::Vec2::ZERO;
    image(egui::vec2(800.0, 4000.0), 1.0, |ui, p| {
        libre = surface::dessiner(ui, p, Surface::Volet, &l).1;
    });
    assert_eq!(l.appels.load(Ordering::Acquire), 3, "une fois par image");
    assert!(
        l.texture.lock().expect("verrou").is_some(),
        "texture chargée dans le contexte"
    );
    assert!(libre.y > 1000.0, "30 appareils : {libre:?}");
    for max in [400.0, 600.0] {
        let mut borne = egui::Vec2::ZERO;
        let textes = image(egui::vec2(800.0, 4000.0), 1.5, |ui, p| {
            borne = surface::dessiner_borne(ui, p, Surface::Volet, &l, Some(max)).1;
        });
        assert!(borne.y <= max, "{max} : {borne:?}");
        assert!(borne.y >= max - 60.0, "la place est remplie : {borne:?}");
        assert_eq!(borne.x, libre.x, "même largeur");
        if polices::polices().is_ok() {
            let (_, version) = textes
                .iter()
                .find(|(t, _)| t == "1.2.3")
                .expect("la version reste en haut, avec le titre");
            assert!(version.max.y <= borne.y, "{version:?} {borne:?}");
            let haut = textes
                .iter()
                .filter(|(t, _)| t.starts_with("Appareil "))
                .map(|(_, r)| r.min.y)
                .fold(f32::MAX, f32::min);
            assert!(haut < max, "les premiers appareils sont visibles");
        }
    }
    // Une hauteur qui suffit : rien ne change.
    let mut large = egui::Vec2::ZERO;
    image(egui::vec2(800.0, 4000.0), 1.0, |ui, p| {
        large = surface::dessiner_borne(ui, p, Surface::Volet, &l, Some(libre.y + 100.0)).1;
    });
    assert!((large.y - libre.y).abs() <= 1.0, "{large:?} {libre:?}");
    // Le petit menu n'est jamais borné.
    let mut menu = egui::Vec2::ZERO;
    image(egui::vec2(800.0, 4000.0), 1.0, |ui, p| {
        menu = surface::dessiner_borne(ui, p, Surface::Menu, &l, Some(10.0)).1;
    });
    assert!(menu.y > 10.0);
}

/// Une fenêtre qui suit la taille mesurée, comme celle du volet : à chaque image elle a la
/// taille rendue à l'image d'avant. Rend la taille voulue après `images` images.
fn fenetre_qui_suit(
    ctx: &egui::Context,
    p: &Palette,
    depart: egui::Vec2,
    images: usize,
    dessin: impl FnMut(&mut egui::Ui, &Palette) -> egui::Vec2,
) -> egui::Vec2 {
    fenetre_qui_suit_et_formes(ctx, p, depart, images, dessin).0
}

/// Comme [`fenetre_qui_suit`], avec aussi les formes de la dernière image.
fn fenetre_qui_suit_et_formes(
    ctx: &egui::Context,
    p: &Palette,
    depart: egui::Vec2,
    images: usize,
    mut dessin: impl FnMut(&mut egui::Ui, &Palette) -> egui::Vec2,
) -> (egui::Vec2, Vec<egui::epaint::ClippedShape>) {
    let mut fenetre = depart;
    let mut voulue = depart;
    let mut formes = Vec::new();
    for _ in 0..images {
        let mut entree = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, fenetre)),
            ..Default::default()
        };
        entree
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(1.0);
        let mut s = ctx.run_ui(entree, |ui| voulue = dessin(ui, p));
        s.textures_delta.clear();
        formes = s.shapes;
        fenetre = voulue;
    }
    (voulue, formes)
}

/// Les textes (avec leur place) et les rectangles dessinés (place, remplissage) d'une image.
fn textes_et_rects(formes: &[egui::epaint::ClippedShape]) -> (Vec<(String, egui::Rect)>, Vec<egui::Rect>) {
    fn parcourir(s: &egui::Shape, textes: &mut Vec<(String, egui::Rect)>, rects: &mut Vec<egui::Rect>) {
        if let egui::Shape::Vec(v) = s {
            v.iter().for_each(|s| parcourir(s, textes, rects));
        } else if let egui::Shape::Text(t) = s {
            textes.push((
                t.galley.text().to_string(),
                egui::Rect::from_min_size(t.pos, t.galley.size()),
            ));
        } else if let egui::Shape::Rect(r) = s
            && r.fill.a() > 0
        {
            rects.push(r.rect);
        }
    }
    let (mut textes, mut rects) = (Vec::new(), Vec::new());
    for c in formes {
        parcourir(&c.shape, &mut textes, &mut rects);
    }
    (textes, rects)
}

/// Une barre de défilement : un rectangle étroit et haut, collé au bord droit du volet.
fn barres(rects: &[egui::Rect], largeur: f32) -> usize {
    rects
        .iter()
        .filter(|r| r.width() <= 12.0 && r.height() >= 20.0 && r.max.x >= largeur - 14.0)
        .count()
}

/// Le pied du volet (« Rechercher les appareils ») reste fixe, visible, en bas : seule la
/// liste défile, avec une barre visible quand elle dépasse ; la fenêtre regrandit jusqu'à la
/// hauteur maximale et le pied suit la liste quand elle est courte.
#[test]
fn volet_borne_pied_fixe_et_barre_visible() {
    if polices::polices().is_err() {
        return;
    }
    let l = Appareils::avec(2);
    l.pied.store(true, Ordering::Release);
    let ctx = egui::Context::default();
    ctx.set_fonts(polices::polices_ou_vides());
    let a = apparence::Apparence::de(Default::default(), Some(false));
    a.appliquer(&ctx);
    let p = a.palette.clone();
    let mesure = |depart: egui::Vec2| {
        let (t, formes) = fenetre_qui_suit_et_formes(&ctx, &p, depart, 8, |ui, p| {
            surface::dessiner_borne(ui, p, Surface::Volet, &l, Some(600.0)).1
        });
        let (textes, rects) = textes_et_rects(&formes);
        let pied = textes
            .iter()
            .find(|(t, _)| t == PIED)
            .map(|(_, r)| *r)
            .expect("le pied est dessiné");
        let dernier = textes
            .iter()
            .filter(|(t, _)| t.starts_with("Appareil "))
            .map(|(_, r)| r.max.y)
            .fold(0.0, f32::max);
        (t, pied, dernier, barres(&rects, t.x))
    };
    // Deux appareils : le pied suit la liste, pas de barre.
    let (petit, pied, dernier, barre) = mesure(egui::vec2(400.0, 800.0));
    assert!(
        pied.min.y > dernier && pied.max.y <= petit.y,
        "{pied:?} {dernier} {petit:?}"
    );
    assert_eq!(barre, 0, "pas de barre quand tout tient {petit:?} {pied:?}");
    // Six appareils (la fenêtre regrandit), puis huit : le pied reste visible dans la fenêtre.
    l.nombre.store(6, Ordering::Release);
    let (six, pied6, dernier6, barre6) = mesure(petit);
    assert!(six.y > petit.y + 100.0 && six.y <= 600.0, "{petit:?} {six:?}");
    assert!(
        pied6.min.y > dernier6 && pied6.max.y <= six.y,
        "{pied6:?} {six:?}"
    );
    assert_eq!(barre6, 0);
    // Trente appareils : la fenêtre est à la borne, le pied est fixe tout en bas, la barre se voit.
    l.nombre.store(30, Ordering::Release);
    let (plein, pied30, _, barre30) = mesure(six);
    assert!(plein.y <= 600.0 && plein.y >= 600.0 - 60.0, "{plein:?}");
    assert!(
        pied30.max.y <= plein.y && pied30.max.y >= plein.y - 30.0,
        "{pied30:?} {plein:?}"
    );
    assert!(barre30 >= 1, "la barre de défilement doit se voir ({barre30})");
    // Huit appareils, comme sur le portable : même chose, jamais coupé.
    l.nombre.store(8, Ordering::Release);
    let (huit, pied8, _, _) = mesure(plein);
    assert!(huit.y <= 600.0 && pied8.max.y <= huit.y, "{pied8:?} {huit:?}");
    // Sans pied, rien ne change : plus de texte du pied.
    l.pied.store(false, Ordering::Release);
    let (sans, formes) = fenetre_qui_suit_et_formes(&ctx, &p, huit, 8, |ui, p| {
        surface::dessiner_borne(ui, p, Surface::Volet, &l, Some(600.0)).1
    });
    assert!(!textes_et_rects(&formes).0.iter().any(|(t, _)| t == PIED));
    assert!(sans.y >= huit.y - 60.0 - 1.0);
}

/// Le contenu grandit après l'ouverture (des appareils déconnectés apparaissent) : la fenêtre,
/// qui avait la taille du petit contenu, doit grandir avec lui, jusqu'à la hauteur maximale
/// (elle ne reste pas bloquée à sa taille d'avant, avec une barre de défilement), et rapetisser
/// quand le contenu rapetisse. Le petit menu et le volet sans borne font de même.
#[test]
fn volet_borne_grandit_avec_son_contenu() {
    let l = Appareils::avec(2);
    let ctx = egui::Context::default();
    ctx.set_fonts(polices::polices_ou_vides());
    let a = apparence::Apparence::de(Default::default(), Some(false));
    a.appliquer(&ctx);
    let p = a.palette.clone();
    let mesure = |max: Option<f32>, depart: egui::Vec2| {
        fenetre_qui_suit(&ctx, &p, depart, 6, |ui, p| {
            surface::dessiner_borne(ui, p, Surface::Volet, &l, max).1
        })
    };
    // Deux appareils : le volet tient largement sous la borne.
    let petit = mesure(Some(600.0), egui::vec2(400.0, 800.0));
    assert!(petit.y < 300.0, "{petit:?}");
    // Six appareils (toujours sous la borne) : la fenêtre grandit avec le contenu.
    l.nombre.store(6, Ordering::Release);
    let grand = mesure(Some(600.0), petit);
    let libre = mesure(None, egui::vec2(petit.x, 4000.0));
    assert!(
        grand.y > petit.y + 100.0,
        "n'a pas grandi : {petit:?} -> {grand:?}"
    );
    assert!(
        grand.y <= 600.0 && (grand.y - libre.y).abs() <= 1.0,
        "doit valoir le contenu {libre:?} : {grand:?}"
    );
    // Trente appareils : elle grandit jusqu'à la borne, et pas au-delà.
    l.nombre.store(30, Ordering::Release);
    let plein = mesure(Some(600.0), grand);
    assert!(plein.y <= 600.0 && plein.y >= 600.0 - 60.0, "{plein:?}");
    // Le contenu rapetisse : la fenêtre aussi.
    l.nombre.store(2, Ordering::Release);
    let retour = mesure(Some(600.0), plein);
    assert!((retour.y - petit.y).abs() <= 1.0, "{petit:?} {retour:?}");
    // Sans borne et petit menu : la fenêtre grandit aussi (le contenu déborde, il est mesuré).
    l.nombre.store(6, Ordering::Release);
    let sans = mesure(None, petit);
    assert!((sans.y - libre.y).abs() <= 1.0, "{sans:?} {libre:?}");
    let menu = fenetre_qui_suit(&ctx, &p, egui::vec2(200.0, 40.0), 6, |ui, p| {
        surface::dessiner_borne(ui, p, Surface::Menu, &l, Some(10.0)).1
    });
    assert!(menu.y > 100.0, "{menu:?}");
}
