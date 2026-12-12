//! Où ouvrir le volet et le petit menu de l'icône, et où rouvrir les Paramètres. Comme les
//! menus de Windows 11 : collé à la barre des tâches, en face de l'icône, en entier sur son
//! écran. Le côté de la barre se déduit de la différence entre l'écran entier et sa zone de
//! travail. Du calcul pur, testé partout.
//!
//! Bloc D : ici depuis la bibliothèque (`interface_commune::place` le reprend). La place
//! retenue compte le temps avec l'instant reçu en paramètre ([`Horodatage`]).
//!
//! Deux sortes de rectangles, que le compilateur distingue ([`pixels`]) : des [`Limites`]
//! (gauche, haut, droite, bas : écran, zone de travail, icône) entrent, un [`Emplacement`]
//! (gauche, haut, largeur, hauteur : la place d'une fenêtre) sort. Les tableaux [`Rect`] et
//! [`Place`] restent la forme de l'API publique et de Windows.

use crate::gestes::Horodatage;

#[cfg(test)]
mod essais;
#[cfg(test)]
mod essais_bords;
pub mod pixels;
pub mod plan;
pub mod surface;

pub use pixels::{Emplacement, Limites};

/// Un rectangle en pixels, en tableau : gauche, haut, droite, bas (droite et bas exclus). La
/// forme de Windows et de l'API publique (`interface_commune::place::Rect`) ; le calcul prend
/// des [`Limites`] ([`Limites::du_rect`]).
pub type Rect = [i32; 4];

/// Une place de fenêtre, en tableau : gauche, haut, largeur, hauteur, en pixels. La forme de
/// l'API publique (`interface_commune::place::Place`) et des réglages ; le calcul rend un
/// [`Emplacement`] ([`Emplacement::en_place`]).
pub type Place = [i32; 4];

/// L'écart le plus grand (pixels) entre une fenêtre posée et la barre, l'icône ou les bords :
/// une marge plus grande y est ramenée.
pub(crate) const ECART_MAX: i32 = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cote {
    Bas,
    Haut,
    Gauche,
    Droite,
}

/// Le côté de la barre des tâches. Barre masquée (zone de travail = écran entier) : le bord
/// de l'écran le plus proche de l'icône.
pub(crate) fn cote_de_la_barre(icone: Limites, ecran: Limites, travail: Limites) -> Cote {
    if travail.bas < ecran.bas {
        return Cote::Bas;
    }
    if travail.haut > ecran.haut {
        return Cote::Haut;
    }
    if travail.gauche > ecran.gauche {
        return Cote::Gauche;
    }
    if travail.droite < ecran.droite {
        return Cote::Droite;
    }
    let cx = (i64::from(icone.gauche) + i64::from(icone.droite)) / 2;
    let cy = (i64::from(icone.haut) + i64::from(icone.bas)) / 2;
    let distances = [
        (i64::from(ecran.bas) - cy, Cote::Bas),
        (cy - i64::from(ecran.haut), Cote::Haut),
        (cx - i64::from(ecran.gauche), Cote::Gauche),
        (i64::from(ecran.droite) - cx, Cote::Droite),
    ];
    distances
        .iter()
        .min_by_key(|(d, _)| d.abs())
        .map_or(Cote::Bas, |(_, c)| *c)
}

/// Un nombre ramené aux entiers sur 32 bits : au-delà, le plus grand ou le plus petit.
fn vers_i32(v: i64) -> i32 {
    i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX })
}

/// Une fenêtre de taille connue à poser en entier dans une zone de travail, à une marge des
/// bords : le calcul commun à [`placer`], [`placer_au_point`], [`placer_contre_l_icone`] et
/// [`garder_visible`], sur 64 bits (rien ne déborde).
struct Pose {
    /// Le bord gauche de la zone de travail.
    gauche: i64,
    /// Son bord haut.
    haut: i64,
    /// Son bord droit, au moins un pixel à droite du gauche : sur une zone vide ou inversée,
    /// `clamp` planterait.
    droite: i64,
    /// Son bord bas, au moins un pixel sous le haut (même raison).
    bas: i64,
    /// La marge, de 0 à [`ECART_MAX`].
    marge: i64,
    /// La largeur, de 1 à celle de la zone moins les marges : une fenêtre trop grande est
    /// rapetissée.
    largeur: i64,
    /// La hauteur, de même.
    hauteur: i64,
}

impl Pose {
    fn new(travail: Limites, taille: [i32; 2], marge: i32) -> Pose {
        let (gauche, haut) = (i64::from(travail.gauche), i64::from(travail.haut));
        let droite = i64::from(travail.droite).max(gauche + 1);
        let bas = i64::from(travail.bas).max(haut + 1);
        let marge = i64::from(marge.clamp(0, ECART_MAX));
        Pose {
            gauche,
            haut,
            droite,
            bas,
            marge,
            largeur: i64::from(taille[0]).clamp(1, (droite - gauche - 2 * marge).max(1)),
            hauteur: i64::from(taille[1]).clamp(1, (bas - haut - 2 * marge).max(1)),
        }
    }

    /// Le bord gauche le plus à gauche permis : à la marge du bord de la zone.
    fn x_min(&self) -> i64 {
        self.gauche + self.marge
    }

    /// Le bord gauche le plus à droite permis : la fenêtre entière, à la marge du bord droit
    /// (jamais à gauche de [`Pose::x_min`]).
    fn x_max(&self) -> i64 {
        (self.droite - self.marge - self.largeur).max(self.x_min())
    }

    /// Le bord haut le plus haut permis.
    fn y_min(&self) -> i64 {
        self.haut + self.marge
    }

    /// Le bord haut le plus bas permis (jamais au-dessus de [`Pose::y_min`]).
    fn y_max(&self) -> i64 {
        (self.bas - self.marge - self.hauteur).max(self.y_min())
    }

    /// La fenêtre posée au coin (`x`, `y`), ramené entre ces bornes : en entier dans la zone.
    fn en(&self, x: i64, y: i64) -> Emplacement {
        Emplacement {
            gauche: vers_i32(x.clamp(self.x_min(), self.x_max())),
            haut: vers_i32(y.clamp(self.y_min(), self.y_max())),
            largeur: vers_i32(self.largeur),
            hauteur: vers_i32(self.hauteur),
        }
    }
}

/// La place d'une fenêtre de `taille` ouverte depuis `icone`, sur l'écran `ecran` dont la zone
/// de travail est `travail`, à `marge` pixels de la barre et des bords : collée à la barre, en
/// face de l'icône. Une fenêtre trop grande est rapetissée.
pub(crate) fn placer(
    icone: Limites,
    taille: [i32; 2],
    ecran: Limites,
    travail: Limites,
    marge: i32,
) -> Emplacement {
    let p = Pose::new(travail, taille, marge);
    let (gauche, droite) = (i64::from(icone.gauche), i64::from(icone.droite));
    let centre_x = gauche + (droite - gauche) / 2;
    let bas_icone = i64::from(icone.bas);
    // Collée à la barre : contre la borne de la zone de ce côté.
    let (x, y) = match cote_de_la_barre(icone, ecran, travail) {
        Cote::Bas => (centre_x - p.largeur / 2, p.y_max()),
        Cote::Haut => (centre_x - p.largeur / 2, p.y_min()),
        Cote::Gauche => (p.x_min(), bas_icone - p.hauteur),
        Cote::Droite => (p.x_max(), bas_icone - p.hauteur),
    };
    p.en(x, y)
}

/// La place du petit menu (clic droit), comme les menus de Windows : son coin touche le point
/// du clic (`point`), du côté opposé à la barre des tâches (au-dessus du clic quand la barre
/// est en bas), vers la droite s'il y a la place, sinon vers la gauche ; toujours en entier
/// dans la zone de travail, à `marge` pixels des bords. Le côté de la barre se déduit comme
/// pour `placer` (`icone`).
pub fn placer_au_point(
    point: [i32; 2],
    icone: Limites,
    taille: [i32; 2],
    ecran: Limites,
    travail: Limites,
    marge: i32,
) -> Emplacement {
    let p = Pose::new(travail, taille, marge);
    // Le point, ramené dans la zone de travail (le clic est sur la barre, hors de la zone).
    let px = i64::from(point[0]).clamp(p.gauche, p.droite);
    let py = i64::from(point[1]).clamp(p.haut, p.bas);
    let x = if px + p.largeur <= p.droite - p.marge {
        px
    } else {
        px - p.largeur
    };
    let y = match cote_de_la_barre(icone, ecran, travail) {
        Cote::Haut => py,
        Cote::Bas => py - p.hauteur,
        Cote::Gauche | Cote::Droite => {
            if py - p.hauteur >= p.y_min() {
                py - p.hauteur
            } else {
                py
            }
        }
    };
    p.en(x, y)
}

/// La place d'une fenêtre de `taille` ouverte **contre l'icône** `icone`, dans la zone de
/// travail `travail`, à `marge` pixels de l'icône et des bords : en face de l'icône, du côté
/// opposé à la barre des tâches (au-dessus quand elle est en bas, à droite quand elle est à
/// gauche…). Une icône dans la zone de travail (barre masquée, icônes cachées sous la flèche) :
/// au-dessus d'elle s'il y a la place, sinon dessous. Toujours en entier dans la zone ; une
/// fenêtre trop grande est rapetissée.
pub(crate) fn placer_contre_l_icone(
    icone: Limites,
    taille: [i32; 2],
    travail: Limites,
    marge: i32,
) -> Emplacement {
    let p = Pose::new(travail, taille, marge);
    let (m, largeur, hauteur) = (p.marge, p.largeur, p.hauteur);
    let [ig, ih, id, ib] = icone.en_rect().map(i64::from);
    let (cx, cy) = ((ig + id).div_euclid(2), (ih + ib).div_euclid(2));
    let (x, y) = if cy >= p.bas {
        // La barre en bas : au-dessus de l'icône, centré sur elle.
        (cx - largeur / 2, ih - m - hauteur)
    } else if cy < p.haut {
        // En haut : dessous.
        (cx - largeur / 2, ib + m)
    } else if cx < p.gauche {
        // À gauche : à sa droite, le bas au niveau du bas de l'icône.
        (id + m, ib - hauteur)
    } else if cx >= p.droite {
        // À droite : à sa gauche.
        (ig - m - largeur, ib - hauteur)
    } else if ih - m - hauteur >= p.y_min() {
        (cx - largeur / 2, ih - m - hauteur)
    } else {
        (cx - largeur / 2, ib + m)
    };
    p.en(x, y)
}

/// L'écart du volet avec la barre et les bords quand le logiciel n'en choisit pas (pixels,
/// quelle que soit l'échelle de l'écran : le comportement d'avant [`PlacementVolet`]).
pub(crate) const ECART_VOLET: i32 = 12;

/// Où et comment le volet se place (`Logiciel::placement_volet`). `Default` : comme les volets
/// de Windows 11, collé à la barre des tâches en face de l'icône, à `ECART_VOLET` pixels,
/// aussi haut que son contenu. Pour changer un seul point :
/// `PlacementVolet { hauteur_max: Some(600.0), ..Default::default() }`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlacementVolet {
    /// Contre l'icône (`placer_contre_l_icone`) plutôt que contre la barre (`placer`).
    pub contre_l_icone: bool,
    /// L'écart avec l'icône (ou la barre) et les bords, en points : converti en pixels réels à
    /// l'échelle de l'écran du volet. `None` : `ECART_VOLET` pixels.
    pub ecart: Option<f32>,
    /// La hauteur maximale du volet, en points. Au-delà, l'en-tête (titre, roue) et l'état
    /// restent en place et les briques défilent. Le volet ne dépasse jamais non plus la zone de travail de
    /// son écran. `None` : aussi haut que son contenu.
    pub hauteur_max: Option<f32>,
}

/// Des pixels par point utilisables (une échelle absurde vaut 1).
fn echelle_sure(ppp: f32) -> f32 {
    if ppp.is_finite() && ppp > 0.0 { ppp } else { 1.0 }
}

// Des fonctions libres : des méthodes se verraient dans l'API de la bibliothèque, à travers sa
// façade.
/// L'écart en pixels réels, à l'échelle `ppp` (pixels par point) de l'écran, au plus
/// [`ECART_MAX`].
fn ecart_px(placement: &PlacementVolet, ppp: f32) -> i32 {
    match placement.ecart {
        // `as` sature : un écart immense donne le plus grand entier, ramené à `ECART_MAX`.
        Some(e) if e.is_finite() => ((e.max(0.0) * echelle_sure(ppp)).round() as i32).min(ECART_MAX),
        _ => ECART_VOLET,
    }
}

/// La place du volet de `taille` (pixels), ouvert depuis `icone`, sur l'écran `ecran` dont la
/// zone de travail est `travail`, à l'échelle `ppp`.
pub fn placer_le_volet(
    placement: &PlacementVolet,
    icone: Limites,
    taille: [i32; 2],
    ecran: Limites,
    travail: Limites,
    ppp: f32,
) -> Emplacement {
    let m = ecart_px(placement, ppp);
    if placement.contre_l_icone {
        placer_contre_l_icone(icone, taille, travail, m)
    } else {
        placer(icone, taille, ecran, travail, m)
    }
}

/// La hauteur que le volet ne dépasse pas (points), sur un écran dont la zone de travail est
/// `travail` (pixels), à l'échelle `ppp` : la hauteur maximale voulue, bornée par la zone de
/// travail moins les écarts. `None` sans hauteur maximale.
pub fn hauteur_max_points(placement: &PlacementVolet, travail: Limites, ppp: f32) -> Option<f32> {
    let voulue = placement.hauteur_max.filter(|h| h.is_finite())?;
    let ppp = echelle_sure(ppp);
    let zone =
        (i64::from(travail.bas) - i64::from(travail.haut) - 2 * i64::from(ecart_px(placement, ppp))) as f32;
    Some(voulue.min(zone / ppp).max(1.0))
}

/// La place d'une fenêtre est retenue ce temps après son dernier mouvement (et à sa
/// fermeture) : un déplacement à la souris n'écrit pas les réglages à chaque pixel, et un arrêt
/// brutal du logiciel ne perd pas la dernière place.
pub(crate) const RETENIR_APRES: std::time::Duration = std::time::Duration::from_secs(1);

/// Ce qu'il faut faire de la place d'une fenêtre à cette image ([`SuiviDePlace`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retenue {
    /// Rien n'a bougé depuis la dernière place retenue.
    Rien,
    /// La fenêtre a bougé : revenir dans ce temps (une image de plus), la place n'est pas
    /// encore retenue.
    Attendre(std::time::Duration),
    /// Elle ne bouge plus depuis `RETENIR_APRES` : retenir sa place maintenant.
    Retenir,
}

/// Le suivi de la place d'une fenêtre ouverte, image par image, pour la retenir
/// `RETENIR_APRES` après son dernier mouvement. Du calcul pur, testé partout.
/// `T` : l'instant ([`Horodatage`]).
#[derive(Debug, Clone)]
pub struct SuiviDePlace<T> {
    vue: Option<Place>,
    bougee: Option<T>,
}

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for SuiviDePlace<T> {
    fn default() -> Self {
        SuiviDePlace {
            vue: None,
            bougee: None,
        }
    }
}

impl<T: Horodatage> SuiviDePlace<T> {
    /// La place de la fenêtre à cette image (`None` : inconnue, ou fenêtre pas encore montrée).
    /// La première place vue ne compte pas comme un mouvement.
    pub fn voir(&mut self, place: Option<Place>, maintenant: T) -> Retenue {
        if place.is_some() && place != self.vue {
            if self.vue.is_some() {
                self.bougee = Some(maintenant);
            }
            self.vue = place;
        }
        let Some(depuis) = self.bougee else {
            return Retenue::Rien;
        };
        let ecoule = maintenant.depuis_ou_zero(depuis);
        if ecoule >= RETENIR_APRES {
            self.bougee = None;
            Retenue::Retenir
        } else {
            Retenue::Attendre(RETENIR_APRES - ecoule)
        }
    }
}

/// La place des Paramètres à retenir d'une ouverture à l'autre ; `None` si elle n'a pas de
/// sens (fenêtre réduite : Windows la range très loin de l'écran ; taille minuscule).
pub fn place_valable(f: Place) -> Option<Place> {
    let [x, y, l, h] = f;
    if x <= -30_000 || y <= -30_000 || l < 200 || h < 150 {
        return None;
    }
    Some([
        x.clamp(-20_000, 60_000),
        y.clamp(-20_000, 60_000),
        l.min(20_000),
        h.min(20_000),
    ])
}

/// La place retenue, ramenée en entier dans la zone de travail `travail` de l'écran le plus
/// proche (l'écran a pu changer, ou être débranché, depuis la dernière fois) : la fenêtre
/// n'est jamais plus grande que la zone, ni plus petite que `minimum` (largeur, hauteur) si
/// la zone le permet.
pub fn garder_visible(place: Emplacement, travail: Limites, minimum: [i32; 2]) -> Emplacement {
    let taille = [place.largeur.max(minimum[0]), place.hauteur.max(minimum[1])];
    Pose::new(travail, taille, 0).en(i64::from(place.gauche), i64::from(place.haut))
}

/// Le centre d'un rectangle (gauche, haut, droite, bas), sans débordement, juste aussi avec
/// des coordonnées négatives (un écran au-dessus ou à gauche de l'écran principal).
pub fn centre_de(r: Rect) -> [i32; 2] {
    let c = |a: i32, b: i32| ((i64::from(a) + i64::from(b)).div_euclid(2)) as i32;
    [c(r[0], r[2]), c(r[1], r[3])]
}

/// L'écran (son rang dans `ecrans`, rectangles entiers en pixels) qui contient la plus
/// grande part de `r`, comme `MonitorFromRect` de Windows ; `None` si `r` ne touche aucun
/// écran.
pub fn ecran_de(r: Rect, ecrans: &[Rect]) -> Option<usize> {
    let aire = |e: &Rect| {
        let l = i64::from(r[2].min(e[2])) - i64::from(r[0].max(e[0]));
        let h = i64::from(r[3].min(e[3])) - i64::from(r[1].max(e[1]));
        // Chaque côté tient sur 32 bits : leur produit tient sur 64 bits sans signe.
        if l > 0 && h > 0 { l as u64 * h as u64 } else { 0 }
    };
    let (i, a) = ecrans
        .iter()
        .enumerate()
        .map(|(i, e)| (i, aire(e)))
        .max_by_key(|&(i, a)| (a, std::cmp::Reverse(i)))?;
    (a > 0).then_some(i)
}

/// Où poser la fenêtre quand Windows change son échelle (message `WM_DPICHANGED`), en
/// pixels : le déplacement `demande` (gauche, haut, largeur, hauteur) que winit fait en
/// réponse est remplacé par le rectangle `suggere` (gauche, haut, droite, bas) que Windows
/// joint au message. Les drapeaux du déplacement sont respectés : `sans_place` (`SWP_NOMOVE`)
/// garde la place demandée, `sans_taille` (`SWP_NOSIZE`) la taille demandée.
///
/// Pourquoi : Windows annonce l'échelle de l'écran **vers lequel** la fenêtre part, et pose
/// `suggere` sur cet écran, le curseur à la même place relative. winit 0.30 calcule son propre
/// rectangle, puis le « repousse » tant qu'il n'est pas sur l'écran que donne
/// `MonitorFromWindow` ; or, pendant un glissement, celui-ci répond l'écran que la fenêtre
/// **quitte** (elle y est encore surtout). La fenêtre revient donc sur l'ancien écran avec la
/// nouvelle échelle, Windows rechange l'échelle, et ainsi de suite : elle saute d'un écran à
/// l'autre. Correctif repris de winit (#4341, pour Windows 11 ; pas encore dans la 0.30).
pub fn place_au_changement_d_echelle(
    demande: Place,
    sans_place: bool,
    sans_taille: bool,
    suggere: Rect,
) -> Place {
    let largeur = i64::from(suggere[2]) - i64::from(suggere[0]);
    let hauteur = i64::from(suggere[3]) - i64::from(suggere[1]);
    if largeur < 1 || hauteur < 1 {
        // Un rectangle vide : rien de sûr à poser, winit garde la main.
        return demande;
    }
    let [x, y] = if sans_place {
        [demande[0], demande[1]]
    } else {
        [suggere[0], suggere[1]]
    };
    let [l, h] = if sans_taille {
        [demande[2], demande[3]]
    } else {
        [vers_i32(largeur), vers_i32(hauteur)]
    };
    [x, y, l, h]
}

/// Le coin (gauche, haut) d'une fenêtre de `taille` (pixels) centrée dans la zone de
/// travail ; une fenêtre plus grande que la zone part de son coin.
pub fn centrer(taille: [i32; 2], travail: Rect) -> [i32; 2] {
    let z = travail.map(i64::from);
    let t = taille.map(i64::from);
    let x = (z[0] + (z[2] - z[0] - t[0]) / 2).max(z[0]);
    let y = (z[1] + (z[3] - z[1] - t[1]) / 2).max(z[1]);
    [vers_i32(x), vers_i32(y)]
}

/// Le vide gardé entre une fenêtre posée loin d'un point ([`loin_de`]) et ce point (pixels).
pub const MARGE_LOIN: i32 = 24;

/// Le coin (gauche, haut) d'une fenêtre de `taille` (pixels) posée **loin de `point`** : centrée
/// dans la zone de travail comme [`centrer`] ; si le point tombe dedans (à [`MARGE_LOIN`] près),
/// décalée juste au-dessus du point, sinon juste en dessous, sinon à sa gauche, sinon à sa
/// droite : la première de ces places qui tient en entier dans la zone. Si aucune ne tient, la
/// première qui, ramenée dans la zone, ne couvre toujours pas le point ; sinon, le dessus
/// ramené dans la zone. La taille n'est pas figée : à recalculer quand elle change.
pub fn loin_de(taille: [i32; 2], travail: Rect, point: [i32; 2]) -> [i32; 2] {
    let [l, h] = taille.map(|v| i64::from(v.max(1)));
    let z = travail.map(i64::from);
    let [px, py] = point.map(i64::from);
    let m = i64::from(MARGE_LOIN);
    let couvre = |c: [i64; 2]| c[0] - m <= px && px < c[0] + l + m && c[1] - m <= py && py < c[1] + h + m;
    let tient = |c: [i64; 2]| c[0] >= z[0] && c[1] >= z[1] && c[0] + l <= z[2] && c[1] + h <= z[3];
    let ramener = |c: [i64; 2]| [c[0].min(z[2] - l).max(z[0]), c[1].min(z[3] - h).max(z[1])];
    let centre = centrer(taille, travail).map(i64::from);
    if !couvre(centre) {
        return centre.map(vers_i32);
    }
    let candidats = [
        [centre[0], py - m - h],
        [centre[0], py + m + 1],
        [px - m - l, centre[1]],
        [px + m + 1, centre[1]],
    ];
    let choisi = candidats
        .iter()
        .copied()
        // Une place candidate ne couvre jamais le point : elle est à `MARGE_LOIN` de lui.
        .find(|c| tient(*c))
        .or_else(|| candidats.iter().map(|c| ramener(*c)).find(|c| !couvre(*c)))
        .unwrap_or_else(|| ramener(candidats[0]));
    choisi.map(vers_i32)
}
