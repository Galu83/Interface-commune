//! La fenêtre « Signaler un problème » (C-136 à C-140) : deux écrans, « Que s'est-il passé ? »
//! puis le rapport à relire. Ici, ce qui se décide : l'écran montré, le travail en cours, ce que
//! la fenêtre dit sous ses boutons, le morceau coupé qui revient, la copie qui gagne, ce que fait
//! Échap ; et, dans [`sortie`], ce qui en sort, octet par octet. Le dessin vit dans
//! `interface_commune::signaler`.

pub mod sortie;

#[cfg(test)]
mod essais;

use crate::textes::Textes;
use crate::theme::Ton;

/// Ce que l'utilisateur peut décrire, au plus (caractères).
pub const DESCRIPTION_MAX: usize = 4_000;
/// La taille d'ouverture voulue de la fenêtre (points, intérieure) ; sur un écran trop petit,
/// elle est bornée à la zone de travail ([`taille_d_ouverture`]).
pub const TAILLE: [f32; 2] = [600.0, 440.0];
/// La plus petite taille intérieure de la fenêtre (points).
pub const TAILLE_MIN: [f32; 2] = [360.0, 320.0];
/// La hauteur de la barre de titre de Windows 11 (points), au-dessus de la taille intérieure.
pub const BARRE_DE_TITRE: f32 = 32.0;

/// La taille d'ouverture (points, intérieure) sur l'écran où la fenêtre s'ouvre : [`TAILLE`],
/// rapetissée pour que la fenêtre et sa barre de titre tiennent dans la zone de travail (l'écran
/// sans la barre des tâches), jamais sous [`TAILLE_MIN`]. `zone` : la largeur et la hauteur de la
/// zone de travail, en pixels ; `echelle` : celle de cet écran (1,5 pour 150 %). Une échelle
/// nulle, négative ou illisible laisse [`TAILLE`].
pub fn taille_d_ouverture(zone: [i32; 2], echelle: f32) -> [f32; 2] {
    if echelle <= 0.0 {
        return TAILLE;
    }
    let place = [
        zone[0] as f32 / echelle,
        zone[1] as f32 / echelle - BARRE_DE_TITRE,
    ];
    [
        TAILLE[0].min(place[0]).max(TAILLE_MIN[0]),
        TAILLE[1].min(place[1]).max(TAILLE_MIN[1]),
    ]
}

/// L'écran montré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ecran {
    /// « Que s'est-il passé ? »
    Description,
    /// Le rapport, à relire.
    Rapport,
}

/// Les boutons des deux écrans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoutonSignaler {
    /// Premier écran : préparer le rapport.
    Continuer,
    /// Premier écran : fermer la fenêtre.
    Annuler,
    /// Second écran : copier tout le rapport.
    Copier,
    /// Second écran : enregistrer le rapport dans un fichier.
    Enregistrer,
    /// Second écran : fermer la fenêtre.
    Fermer,
}

/// Ce que l'utilisateur demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GesteSignaler {
    /// Préparer le rapport avec la description écrite.
    Continuer,
    /// Copier ce texte : tout le rapport (le bouton), ou le morceau choisi (Ctrl+C, Ctrl+X).
    Copier(String),
    /// Enregistrer le rapport dans un fichier.
    Enregistrer,
    /// Fermer la fenêtre.
    Fermer,
}

/// Un travail en cours, hors du fil des fenêtres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attente {
    /// Le logiciel prépare le rapport.
    Preparation,
    /// L'utilisateur choisit un fichier, où le rapport est écrit.
    Enregistrement,
}

/// Ce que la fenêtre dit sous ses boutons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Avis {
    /// Le rapport se prépare.
    Preparation,
    /// Le logiciel n'a pas pu préparer le rapport : sa raison, vide s'il n'en donne pas.
    Echec(String),
    /// Le texte est copié.
    Copie,
    /// Windows a refusé la copie : rien n'est copié.
    CopieRefusee,
    /// Le rapport est écrit dans le fichier choisi.
    Enregistre,
    /// Le rapport n'a pas pu être écrit dans le fichier choisi.
    EnregistrementRefuse,
}

impl Avis {
    pub(crate) fn ton(&self) -> Ton {
        match self {
            Avis::Preparation => Ton::EnCours,
            Avis::Copie | Avis::Enregistre => Ton::Bon,
            Avis::Echec(_) | Avis::CopieRefusee | Avis::EnregistrementRefuse => Ton::Probleme,
        }
    }

    /// La phrase à montrer, dans la langue de `t` ; après un échec, sa raison suit.
    pub fn texte(&self, t: &Textes) -> String {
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

/// Le champ, avant et après un Ctrl+X : si Windows refuse la copie, le morceau coupé revient.
#[derive(Debug)]
struct Coupe {
    avant: String,
    apres: String,
}

/// Où en est la fenêtre. Les deux textes (la description, le rapport) restent à qui la dessine.
#[derive(Debug)]
pub struct SuiviSignaler {
    ecran: Ecran,
    /// Ce qui est dit sous les boutons.
    pub avis: Option<Avis>,
    attente: Option<Attente>,
    coupe: Option<Coupe>,
    /// Le champ avait le clavier à la dernière image.
    champ_actif: bool,
}

impl Default for SuiviSignaler {
    fn default() -> Self {
        SuiviSignaler {
            ecran: Ecran::Description,
            avis: None,
            attente: None,
            coupe: None,
            champ_actif: false,
        }
    }
}

impl SuiviSignaler {
    /// L'écran montré.
    pub fn ecran(&self) -> Ecran {
        self.ecran
    }

    /// Le travail en cours.
    pub fn attente(&self) -> Option<Attente> {
        self.attente
    }

    /// L'utilisateur lance ce travail ; `false` : un autre est en cours, rien ne part.
    pub fn commencer(&mut self, travail: Attente) -> bool {
        if self.attente.is_some() {
            return false;
        }
        self.attente = Some(travail);
        self.avis = match travail {
            Attente::Preparation => Some(Avis::Preparation),
            Attente::Enregistrement => None,
        };
        true
    }

    /// Le rapport est prêt : le second écran le montre.
    pub fn rapport_pret(&mut self) {
        *self = SuiviSignaler {
            ecran: Ecran::Rapport,
            ..SuiviSignaler::default()
        };
    }

    /// Le rapport n'a pas pu être préparé ; `raison` : ce que dit le logiciel (vide : rien). Le
    /// premier écran reste.
    pub fn preparation_ratee(&mut self, raison: &str) {
        self.attente = None;
        self.avis = Some(Avis::Echec(raison.into()));
    }

    /// L'enregistrement est fini : réussi ou non ; `None` : l'utilisateur a annulé, rien à dire.
    pub fn enregistrement_fini(&mut self, fait: Option<bool>) {
        self.attente = None;
        self.avis = fait.map(|f| {
            if f {
                Avis::Enregistre
            } else {
                Avis::EnregistrementRefuse
            }
        });
    }

    /// Une copie vient d'être demandée par le champ ; `avant` : son texte avant un Ctrl+X, `apres` :
    /// son texte maintenant. Une simple copie (texte inchangé) ne retient rien.
    pub fn copie_du_champ(&mut self, avant: Option<String>, apres: &str) {
        self.coupe = avant.filter(|a| a != apres).map(|avant| Coupe {
            avant,
            apres: apres.into(),
        });
    }

    /// Une copie est finie. Refusée, le morceau qu'un Ctrl+X avait retiré revient dans le champ (si
    /// le texte n'a pas changé depuis).
    pub fn copie_finie(&mut self, faite: bool, champ: &mut String) {
        self.avis = Some(if faite { Avis::Copie } else { Avis::CopieRefusee });
        if let Some(c) = self.coupe.take()
            && !faite
            && *champ == c.apres
        {
            *champ = c.avant;
        }
    }

    /// Le texte du champ a changé : « Copié » ne vaut plus pour lui.
    pub fn texte_change(&mut self) {
        self.avis = None;
    }

    /// Le champ a-t-il le clavier, à cette image ?
    pub fn champ_actif(&mut self, oui: bool) {
        self.champ_actif = oui;
    }

    /// Peut-on écrire dans le champ ? Pas pendant que le logiciel prépare le rapport.
    pub fn champ_modifiable(&self) -> bool {
        self.attente != Some(Attente::Preparation)
    }

    /// Échap ; vrai s'il a servi (dans le rapport, il quitte d'abord le texte : une touche
    /// machinale ne jette pas ce qu'on vient de relire).
    pub fn echap(&mut self) -> bool {
        self.ecran == Ecran::Rapport && std::mem::take(&mut self.champ_actif)
    }

    /// Les boutons de l'écran, de gauche à droite, dans l'ordre où Tab les suit.
    pub fn boutons(&self) -> &'static [BoutonSignaler] {
        use BoutonSignaler as B;
        match self.ecran {
            Ecran::Description => &[B::Continuer, B::Annuler],
            Ecran::Rapport => &[B::Copier, B::Enregistrer, B::Fermer],
        }
    }

    /// Ce bouton répond-il ? Un travail à la fois ; annuler, copier et fermer répondent toujours.
    pub fn bouton_actif(&self, bouton: BoutonSignaler) -> bool {
        match bouton {
            BoutonSignaler::Continuer | BoutonSignaler::Enregistrer => self.attente.is_none(),
            BoutonSignaler::Annuler | BoutonSignaler::Copier | BoutonSignaler::Fermer => true,
        }
    }

    /// Ce qui est écrit sous les boutons : un refus, une réussite, ou le champ qui est plein.
    pub fn ligne_d_avis(&self, t: &Textes, description: &str) -> Option<(Ton, String)> {
        match &self.avis {
            Some(a) => Some((a.ton(), a.texte(t))),
            None if self.ecran == Ecran::Description && description.chars().count() >= DESCRIPTION_MAX => {
                Some((Ton::Normal, t.signaler_limite.into()))
            }
            None => None,
        }
    }
}

/// Ce que demande un clic sur ce bouton ; `rapport` : le texte de l'écran.
pub fn geste(bouton: BoutonSignaler, rapport: &str) -> GesteSignaler {
    match bouton {
        BoutonSignaler::Continuer => GesteSignaler::Continuer,
        BoutonSignaler::Copier => GesteSignaler::Copier(rapport.into()),
        BoutonSignaler::Enregistrer => GesteSignaler::Enregistrer,
        BoutonSignaler::Annuler | BoutonSignaler::Fermer => GesteSignaler::Fermer,
    }
}

/// Une copie à la fois : la dernière demandée attend son tour, les autres sont oubliées.
#[derive(Debug, Default)]
pub struct Copies {
    en_cours: bool,
    suivante: Option<String>,
}

impl Copies {
    /// Une copie est demandée ; rend le texte à copier tout de suite.
    pub fn demander(&mut self, texte: String) -> Option<String> {
        if self.en_cours {
            self.suivante = Some(texte);
            return None;
        }
        self.en_cours = true;
        Some(texte)
    }

    /// La copie en cours est finie ; rend le texte à copier ensuite.
    pub fn finie(&mut self) -> Option<String> {
        let suivante = self.suivante.take();
        self.en_cours = suivante.is_some();
        suivante
    }
}
