//! Lire et transformer un texte lettre à lettre, sans jamais pouvoir planter : une position hors
//! du texte rend la lettre nulle, que [`visibles`] a retirée d'avance.

use crate::nettoyage::marques;

pub(crate) mod mal_lu;

/// La lettre à `i`, ou `'\0'` au-delà de la fin.
pub(crate) fn a(c: &[char], i: usize) -> char {
    c.get(i).copied().unwrap_or('\0')
}

/// La lettre avant `i`, ou `'\0'` au début.
pub(crate) fn avant(c: &[char], i: usize) -> char {
    i.checked_sub(1).map_or('\0', |j| a(c, j))
}

/// Les lettres de `debut` à `fin`.
pub(crate) fn entre(c: &[char], debut: usize, fin: usize) -> &[char] {
    c.get(debut..fin).unwrap_or_default()
}

/// Un accent écrit à part de sa lettre (`e` puis l'accent) : les cinq blocs de signes qui se
/// posent sur la lettre d'avant, celui des accents et ses compléments.
fn accent_a_part(x: char) -> bool {
    matches!(
        x,
        '\u{300}'..='\u{36F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

/// Une lettre qui ne s'affiche pas (« ignorable » pour Unicode : marques de sens, sélecteurs de
/// variante, lettres de remplissage…, et les signes d'annotation, qu'un texte affiché ne montre
/// pas) : glissée dans un nom, elle le couperait en deux sans que rien ne se voie.
fn invisible(x: char) -> bool {
    matches!(
        x,
        '\u{AD}'
            | '\u{34F}'
            | '\u{61C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

/// Une lettre ou un chiffre : ce qui fait un mot.
pub(crate) fn lettre(x: char) -> bool {
    x.is_alphanumeric() || accent_a_part(x)
}

/// Un mot peut-il commencer à `i` ? Après `\n`, `\r` ou `\t` écrits en toutes lettres (le texte
/// d'une erreur cité par Rust), oui aussi.
pub(crate) fn debut_de_mot(c: &[char], i: usize) -> bool {
    let x = avant(c, i);
    !lettre(x) || (matches!(x, 'n' | 'r' | 't') && i >= 2 && avant(c, i - 1) == '\\')
}

/// Un séparateur de dossiers.
pub(crate) fn separe(x: char) -> bool {
    matches!(x, '\\' | '/')
}

/// Un blanc qui ne finit pas la ligne : l'espace, la tabulation, l'insécable et tous les autres
/// blancs d'Unicode (`U+2000` à `U+200A`, `U+202F`, `U+3000`…). Une donnée coupée par l'un d'eux
/// se lit aussi bien que coupée par une espace.
pub(crate) fn blanc_de_ligne(x: char) -> bool {
    x.is_whitespace()
        && !matches!(
            x,
            '\n' | '\r' | '\u{B}' | '\u{C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
}

/// Où finit, à partir de `i`, la suite de lettres qui répondent `oui`.
pub(crate) fn tant_que(c: &[char], i: usize, oui: impl Fn(char) -> bool) -> usize {
    i + c.iter().skip(i).take_while(|x| oui(**x)).count()
}

/// `modele` est-il écrit tel quel à `i` ?
pub(crate) fn ecrit(c: &[char], i: usize, modele: &str) -> bool {
    modele.chars().enumerate().all(|(n, m)| c.get(i + n) == Some(&m))
}

/// Les lettres qu'on ne voit pas (caractères de contrôle, et les [`invisible`]s, qui couperaient
/// un nom en deux) retirées ; les retours à la ligne et les tabulations restent. Et une suite de `�`
/// ramenée à deux : y chercher des noms traînerait, et elle ne dit rien de plus.
pub(crate) fn visibles(texte: &str) -> String {
    let mut illisibles = 0;
    texte
        .chars()
        .filter(|x| matches!(x, '\n' | '\r' | '\t') || !(x.is_control() || invisible(*x)))
        .filter(|x| {
            illisibles = if *x == mal_lu::INCONNUE { illisibles + 1 } else { 0 };
            illisibles <= 2
        })
        .collect()
}

/// Un morceau du texte à remplacer : de `debut` à `fin`, par `neuf`.
pub(crate) struct Morceau {
    pub debut: usize,
    pub fin: usize,
    pub neuf: String,
}

/// Ce qu'une règle a trouvé à `debut` même : où il finit, et ce qui le remplace.
pub(crate) fn depuis(debut: usize, trouve: Option<(usize, String)>) -> Option<Morceau> {
    trouve.map(|(fin, neuf)| Morceau { debut, fin, neuf })
}

/// Les dernières lettres d'une donnée que sa règle relit. Toutes les relire ferait croître le temps
/// comme le carré d'une longue ligne (`hid#hid#hid#…`) ; celle qui commencerait plus tôt, et irait
/// plus loin, garderait sa fin (`docs/SECURITE.md`, « Ce qui n'est pas couvert »). La règle des numéros
/// s'arrête à la même longueur, dans un mot sans blanc et dans un nom ; plus loin, elle cache.
pub(crate) const RELUES: usize = 1024;

/// Tout ce que `regle` reconnaît dans le texte, sans rien y changer : elle reçoit les lettres et une
/// position. Une marque déjà posée (`<adresse>`, `#numéro-1a2b3c`…) se passe : rien n'y commence,
/// même si le texte d'origine l'écrivait déjà (`C:\… Zorglub\x` : `docs/SECURITE.md` le déclare).
///
/// Une donnée peut en entamer une autre de la même règle (`a\b\C:/x` finit au `:`) : celle qui
/// commence dans les [`RELUES`] dernières lettres prises, et va plus loin, est prise aussi.
pub(crate) fn reperer(c: &[char], mut regle: impl FnMut(&[char], usize) -> Option<Morceau>) -> Vec<Morceau> {
    let (mut trouves, mut i) = (Vec::new(), 0);
    // Jusqu'où va ce qui est déjà pris.
    let mut pris = 0;
    while i < c.len() {
        if let Some(n) = marques::longueur(c, i) {
            i += n;
            continue;
        }
        let trouve = regle(c, i).filter(|m| m.fin > i.max(pris));
        i += 1;
        if let Some(morceau) = trouve {
            pris = morceau.fin;
            i = i.max(pris.saturating_sub(RELUES));
            trouves.push(morceau);
        }
    }
    trouves
}

/// Les morceaux dans l'ordre du texte, ceux qui se chevauchent réunis en un seul : il part de l'un
/// au bout de l'autre, sous ce que pose le premier commencé (à égalité, le premier de la liste).
pub(crate) fn reunir(mut morceaux: Vec<Morceau>) -> Vec<Morceau> {
    morceaux.sort_by_key(|m| m.debut);
    let mut reunis: Vec<Morceau> = Vec::with_capacity(morceaux.len());
    for morceau in morceaux {
        match reunis.last_mut() {
            Some(dernier) if morceau.debut < dernier.fin => dernier.fin = dernier.fin.max(morceau.fin),
            _ => reunis.push(morceau),
        }
    }
    reunis
}

/// Le texte, chaque morceau remplacé : en ordre, et aucun n'en chevauche un autre.
pub(crate) fn poser(c: &[char], morceaux: &[Morceau]) -> String {
    let (mut sortie, mut lu) = (String::with_capacity(c.len()), 0);
    for morceau in morceaux {
        sortie.extend(entre(c, lu, morceau.debut));
        sortie.push_str(&morceau.neuf);
        lu = morceau.fin;
    }
    sortie.extend(entre(c, lu, c.len()));
    sortie
}

/// Le texte, où chaque endroit qu'une seule règle reconnaît est remplacé, l'un après l'autre : rien
/// ne commence dans ce qui est déjà pris.
pub(crate) fn remplacer(
    texte: &str,
    mut regle: impl FnMut(&[char], usize) -> Option<(usize, String)>,
) -> String {
    let c: Vec<char> = texte.chars().collect();
    let mut pris = 0;
    let seuls = reperer(&c, |c, i| {
        let trouve = if i < pris { None } else { depuis(i, regle(c, i)) };
        pris = trouve.as_ref().map_or(pris, |m| m.fin);
        trouve
    });
    poser(&c, &seuls)
}

/// Le texte, `max` caractères au plus ; coupé, il finit par `…`.
pub(crate) fn couper(texte: &str, max: usize) -> String {
    match texte.char_indices().nth(max) {
        None => texte.to_string(),
        Some(_) => texte.chars().take(max.saturating_sub(1)).chain(['…']).collect(),
    }
}

/// Une lettre pliée : minuscule et sans accent (une ou deux lettres ; aucune pour un accent
/// écrit à part). Deux écritures d'un même nom, par la casse ou l'accent, se plient pareil.
pub(crate) fn plier(x: char) -> impl Iterator<Item = char> {
    let x = x.to_lowercase().next().unwrap_or(x);
    let (un, deux) = match x {
        'à'..='å' | 'ā' | 'ă' | 'ą' => ('a', None),
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => ('c', None),
        'ď' | 'đ' => ('d', None),
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => ('e', None),
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => ('g', None),
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => ('i', None),
        'ł' | 'ĺ' | 'ļ' | 'ľ' => ('l', None),
        'ñ' | 'ń' | 'ņ' | 'ň' => ('n', None),
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => ('o', None),
        'ŕ' | 'ŗ' | 'ř' => ('r', None),
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => ('s', None),
        'ţ' | 'ť' | 'ț' => ('t', None),
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => ('u', None),
        'ý' | 'ÿ' => ('y', None),
        'ź' | 'ż' | 'ž' => ('z', None),
        'æ' => ('a', Some('e')),
        'œ' => ('o', Some('e')),
        'ß' => ('s', Some('s')),
        x => (x, None),
    };
    let visible = !accent_a_part(x);
    visible.then_some(un).into_iter().chain(deux)
}

/// Dans un modèle plié : un ou plusieurs séparateurs de dossiers.
pub(crate) const SEPARATEUR: char = '\\';
/// Dans un modèle plié : un blanc, un tiret, un point, un souligné (ou le `+` d'une adresse Web).
pub(crate) const JOINTURE: char = ' ';

fn jointure(x: char) -> bool {
    x.is_whitespace() || matches!(x, '_' | '-' | '.' | '+')
}

/// Le modèle plié d'un dossier : les séparateurs, seuls ou doublés, deviennent [`SEPARATEUR`] ;
/// les blancs et les signes de [`jointure`], seuls ou plusieurs, [`JOINTURE`].
pub(crate) fn modele_de_dossier(dossier: &str) -> Vec<char> {
    let mut modele: Vec<char> = Vec::new();
    for x in dossier.trim().chars() {
        let groupe = if separe(x) {
            SEPARATEUR
        } else if jointure(x) {
            JOINTURE
        } else {
            modele.extend(plier(x));
            continue;
        };
        if modele.last() != Some(&groupe) {
            modele.push(groupe);
        }
    }
    while modele.last() == Some(&SEPARATEUR) {
        modele.pop();
    }
    modele
}

/// Le modèle plié d'un nom : ses blancs et ses signes de [`jointure`], seuls ou plusieurs,
/// deviennent une [`JOINTURE`].
pub(crate) fn modele_de_nom(nom: &str) -> Vec<char> {
    let nom = nom.trim_matches(|x: char| !lettre(x));
    let mut modele: Vec<char> = Vec::new();
    for x in nom.chars().flat_map(plier) {
        if !jointure(x) {
            modele.push(x);
        } else if modele.last() != Some(&JOINTURE) {
            modele.push(JOINTURE);
        }
    }
    modele
}

/// Où finit ce qui est écrit comme `modele` (plié) à partir de `i`, accents mal lus compris ;
/// `None` s'il n'y est pas.
pub(crate) fn suit(c: &[char], i: usize, modele: &[char]) -> Option<usize> {
    match tel_quel(c, i, modele) {
        Ok(fin) => Some(fin),
        // Là où il cesse de ressembler, ou juste avant, une lettre est peut-être mal lue.
        Err(j) if mal_lu::ici(c, j) || (j > i && mal_lu::ici(c, j - 1)) => mal_lu::suit(c, i, modele),
        Err(_) => None,
    }
}

/// Où finit ce qui est écrit comme `modele` à partir de `i`, ou bien où il cesse d'y ressembler.
fn tel_quel(c: &[char], i: usize, modele: &[char]) -> Result<usize, usize> {
    let mut j = i;
    let mut m = modele.iter().peekable();
    while let Some(&&attendu) = m.peek() {
        let x = *c.get(j).ok_or(j)?;
        // Un séparateur, ou une jointure, en vaut plusieurs (`Hélène  Inventée`, `Hélène - Inventée`).
        let groupe: Option<fn(char) -> bool> = match attendu {
            SEPARATEUR if separe(x) => Some(separe),
            JOINTURE if jointure(x) => Some(jointure),
            _ => None,
        };
        if let Some(du_groupe) = groupe {
            m.next();
            j = tant_que(c, j, du_groupe);
            continue;
        }
        for p in plier(x) {
            if p != *m.next().ok_or(j)? {
                return Err(j);
            }
        }
        j += 1;
    }
    Ok(tant_que(c, j, accent_a_part))
}

/// [`suit`] pour un mot du code, en minuscules et sans accent.
pub(crate) fn suit_mot(c: &[char], i: usize, mot: &str) -> Option<usize> {
    let mut j = i;
    let mut m = mot.chars().peekable();
    while m.peek().is_some() {
        for p in plier(*c.get(j)?) {
            if m.next() != Some(p) {
                return None;
            }
        }
        j += 1;
    }
    Some(tant_que(c, j, accent_a_part))
}

/// Où s'arrête une valeur dans une phrase.
pub(crate) fn fin_de_valeur(c: &[char], i: usize) -> usize {
    tant_que(c, i, |x| !x.is_whitespace() && !r#""'`)],;<>|»«"#.contains(x))
}
