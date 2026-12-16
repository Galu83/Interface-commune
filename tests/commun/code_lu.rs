//! Lire le code source d'un essai : sans ses commentaires ni ses textes, et ce qui est entre les
//! parenthèses d'un `sensible(…)` (`tests/boutons_rouges.rs`, `tests/oublis_des_parametres.rs`).

/// La longueur du commentaire ou du texte entre guillemets par lequel `reste` commence (0 : du
/// code). `avant` : le code déjà lu, où se voit le `r#` d'un texte brut.
fn longueur_du_texte(avant: &str, reste: &str) -> usize {
    let jusqu_a = |depuis: usize, fin: &str| {
        let suite = reste.get(depuis..).unwrap_or("");
        suite.find(fin).map_or(reste.len(), |i| depuis + i + fin.len())
    };
    if reste.starts_with("//") {
        return reste.find('\n').unwrap_or(reste.len());
    }
    if reste.starts_with("/*") {
        return jusqu_a(2, "*/");
    }
    if reste.starts_with('"') {
        let sans_dieses = avant.trim_end_matches('#');
        if sans_dieses.ends_with('r') {
            let dieses = avant.len() - sans_dieses.len();
            return jusqu_a(1, &format!("\"{}", "#".repeat(dieses)));
        }
        let mut echappe = true; // Le guillemet ouvrant ne ferme pas.
        for (i, c) in reste.char_indices() {
            match c {
                _ if echappe => echappe = false,
                '\\' => echappe = true,
                '"' => return i + 1,
                _ => {}
            }
        }
        return reste.len();
    }
    // Une lettre entre apostrophes (`'"'`, `'\n'`), pas une durée de vie (`'a`).
    let mut suite = reste.strip_prefix('\'').unwrap_or("").chars();
    match (suite.next(), suite.next()) {
        (Some('\\'), _) => jusqu_a(3, "'"),
        (Some(c), Some('\'')) => c.len_utf8() + 2,
        _ => 0,
    }
}

/// Le code seul : chaque commentaire et chaque texte devient un espace, les lignes restent.
pub fn code_seul(texte: &str) -> String {
    let (mut code, mut reste) = (String::new(), texte);
    while let Some(c) = reste.chars().next() {
        let longueur = longueur_du_texte(&code, reste);
        let (lu, suite) = reste.split_at(longueur.max(c.len_utf8()));
        if longueur == 0 {
            code.push(c);
        } else {
            code.push(' ');
            code.extend(lu.chars().filter(|c| *c == '\n'));
        }
        reste = suite;
    }
    code
}

/// `mot` écrit seul dans `code` (rien d'un identifiant autour) : où il commence.
pub fn mot_seul<'a>(code: &'a str, mot: &'a str) -> impl Iterator<Item = usize> + 'a {
    let lettre = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(mot).map(|(i, _)| i).filter(move |&i| {
        let (avant, suite) = code.split_at(i);
        !avant.ends_with(lettre) && !suite.strip_prefix(mot).unwrap_or("").starts_with(lettre)
    })
}

/// La place `ou` est-elle entre les parenthèses d'un appel à `sensible` ?
pub fn dans_sensible(code: &str, ou: usize) -> bool {
    mot_seul(code, "sensible").any(|debut| {
        let appel = code.get(debut + "sensible".len()..ou).unwrap_or("");
        if !appel.starts_with('(') {
            return false;
        }
        let mut ouvertes = 0_usize;
        for c in appel.chars() {
            match c {
                '(' => ouvertes += 1,
                ')' => ouvertes -= 1,
                _ => {}
            }
            if ouvertes == 0 {
                return false;
            }
        }
        true
    })
}
