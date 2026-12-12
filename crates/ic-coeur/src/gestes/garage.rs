//! Les fenêtres fermées, gardées cachées pour l'ouverture suivante (C-131). Ici, ce qui se
//! décide : laquelle garder, laquelle reprendre, laquelle détruire. Les cacher, les montrer, les
//! dessiner : `interface_commune::autres_fenetres`.
//!
//! Pourquoi garder : créer puis détruire une fenêtre OpenGL laisse à chaque fois environ 85 à
//! 190 Ko au pilote, jamais rendus.

/// Les fenêtres fermées gardées cachées au plus (C-131) ; au-delà, la plus ancienne est
/// détruite. Chaque fenêtre gardée est redessinée, vide et cachée, à chaque image de la fenêtre
/// principale (egui détruit une fenêtre qu'on ne lui montre pas) ; au repos, il n'y a aucune
/// image, donc aucun coût.
pub const GARAGE_MAX: usize = 4;

/// Une fenêtre de Windows au moment où elle se ferme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuDepart {
    /// Windows la connaît encore.
    pub existe: bool,
    /// Réduite dans la barre des tâches.
    pub reduite: bool,
    /// Agrandie à tout l'écran.
    pub agrandie: bool,
}

impl AuDepart {
    /// Peut-elle être gardée ? Réduite ou agrandie, non : la montrer de nouveau à sa taille
    /// d'avant la ferait apparaître trop tôt.
    pub const fn gardable(self) -> bool {
        self.existe && !self.reduite && !self.agrandie
    }
}

/// Ce que l'ouverture d'une fenêtre fait de la fenêtre gardée sous sa clé.
#[derive(Debug, PartialEq, Eq)]
pub enum SortieDuGarage<F> {
    /// Aucune n'est gardée : une neuve est créée.
    Aucune,
    /// Reprise telle quelle.
    Reprendre(F),
    /// Elle ne convient pas : à détruire, une neuve est créée ensuite.
    Detruire(F),
}

/// Les fenêtres gardées, [`GARAGE_MAX`] au plus, la plus ancienne en tête : une par clé.
#[derive(Debug)]
pub struct Garage<F> {
    gardees: Vec<(String, F)>,
}

impl<F> Default for Garage<F> {
    fn default() -> Self {
        Garage { gardees: Vec::new() }
    }
}

impl<F> Garage<F> {
    /// Garde la fenêtre `f` sous cette clé ; rend celles qui sont de trop, à détruire. Une
    /// fenêtre déjà gardée sous la même clé est la même pour egui : elle est remplacée.
    #[must_use = "les fenêtres rendues sont à détruire"]
    pub fn garder(&mut self, cle: &str, f: F) -> Vec<F> {
        self.gardees.retain(|(c, _)| c != cle);
        self.gardees.push((cle.into(), f));
        let trop = self.gardees.len().saturating_sub(GARAGE_MAX);
        self.gardees.drain(..trop).map(|(_, f)| f).collect()
    }

    /// Une fenêtre s'ouvre sous cette clé : sort celle qui y est gardée, reprise si elle
    /// `convient`.
    pub fn reprendre(&mut self, cle: &str, convient: impl FnOnce(&F) -> bool) -> SortieDuGarage<F> {
        match self.oter(cle) {
            None => SortieDuGarage::Aucune,
            Some(f) if convient(&f) => SortieDuGarage::Reprendre(f),
            Some(f) => SortieDuGarage::Detruire(f),
        }
    }

    /// Sort la fenêtre gardée sous cette clé.
    pub fn oter(&mut self, cle: &str) -> Option<F> {
        let i = self.gardees.iter().position(|(c, _)| c == cle)?;
        Some(self.gardees.remove(i).1)
    }

    /// Une fenêtre est-elle gardée sous cette clé ?
    pub fn contient(&self, cle: &str) -> bool {
        self.gardees.iter().any(|(c, _)| c == cle)
    }

    /// Les fenêtres gardées et leur clé, la plus ancienne en tête.
    pub fn toutes(&self) -> impl Iterator<Item = (&str, &F)> {
        self.gardees.iter().map(|(c, f)| (c.as_str(), f))
    }

    /// Le nombre de fenêtres gardées.
    pub fn nombre(&self) -> usize {
        self.gardees.len()
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// C-131 : quatre au plus, la plus ancienne part ; la même clé n'est gardée qu'une fois, et
    /// redevient la plus récente.
    #[test]
    fn quatre_gardees_au_plus_la_plus_ancienne_part() {
        let mut g = Garage::default();
        for (i, cle) in ["a", "b", "c", "d"].into_iter().enumerate() {
            assert!(g.garder(cle, i).is_empty(), "{cle}");
        }
        assert_eq!(g.nombre(), GARAGE_MAX);
        assert!(g.garder("a", 9).is_empty(), "remplacée : pas une de plus");
        assert_eq!(g.garder("e", 4), [1], "b est la plus ancienne");
        let toutes: Vec<_> = g.toutes().map(|(c, f)| (c, *f)).collect();
        assert_eq!(toutes, [("c", 2), ("d", 3), ("a", 9), ("e", 4)]);
    }

    /// C-131 : reprise par sa clé seulement, si elle convient ; sinon elle est à détruire. Dans
    /// les deux cas, elle n'est plus gardée.
    #[test]
    fn reprise_par_sa_cle_si_elle_convient() {
        let mut g = Garage::default();
        assert!(g.garder("a", 1).is_empty());
        assert!(g.garder("b", 2).is_empty());
        assert_eq!(g.reprendre("c", |_| true), SortieDuGarage::Aucune);
        assert_eq!(g.reprendre("a", |f| *f == 1), SortieDuGarage::Reprendre(1));
        assert_eq!(g.reprendre("a", |_| true), SortieDuGarage::Aucune, "sortie");
        assert_eq!(g.reprendre("b", |_| false), SortieDuGarage::Detruire(2));
        assert!(!g.contient("b") && g.nombre() == 0);
    }

    /// C-131 : une fenêtre gardée l'est sous sa clé, et sous elle seule.
    #[test]
    fn contient_sa_cle_seulement() {
        let mut g = Garage::default();
        assert!(!g.contient("a"));
        assert!(g.garder("a", 1).is_empty());
        assert!(g.contient("a"));
        assert!(!g.contient("b"));
        assert_eq!(g.oter("a"), Some(1));
        assert!(!g.contient("a"));
    }

    /// C-131 : ni réduite, ni agrandie, ni déjà détruite.
    #[test]
    fn gardable_ni_reduite_ni_agrandie() {
        let ordinaire = AuDepart {
            existe: true,
            reduite: false,
            agrandie: false,
        };
        assert!(ordinaire.gardable());
        for d in [
            AuDepart {
                existe: false,
                ..ordinaire
            },
            AuDepart {
                reduite: true,
                ..ordinaire
            },
            AuDepart {
                agrandie: true,
                ..ordinaire
            },
        ] {
            assert!(!d.gardable(), "{d:?}");
        }
    }
}
