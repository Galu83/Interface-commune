//! Les deux façons d'écrire un rectangle en pixels, en deux types que le compilateur distingue :
//! [`Limites`] (gauche, haut, droite, bas : un écran, une zone de travail, une icône, une
//! fenêtre posée) et [`Emplacement`] (gauche, haut, largeur, hauteur : la place d'une fenêtre).
//! Tout le placement les prend et les rend ; seuls Windows et l'API publique de la bibliothèque
//! gardent des tableaux `[i32; 4]` (`interface_commune::place::Rect` et `Place`), changés aux
//! bords par les conversions nommées ci-dessous.

/// Un rectangle par ses limites, en pixels : droite et bas exclus. Un écran, sa zone de travail,
/// une icône, une fenêtre posée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limites {
    /// Le bord gauche (inclus).
    pub gauche: i32,
    /// Le bord haut (inclus).
    pub haut: i32,
    /// Le bord droit (exclu).
    pub droite: i32,
    /// Le bord bas (exclu).
    pub bas: i32,
}

/// L'aire d'un rectangle de cette largeur et de cette hauteur ; 0 s'il n'a pas de surface.
/// **La seule copie de la règle** « un rectangle a une surface si sa largeur et sa hauteur sont
/// toutes deux positives », pour les deux types. Chaque côté tient sur 32 bits sans signe : leur
/// produit tient sur 64 bits.
const fn aire(largeur: i64, hauteur: i64) -> u64 {
    if largeur > 0 && hauteur > 0 {
        largeur as u64 * hauteur as u64
    } else {
        0
    }
}

/// Le milieu de deux bords, arrondi vers le bas (aussi pour des coordonnées négatives), sans
/// débordement : **la seule façon** de calculer un centre dans le placement.
const fn milieu(a: i32, b: i32) -> i32 {
    // La moyenne de deux entiers sur 32 bits tient sur 32 bits.
    (a as i64 + b as i64).div_euclid(2) as i32
}

/// Un nombre ramené aux entiers sur 32 bits : au-delà, le plus grand ou le plus petit.
pub(crate) const fn sature(v: i64) -> i32 {
    if v > i32::MAX as i64 {
        i32::MAX
    } else if v < i32::MIN as i64 {
        i32::MIN
    } else {
        v as i32
    }
}

// Des méthodes, ici permises : ces types ne passent pas la façade (le cœur n'est pas vu des
// logiciels, `lib.rs`).
impl Limites {
    /// Depuis le tableau de Windows (`RECT`) et de l'API publique : gauche, haut, droite, bas.
    pub const fn du_rect(r: [i32; 4]) -> Limites {
        let [gauche, haut, droite, bas] = r;
        Limites {
            gauche,
            haut,
            droite,
            bas,
        }
    }

    /// Le tableau de Windows (`RECT`) et de l'API publique : gauche, haut, droite, bas.
    pub const fn en_rect(self) -> [i32; 4] {
        [self.gauche, self.haut, self.droite, self.bas]
    }

    /// La largeur (droite − gauche), sur 64 bits : jamais de débordement, négative si le
    /// rectangle est inversé.
    pub const fn largeur(self) -> i64 {
        self.droite as i64 - self.gauche as i64
    }

    /// La hauteur (bas − haut), sur 64 bits.
    pub const fn hauteur(self) -> i64 {
        self.bas as i64 - self.haut as i64
    }

    /// L'aire, en pixels ; 0 sans surface (vide ou inversé).
    pub const fn aire(self) -> u64 {
        aire(self.largeur(), self.hauteur())
    }

    /// Le centre (x, y), arrondi vers le bas, juste aussi avec des coordonnées négatives (un
    /// écran au-dessus ou à gauche de l'écran principal).
    pub const fn centre(self) -> [i32; 2] {
        [milieu(self.gauche, self.droite), milieu(self.haut, self.bas)]
    }

    /// La partie commune aux deux rectangles ; sans surface s'ils ne se touchent pas.
    pub fn intersection(self, autre: Limites) -> Limites {
        Limites {
            gauche: self.gauche.max(autre.gauche),
            haut: self.haut.max(autre.haut),
            droite: self.droite.min(autre.droite),
            bas: self.bas.min(autre.bas),
        }
    }

    /// Le point est-il dedans ? Le bord gauche et le bord haut le sont, le bord droit et le
    /// bord bas non (comme Windows).
    pub const fn contient(self, point: [i32; 2]) -> bool {
        let [x, y] = point;
        self.gauche <= x && x < self.droite && self.haut <= y && y < self.bas
    }

    /// La même place écrite en coin et taille (au-delà des entiers sur 32 bits : la plus grande
    /// taille, ou la plus petite).
    pub const fn emplacement(self) -> Emplacement {
        Emplacement {
            gauche: self.gauche,
            haut: self.haut,
            largeur: sature(self.largeur()),
            hauteur: sature(self.hauteur()),
        }
    }
}

/// La place d'une fenêtre, en pixels : son coin haut gauche et sa taille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Emplacement {
    /// Le bord gauche.
    pub gauche: i32,
    /// Le bord haut.
    pub haut: i32,
    /// La largeur.
    pub largeur: i32,
    /// La hauteur.
    pub hauteur: i32,
}

impl Emplacement {
    /// Depuis le tableau de l'API publique et des réglages : gauche, haut, largeur, hauteur.
    pub const fn de_la_place(p: [i32; 4]) -> Emplacement {
        let [gauche, haut, largeur, hauteur] = p;
        Emplacement {
            gauche,
            haut,
            largeur,
            hauteur,
        }
    }

    /// Le tableau de l'API publique et des réglages : gauche, haut, largeur, hauteur.
    pub const fn en_place(self) -> [i32; 4] {
        [self.gauche, self.haut, self.largeur, self.hauteur]
    }

    /// Le coin haut gauche (gauche, haut).
    pub const fn coin(self) -> [i32; 2] {
        [self.gauche, self.haut]
    }

    /// La taille (largeur, hauteur).
    pub const fn taille(self) -> [i32; 2] {
        [self.largeur, self.hauteur]
    }

    /// A-t-elle une surface (largeur et hauteur positives) ? La règle d'[`Limites::aire`].
    pub const fn a_une_surface(self) -> bool {
        aire(self.largeur as i64, self.hauteur as i64) > 0
    }

    /// Les limites de la fenêtre posée là : droite = gauche + largeur, bas = haut + hauteur
    /// (au-delà des entiers sur 32 bits : le plus grand ou le plus petit).
    pub const fn limites(self) -> Limites {
        Limites {
            gauche: self.gauche,
            haut: self.haut,
            droite: self.gauche.saturating_add(self.largeur),
            bas: self.haut.saturating_add(self.hauteur),
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les conversions vont et reviennent sans rien changer ; les limites d'un emplacement
    /// ajoutent la taille au coin, sans déborder, et inversement.
    #[test]
    fn conversions() {
        let r = [-1920, 0, -920, 500];
        assert_eq!(Limites::du_rect(r).en_rect(), r);
        assert_eq!(Limites::du_rect(r).droite, -920);
        let p = [533, -1200, 950, 670];
        let e = Emplacement::de_la_place(p);
        assert_eq!(e.en_place(), p);
        assert_eq!(e.coin(), [533, -1200]);
        assert_eq!(e.taille(), [950, 670]);
        assert_eq!(e.limites().en_rect(), [533, -1200, 1483, -530]);
        assert_eq!(e.limites().emplacement(), e);
        let bout = Emplacement::de_la_place([i32::MAX, i32::MIN, 10, -10]);
        assert_eq!(bout.limites().en_rect(), [i32::MAX, i32::MIN, i32::MAX, i32::MIN]);
        // Des limites trop écartées pour une taille sur 32 bits : la plus grande, ou la plus
        // petite si elles sont inversées.
        let large = Limites::du_rect([i32::MIN, 0, i32::MAX, 10]);
        assert_eq!(large.largeur(), i64::from(u32::MAX));
        assert_eq!(large.emplacement().en_place(), [i32::MIN, 0, i32::MAX, 10]);
        let inverse = Limites::du_rect([i32::MAX, 0, i32::MIN, 10]);
        assert_eq!(inverse.emplacement().largeur, i32::MIN);
        assert_eq!(sature(i64::from(i32::MAX)), i32::MAX);
        assert_eq!(sature(i64::from(i32::MIN)), i32::MIN);
        assert_eq!(sature(-7), -7);
    }

    /// Une seule règle de surface pour les deux types : largeur et hauteur positives.
    #[test]
    fn surface_et_aire() {
        assert_eq!(Limites::du_rect([0, 0, 40, 25]).aire(), 1000);
        assert_eq!(Limites::du_rect([5, 5, 6, 6]).aire(), 1);
        for vide in [[0, 0, 0, 10], [0, 0, 10, 0], [10, 0, 0, 10], [0, 10, 10, 0]] {
            assert_eq!(Limites::du_rect(vide).aire(), 0, "{vide:?}");
        }
        let tout = Limites::du_rect([i32::MIN, i32::MIN, i32::MAX, i32::MAX]);
        assert_eq!(tout.aire(), u64::from(u32::MAX) * u64::from(u32::MAX));
        assert!(Emplacement::de_la_place([-5, -9, 1, 1]).a_une_surface());
        for sans in [[0, 0, 0, 1], [0, 0, 1, 0], [0, 0, -1, 5], [0, 0, 5, i32::MIN]] {
            assert!(!Emplacement::de_la_place(sans).a_une_surface(), "{sans:?}");
        }
    }

    /// Le centre, l'intersection et le point dedans, sur des coordonnées négatives et aux bouts
    /// des entiers.
    #[test]
    fn centre_intersection_et_point() {
        assert_eq!(Limites::du_rect([533, -498, 1483, 172]).centre(), [1008, -163]);
        assert_eq!(
            Limites::du_rect([-321, -1441, -320, -1440]).centre(),
            [-321, -1441]
        );
        assert_eq!(Limites::du_rect([-3, -3, 0, 0]).centre(), [-2, -2]);
        let tout = Limites::du_rect([i32::MIN, i32::MIN, i32::MAX, i32::MAX]);
        assert_eq!(tout.centre(), [-1, -1]);
        let a = Limites::du_rect([0, 0, 40, 40]);
        let b = Limites::du_rect([30, -10, 100, 35]);
        assert_eq!(a.intersection(b).en_rect(), [30, 0, 40, 35]);
        assert_eq!(b.intersection(a), a.intersection(b));
        assert_eq!(a.intersection(Limites::du_rect([50, 50, 60, 60])).aire(), 0);
        assert!(a.contient([0, 0]) && a.contient([39, 39]));
        assert!(!a.contient([40, 0]) && !a.contient([0, 40]) && !a.contient([-1, 5]));
        assert!(!a.contient([5, -1]));
    }
}
