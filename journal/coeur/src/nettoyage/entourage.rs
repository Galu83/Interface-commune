//! Ce qui entoure un mot annonceur et sépare sa valeur de lui : une paire de signes (`**Serial**: …`,
//! `{serial}: …`), la case d'un tableau (`| Serial | … |`), ou des guillemets qui prennent aussi son
//! signe (`["SN:", "…"]`).

use crate::texte::{a, avant, blanc_de_ligne, lettre, tant_que};

/// Où finit ce qui, écrit à `j`, ferme le mot : les signes de `fermants`, un `}` ou des `*`. Son ouvrant
/// n'est pas cherché devant : la marque du champ d'avant peut l'avoir pris, et le mot n'annoncerait plus
/// au second nettoyage.
pub(super) fn ferme_le_mot(c: &[char], j: usize, fermants: &str) -> usize {
    tant_que(c, j, |x| fermants.contains(x) || "}*".contains(x))
}

/// Où commence la case qui suit celle où un mot annonceur finit à `j` (`| Serial | 4C53… |`), si plus rien
/// n'y suit le mot, que des signes. Le `|` qui ouvrirait la sienne n'est pas cherché devant, comme l'ouvrant
/// de [`ferme_le_mot`]. Derrière la dernière case de la ligne, il n'y en a pas : le mot est le titre d'une
/// colonne, ou seul dans sa case. `<`, `>`, `/` et `\` n'y sont pas de simples signes : une balise ou un
/// chemin.
pub(super) fn case_suivante(c: &[char], j: usize) -> Option<usize> {
    let bord = tant_que(c, j, |x| !lettre(x) && !";|<>/\\".contains(x) && !fin_de_ligne(x));
    if a(c, bord) != '|' {
        return None;
    }
    let case = tant_que(c, bord, |x| x == '|');
    let ecrit = tant_que(c, case, blanc_de_ligne);
    (ecrit < c.len() && !fin_de_ligne(a(c, ecrit))).then_some(case)
}

/// Une fin de ligne.
pub(super) fn fin_de_ligne(x: char) -> bool {
    x.is_whitespace() && !blanc_de_ligne(x)
}

/// Le nom d'une liste porte son signe dans ses propres guillemets (`["SN:", "4C53…"]`) : où sa virgule
/// finit, et le guillemet qui ferme sa valeur, si le même que le sien l'ouvre. Rien d'autre ne la ferme : un
/// groupe (`["SN:", ('4C53', '0001')]`) part jusqu'au bout du champ. `signe` est la fin du signe.
pub(super) fn liste_derriere_un_signe(
    c: &[char],
    signe: usize,
    guillemets: &str,
) -> Option<(usize, Option<char>)> {
    // `#` commence aussi une marque déjà posée.
    if avant(c, signe) == '#' {
        return None;
    }
    let debut = tant_que(c, signe, |x| blanc_de_ligne(x) || ":=>→".contains(x));
    let nom = tant_que(c, debut, |x| guillemets.contains(x));
    let virgule = tant_que(c, nom, blanc_de_ligne);
    if nom == debut || a(c, virgule) != ',' {
        return None;
    }
    let ouvre = a(c, tant_que(c, virgule + 1, |x| blanc_de_ligne(x) || x == '\\'));
    Some((virgule + 1, (ouvre == avant(c, nom)).then_some(ouvre)))
}
