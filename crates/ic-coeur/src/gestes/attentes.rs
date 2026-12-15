//! Les attentes avant de créer ou de dessiner une fenêtre, en calcul pur : après une création
//! ratée, après un changement d'affichage de Windows, après la destruction d'une fenêtre
//! ([`Destructions`]), pendant un réveil de Windows ([`ReveilDeWindows`]). Rien n'est lu ici :
//! l'instant arrive en paramètre ([`Horodatage`]), et la bibliothèque (`src/bords/fenetres/autres`
//! et `src/bords/reprise.rs`) garde les signaux de Windows et l'heure.

use std::time::Duration;

use super::temps::Horodatage;

#[cfg(test)]
mod essais;

// ---- La création d'une fenêtre ---------------------------------------------------------

/// Les créations ratées de suite après lesquelles une fenêtre est abandonnée (fermée).
pub const CREATIONS_MAX: u32 = 3;

/// L'attente avant un nouvel essai de création, après le premier échec. Courte : il n'est le plus
/// souvent dû qu'à une image faite hors du contexte de winit, et l'essai suivant, réveillé par un
/// message, est dans le bon.
pub const PREMIER_NOUVEL_ESSAI: Duration = Duration::from_millis(20);

/// L'attente avant un nouvel essai, après un autre échec de suite : le pilote graphique est
/// peut-être en train de se refaire.
pub const NOUVEL_ESSAI: Duration = Duration::from_secs(1);

/// L'attente avant un nouvel essai, après `ratees` échecs de suite.
pub const fn attente_du_nouvel_essai(ratees: u32) -> Duration {
    if ratees <= 1 {
        PREMIER_NOUVEL_ESSAI
    } else {
        NOUVEL_ESSAI
    }
}

/// Après `ratees` créations ratées de suite, la fenêtre est-elle abandonnée (fermée) ?
pub const fn abandonner_la_creation(ratees: u32) -> bool {
    ratees >= CREATIONS_MAX
}

/// Après un changement d'affichage de Windows (écran retiré, rendu, autre résolution), une
/// fenêtre qui n'existe pas encore n'est créée qu'au bout de ce temps : le pilote graphique
/// refait alors son travail, et créer une fenêtre OpenGL au même moment a fait échouer la
/// création, ou bloqué le fil dans SwapBuffers pendant des dizaines de secondes. Une fenêtre
/// déjà créée n'attend jamais (egui détruit celle qu'on ne dessine pas).
pub const APRES_CHANGEMENT_D_AFFICHAGE: Duration = Duration::from_secs(1);

/// Un premier dessin après un changement d'affichage est mesuré au journal pendant ce temps.
pub const SUIVI_APRES_CHANGEMENT_D_AFFICHAGE: Duration = Duration::from_secs(10);

/// Combien de temps une fenêtre pas encore créée attend avant d'être dessinée (`None` :
/// maintenant). `depuis` : le temps écoulé depuis le dernier changement d'affichage ;
/// `essai` : ce qui reste avant le nouvel essai d'une création ratée ; `destruction` :
/// l'attente due aux fenêtres qui viennent d'être détruites ([`attente_apres_destruction`]).
/// Elle attend le plus long des trois.
pub fn attente_avant_creation(
    depuis: Option<Duration>,
    essai: Option<Duration>,
    destruction: Option<Duration>,
) -> Option<Duration> {
    let affichage = depuis.and_then(|d| APRES_CHANGEMENT_D_AFFICHAGE.checked_sub(d));
    [affichage, essai, destruction]
        .into_iter()
        .flatten()
        .filter(|d| !d.is_zero())
        .max()
}

// ---- Les fenêtres détruites ------------------------------------------------------------

/// Une fenêtre retirée n'est détruite par egui qu'à la fin de l'image qui ne la dessine plus.
/// Créer une autre fenêtre aussitôt après a fait bloquer sans fin la création (un processeur
/// très chargé, plusieurs fenêtres fermées puis ouvertes de suite). Aucune fenêtre n'est donc
/// créée tant qu'une fenêtre retirée existe encore, ni pendant [`APRES_DESTRUCTION`] après la
/// dernière destruction. Au plus [`DESTRUCTION_MAX`] d'attente pour une fenêtre qui ne
/// disparaît pas.
pub const DESTRUCTION_MAX: Duration = Duration::from_secs(2);

/// Le temps laissé à Windows et au pilote graphique après la destruction d'une fenêtre,
/// avant d'en créer une autre.
pub const APRES_DESTRUCTION: Duration = Duration::from_millis(100);

/// Le temps entre deux vérifications qu'une fenêtre retirée a disparu.
pub const VERIFICATION: Duration = Duration::from_millis(10);

/// L'attente avant de créer une fenêtre après des destructions : tant qu'une fenêtre retirée
/// existe (`en_attente`), le temps de la prochaine vérification ; sinon, ce qui reste de
/// [`APRES_DESTRUCTION`] depuis la dernière destruction (`depuis`) ; `None` : créer.
pub fn attente_apres_destruction(en_attente: bool, depuis: Option<Duration>) -> Option<Duration> {
    if en_attente {
        return Some(VERIFICATION);
    }
    depuis
        .and_then(|d| APRES_DESTRUCTION.checked_sub(d))
        .filter(|d| !d.is_zero())
}

/// Les fenêtres retirées (leur poignée de Windows et l'instant du retrait) qui existent
/// encore, et l'instant de la dernière destruction constatée. `T` : l'instant ([`Horodatage`]).
#[derive(Debug, Clone)]
pub struct Destructions<T> {
    en_attente: Vec<(isize, T)>,
    derniere: Option<T>,
}

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for Destructions<T> {
    fn default() -> Self {
        Destructions {
            en_attente: Vec::new(),
            derniere: None,
        }
    }
}

impl<T: Horodatage> Destructions<T> {
    /// Une fenêtre vient d'être retirée : egui va la détruire.
    pub fn retiree(&mut self, h: isize, maintenant: T) {
        self.en_attente.push((h, maintenant));
        self.derniere = Some(maintenant);
    }

    /// Constate les destructions (`existe` : la fenêtre existe-t-elle encore ?) et rend
    /// l'attente avant de pouvoir créer une fenêtre (`None` : maintenant).
    pub fn attente(&mut self, maintenant: T, existe: impl Fn(isize) -> bool) -> Option<Duration> {
        let mut derniere = self.derniere;
        self.en_attente.retain(|&(h, retiree)| {
            let depuis = maintenant.depuis_ou_zero(retiree);
            if depuis >= DESTRUCTION_MAX {
                // Elle ne disparaît pas : on ne bloque pas pour toujours.
                return false;
            }
            if existe(h) {
                return true;
            }
            // Détruite. Constatée longtemps après son retrait (personne ne regardait) : la
            // destruction date du retrait, pas d'aujourd'hui.
            let quand = if depuis > APRES_DESTRUCTION {
                retiree
            } else {
                maintenant
            };
            derniere = Some(derniere.map_or(quand, |d| d.max(quand)));
            false
        });
        self.derniere = derniere;
        attente_apres_destruction(
            !self.en_attente.is_empty(),
            derniere.map(|d| maintenant.depuis_ou_zero(d)),
        )
    }
}

// ---- Le réveil de Windows --------------------------------------------------------------

/// Après le réveil de Windows ou le retour de l'écran, le temps laissé à Windows et au pilote graphique
/// avant la première image.
pub const APRES_REVEIL: Duration = Duration::from_secs(2);

/// Pendant la veille ou l'écran éteint, une demande de dessin est revue à cet intervalle.
pub const REVUE: Duration = Duration::from_secs(1);

/// Pourquoi le dessin attend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CauseDAttente {
    /// Le PC se met en veille.
    Veille,
    /// L'écran est éteint.
    EcranEteint,
    /// Windows sort de veille, ou l'écran vient de se rallumer.
    Reveil,
}

impl CauseDAttente {
    /// La cause, pour la ligne du journal.
    pub fn texte(self) -> &'static str {
        match self {
            CauseDAttente::Veille => "le PC se met en veille",
            CauseDAttente::EcranEteint => "l'écran est éteint",
            CauseDAttente::Reveil => "Windows sort de veille",
        }
    }
}

/// Le dessin des fenêtres attend la fin d'un réveil de Windows. Au sortir d'une veille, une
/// image OpenGL faite pendant que le pilote graphique se remet en route a bloqué le fil des
/// fenêtres plus d'une minute. Pendant la veille et tant que l'écran est éteint, aucune image
/// complète n'est demandée ; au réveil (ou quand l'écran se rallume), le dessin attend encore
/// [`APRES_REVEIL`]. `T` : l'instant ([`Horodatage`]), toujours donné par l'appelant.
#[derive(Debug, Clone)]
pub struct ReveilDeWindows<T> {
    en_veille: bool,
    ecran_eteint: bool,
    /// L'instant du dernier réveil (ou du dernier retour de l'écran).
    reveil: Option<T>,
    /// Le dessin attend depuis cet instant, pour cette cause (la première demande retenue).
    attente: Option<(T, CauseDAttente)>,
}

impl<T> ReveilDeWindows<T> {
    /// Au repos : ni veille, ni écran éteint, ni réveil.
    pub const fn new() -> Self {
        ReveilDeWindows {
            en_veille: false,
            ecran_eteint: false,
            reveil: None,
            attente: None,
        }
    }
}

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for ReveilDeWindows<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Horodatage> ReveilDeWindows<T> {
    /// Windows va se mettre en veille.
    pub fn veille(&mut self) {
        self.en_veille = true;
    }

    /// Windows sort de veille, ou la sonde l'a constaté.
    pub fn reveil(&mut self, maintenant: T) {
        self.en_veille = false;
        self.reveil = Some(maintenant);
    }

    /// L'écran s'allume ou s'éteint (l'écran assombri compte pour allumé). Un écran qui se
    /// rallume compte comme un réveil.
    pub fn ecran(&mut self, allume: bool, maintenant: T) {
        if allume && self.ecran_eteint {
            self.reveil = Some(maintenant);
        }
        self.ecran_eteint = !allume;
    }

    /// Ce qui retient le dessin maintenant, et pour combien de temps au plus avant de revoir
    /// (`None` : dessiner).
    pub fn retenue(&self, maintenant: T) -> Option<(Duration, CauseDAttente)> {
        if self.en_veille {
            return Some((REVUE, CauseDAttente::Veille));
        }
        if self.ecran_eteint {
            return Some((REVUE, CauseDAttente::EcranEteint));
        }
        self.reveil
            .and_then(|t| APRES_REVEIL.checked_sub(maintenant.depuis_ou_zero(t)))
            .filter(|d| !d.is_zero())
            .map(|d| (d, CauseDAttente::Reveil))
    }

    /// Une image complète est demandée maintenant : `Ok(())` pour la faire, `Err(d)` pour la
    /// remettre à dans `d`. La ligne de journal (s'il y en a une) va dans `noter` : quand le
    /// dessin repart après avoir attendu, avec la durée de l'attente.
    pub fn demande(&mut self, maintenant: T, noter: &mut dyn FnMut(String)) -> Result<(), Duration> {
        match self.retenue(maintenant) {
            Some((d, cause)) => {
                if self.attente.is_none() {
                    self.attente = Some((maintenant, cause));
                }
                Err(d)
            }
            None => {
                if let Some((depuis, cause)) = self.attente.take() {
                    noter(format!(
                        "Fenêtres : dessin remis à la fin du réveil de Windows ({}) : attente de {} ms.",
                        cause.texte(),
                        maintenant.depuis_ou_zero(depuis).as_millis()
                    ));
                }
                Ok(())
            }
        }
    }
}
