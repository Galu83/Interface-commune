//! Ce qui sépare un mot annonceur de sa valeur : son signe, la virgule d'une liste, le bord de sa case, la
//! paire de signes qui l'entoure.

use super::super::entourage::{case_suivante, ferme_le_mot, fin_de_ligne, liste_derriere_un_signe};
use super::{
    FERMANTS, GUILLEMETS, Valeur, entre_deux, groupes, ressemble_a_un_numero, signe, valeur,
    valeur_ou_groupe, virgule_d_une_liste,
};
use crate::texte::{a, avant, blanc_de_ligne, tant_que};

/// Ce qui sépare un mot annonceur, ou le nom d'une option, de sa valeur : son signe, ou la virgule d'une
/// liste.
pub(super) struct Derriere {
    /// Où finit le signe.
    pub(super) signe: Option<usize>,
    /// Où finit la virgule d'une liste ([`virgule_d_une_liste`]).
    pub(super) virgule: Option<usize>,
    /// Où finit la virgule d'une liste dont le nom porte son signe, et le guillemet qui ferme sa valeur
    /// ([`liste_derriere_un_signe`]).
    signe_et_virgule: Option<(usize, Option<char>)>,
}

/// Ce qui est écrit à `debut`, derrière le mot et ce qui le ferme.
pub(super) fn derriere(c: &[char], debut: usize) -> Derriere {
    // Le signe, ou derrière un guillemet qui ferme le mot (`"key":"…"`) ; sans guillemet, `ferme` est
    // `debut`, et c'est le même signe.
    let ferme = tant_que(c, debut, |x| GUILLEMETS.contains(x));
    Derriere {
        signe: signe(c, entre_deux(c, ferme)),
        virgule: virgule_d_une_liste(c, debut, ferme),
        signe_et_virgule: signe(c, debut).and_then(|s| liste_derriere_un_signe(c, s, GUILLEMETS)),
    }
}

impl Derriere {
    /// Où commence ce qui les suit, blancs passés ; `debut` sans eux.
    pub(super) fn apres(&self, c: &[char], debut: usize) -> usize {
        self.signe_et_virgule
            .map(|(virgule, _)| virgule)
            .or(self.signe)
            .or(self.virgule)
            .map_or(debut, |s| tant_que(c, s, blanc_de_ligne))
    }

    /// La valeur écrite dans la case suivante ([`valeur_d_une_case`]), sauf si une valeur la précède et
    /// la prend avec elle : `S/N: -|4C53…` est une seule valeur, le `|` y est collé. La virgule d'une liste
    /// n'en est pas une (`["SN:",|4C53…`). La case se cherche derrière le signe : le `>` d'une flèche (`->`,
    /// `=>`) n'est pas celui d'une balise (`["SN->",|4C53…`). Un groupe ouvert derrière la virgule prend
    /// toute la suite (`"serial", (|4C53| 0001`).
    pub(super) fn case(&self, c: &[char], debut: usize, pese: bool) -> Option<Valeur> {
        if !pese && self.virgule.is_some_and(|v| groupes::ouvert(c, v).is_some()) {
            return None;
        }
        let virgule = self.signe_et_virgule.map(|(virgule, _)| virgule);
        let deja = virgule.is_none() && self.signe.is_some_and(|s| a(c, valeur(c, s).0) != '|');
        let signe = || self.signe.map(|s| tant_que(c, s, |x| x == '>'));
        valeur_d_une_case(c, virgule.or_else(signe).unwrap_or(debut), pese)
            .filter(|case| !deja || avant(c, case.debut) != '|')
    }

    /// Où commence la valeur, ce qui la ferme, et si c'est un groupe. Derrière une `paire` de signes, rien
    /// ne la ferme avant la fin du champ.
    pub(super) fn valeur(&self, c: &[char], debut: usize, paire: bool) -> (usize, Option<char>, bool) {
        if let Some((virgule, ferme)) = self.signe_et_virgule {
            return (valeur(c, virgule).0, ferme.filter(|_| !paire), false);
        }
        if paire {
            return (valeur(c, self.virgule.unwrap_or(debut)).0, None, false);
        }
        valeur_ou_groupe(c, debut, self.virgule)
    }
}

/// La valeur écrite dans la case qui suit celle où le mot finit à `j` ([`case_suivante`]) : toute la case.
/// Celle d'un mot ordinaire sans signe se `pese`, sans lire les cases suivantes. Derrière la dernière case de
/// la ligne, il n'y en a pas : le mot est le titre d'une colonne, ou seul dans sa case.
pub(super) fn valeur_d_une_case(c: &[char], j: usize, pese: bool) -> Option<Valeur> {
    let valeur = Valeur {
        debut: valeur(c, case_suivante(c, j)?).0,
        ferme: None,
        groupe: false,
        ligne_suivante: false,
        d_une_option: false,
    };
    let lues = c.get(..bout_de_la_case(c, valeur.debut)).unwrap_or(c);
    let annonce = !pese || ressemble_a_un_numero(lues, valeur.debut);
    (annonce && lues.len() > valeur.debut).then_some(valeur)
}

/// Où finit ce qui, écrit à `j`, ferme le mot avec un `}` ou des `*` ([`ferme_le_mot`]), s'il reste une
/// valeur derrière, dans le champ ou dans la case suivante. Sinon, le signe fait partie de la valeur
/// (`SN **;4C53…`).
pub(super) fn ferme_par_une_paire(c: &[char], j: usize, pese: bool) -> Option<usize> {
    let fermant = ferme_le_mot(c, j, FERMANTS);
    let paire = fermant > tant_que(c, j, |x| FERMANTS.contains(x));
    let reste = || {
        !";|".contains(a(c, valeur(c, entre_deux(c, fermant)).0))
            || valeur_d_une_case(c, fermant, pese).is_some()
    };
    (paire && reste()).then_some(fermant)
}

/// Où finit la case où la valeur commence à `debut` : là où finit un champ, `;` ou `|`.
fn bout_de_la_case(c: &[char], debut: usize) -> usize {
    tant_que(c, debut, |x| !";|".contains(x) && !fin_de_ligne(x))
}
