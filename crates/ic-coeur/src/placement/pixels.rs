//! Les deux façons d'écrire un rectangle en pixels, en deux types que le compilateur distingue
//! (audit A12-24) : [`Limites`] (gauche, haut, droite, bas : un écran, une zone de travail, une
//! icône) et [`Emplacement`] (gauche, haut, largeur, hauteur : la place d'une fenêtre). Le
//! placement les prend et les rend ; l'API publique et Windows gardent leurs tableaux
//! ([`Rect`], [`Place`]), changés par les conversions nommées ci-dessous.

use super::{Place, Rect};

/// Un rectangle par ses limites, en pixels : droite et bas exclus. Un écran, sa zone de travail,
/// une icône.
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

// Des méthodes, ici permises : ces types ne passent pas la façade (le cœur n'est pas vu des
// logiciels, `lib.rs`).
impl Limites {
    /// Depuis le tableau de Windows et de l'API publique ([`Rect`] : gauche, haut, droite, bas).
    pub const fn du_rect(r: Rect) -> Limites {
        let [gauche, haut, droite, bas] = r;
        Limites {
            gauche,
            haut,
            droite,
            bas,
        }
    }

    /// Le tableau de Windows et de l'API publique ([`Rect`]).
    pub const fn en_rect(self) -> Rect {
        [self.gauche, self.haut, self.droite, self.bas]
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
    /// Depuis le tableau de l'API publique et des réglages ([`Place`] : gauche, haut, largeur,
    /// hauteur).
    pub const fn de_la_place(p: Place) -> Emplacement {
        let [gauche, haut, largeur, hauteur] = p;
        Emplacement {
            gauche,
            haut,
            largeur,
            hauteur,
        }
    }

    /// Le tableau de l'API publique et des réglages ([`Place`]).
    pub const fn en_place(self) -> Place {
        [self.gauche, self.haut, self.largeur, self.hauteur]
    }

    /// Le coin haut gauche (gauche, haut).
    pub const fn coin(self) -> [i32; 2] {
        [self.gauche, self.haut]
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
    /// ajoutent la taille au coin, sans déborder.
    #[test]
    fn conversions() {
        let r = [-1920, 0, -920, 500];
        assert_eq!(Limites::du_rect(r).en_rect(), r);
        assert_eq!(Limites::du_rect(r).droite, -920);
        let p = [533, -1200, 950, 670];
        let e = Emplacement::de_la_place(p);
        assert_eq!(e.en_place(), p);
        assert_eq!(e.coin(), [533, -1200]);
        assert_eq!(e.limites().en_rect(), [533, -1200, 1483, -530]);
        let bout = Emplacement::de_la_place([i32::MAX, i32::MIN, 10, -10]);
        assert_eq!(bout.limites().en_rect(), [i32::MAX, i32::MIN, i32::MAX, i32::MIN]);
    }
}
