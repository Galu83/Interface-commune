//! Une fenêtre rouverte alors que l'autre, de la même clé, est encore là (C-134). Ici, ce que
//! devient la demande : elle prend la place de l'autre si celle-ci se ferme à son image suivante,
//! et elle est oubliée sinon (l'autre reste ouverte : la demande est servie). Sans elle, une
//! ouverture arrivée pendant que l'autre se ferme (sa croix, son contenu) était perdue. La garder
//! et l'ouvrir : `interface_commune::autres_fenetres`.

/// La fenêtre demandée pendant que l'autre est encore là, s'il y en a une. `F` : la fenêtre.
#[derive(Debug)]
pub struct Rouverture<F>(Option<Demandee<F>>);

#[derive(Debug)]
struct Demandee<F> {
    fenetre: F,
    /// Une image de l'autre fenêtre a commencé depuis la demande : c'est elle qui décide.
    vue: bool,
}

// À la main : `derive(Default)` demanderait `F: Default`.
impl<F> Default for Rouverture<F> {
    fn default() -> Self {
        Rouverture(None)
    }
}

impl<F> Rouverture<F> {
    /// Garde cette demande ; rend celle qu'elle remplace.
    #[must_use = "la demande rendue est à lâcher hors de tout verrou"]
    pub fn demander(&mut self, fenetre: F) -> Option<F> {
        let neuve = Demandee { fenetre, vue: false };
        self.0.replace(neuve).map(|d| d.fenetre)
    }

    /// Une image de l'autre fenêtre commence.
    pub fn image_commencee(&mut self) {
        if let Some(d) = self.0.as_mut() {
            d.vue = true;
        }
    }

    /// L'autre fenêtre reste ouverte après son image : rend la demande qu'elle a servie. Une
    /// demande arrivée pendant cette image attend la suivante.
    #[must_use = "la demande rendue est à lâcher hors de tout verrou"]
    pub fn servie(&mut self) -> Option<F> {
        self.0.take_if(|d| d.vue).map(|d| d.fenetre)
    }

    /// L'autre fenêtre se ferme : rend la demande, qui prend sa place (ou est lâchée, si le
    /// logiciel ferme tout).
    #[must_use = "la demande rendue est à ouvrir, ou à lâcher hors de tout verrou"]
    pub fn prendre(&mut self) -> Option<F> {
        self.0.take().map(|d| d.fenetre)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// C-134 : l'autre se ferme : la dernière demande prend sa place, une fois.
    #[test]
    fn la_derniere_demande_prend_la_place() {
        let mut r = Rouverture::default();
        assert_eq!(r.prendre(), None, "rien demandé");
        assert_eq!(r.demander(1), None);
        assert_eq!(r.demander(2), Some(1), "remplacée : à lâcher");
        assert_eq!(r.prendre(), Some(2));
        assert_eq!(r.prendre(), None, "une seule fois");
    }

    /// C-134 : l'autre reste ouverte : la demande d'avant son image est servie ; celle arrivée
    /// pendant son image attend la suivante (l'image d'après peut la fermer).
    #[test]
    fn servie_par_l_image_qui_suit() {
        let mut r = Rouverture::default();
        assert_eq!(r.demander(1), None);
        assert_eq!(r.servie(), None, "aucune image depuis la demande");
        r.image_commencee();
        assert_eq!(r.servie(), Some(1));
        assert_eq!(r.prendre(), None, "servie : oubliée");
        // Demandée pendant une image.
        r.image_commencee();
        assert_eq!(r.demander(2), None);
        assert_eq!(r.servie(), None);
        assert_eq!(r.prendre(), Some(2));
    }
}
