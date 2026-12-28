//! Les adresses : Web, courriel, IPv4, IPv6, matérielles (réseau et Bluetooth). Celles qui sont
//! reconnues deviennent `<adresse>`.

use super::DossierDuProfil;
use super::chemins::{fin_d_unix, lecteur, vide};
use super::marques::ADRESSE;
use crate::texte::{a, avant, blanc_de_ligne, ecrit, entre, lettre, separe, suit_mot, tant_que};

/// Le nom le plus long d'un protocole (`https`) cherché devant `://`.
const PROTOCOLE_MAX: usize = 32;

/// La fin d'un nom de site écrit sans `https://`. Dans le doute, un mot à points passe pour un
/// site ; un nom de fichier (`.rs`, `.txt`, `.log`…), jamais, ni un mot du code (`.info`, `.se`,
/// `.us`, `.pl`) : ceux-là ne font une adresse que derrière `www.`, `://` ou `@`.
const DOMAINES: [&str; 33] = [
    "com",
    "net",
    "org",
    "biz",
    "eu",
    "fr",
    "pt",
    "be",
    "it",
    "lu",
    "de",
    "ch",
    "es",
    "nl",
    "uk",
    "dk",
    "fi",
    "ca",
    "br",
    "io",
    "dev",
    "cloud",
    "local",
    "localdomain",
    "lan",
    "home",
    "corp",
    "intra",
    "intranet",
    "box",
    "internal",
    "private",
    "arpa",
];

/// Octets d'une adresse matérielle.
const OCTETS: usize = 6;

/// La longueur la plus grande d'une adresse IPv6.
const IPV6_MAX: usize = 45;

pub(super) fn ici(c: &[char], i: usize) -> Option<(usize, String)> {
    let fin = web(c, i)
        .or_else(|| courriel(c, i))
        .or_else(|| site(c, i))
        .or_else(|| materielle(c, i))
        .or_else(|| ipv6(c, i))
        .or_else(|| ipv4(c, i))?;
    Some((fin, ADRESSE.to_string()))
}

fn hexa(x: char) -> bool {
    x.is_ascii_hexdigit()
}

// ---------------------------------------------------------------------------------------------
// Web et courriel

/// Où commence ce qui suit `protocole://`, écrit à `i` (d'un protocole trop long, seule la suite
/// part).
fn apres_le_protocole(c: &[char], i: usize) -> Option<usize> {
    let deux_points = if lettre(a(c, i)) && !lettre(avant(c, i)) {
        (i..i + PROTOCOLE_MAX).find(|j| !lettre(a(c, *j)) && !matches!(a(c, *j), '+' | '.' | '-'))?
    } else {
        i
    };
    if deux_points == i && !lettre(avant(c, i)) {
        return None;
    }
    let apres = |signes: &str| {
        let fin = deux_points + signes.len();
        entre(c, deux_points, fin)
            .iter()
            .copied()
            .eq(signes.chars())
            .then_some(fin)
    };
    // Écrite `:\/\/` (le JSON de certains programmes), l'adresse d'un site est déjà celle d'un
    // serveur du réseau.
    let echappee = || apres(r":\/\/").filter(|debut| un_fichier_d_unix(c, *debut));
    apres("://").or_else(echappee)
}

/// Où finit l'adresse d'un fichier d'Unix, commencée à `debut`, si, comme une autre adresse, elle n'a
/// pas de blanc : le reste peut être la phrase. `None` pour tout autre nom.
pub(super) fn fin_sans_blanc(c: &[char], debut: usize) -> Option<usize> {
    let fichier = apres_le_protocole(c, debut).filter(|d| un_fichier_d_unix(c, *d))?;
    Some(fin_d_adresse(c, fichier))
}

/// `protocole://…`, quel qu'il soit.
fn web(c: &[char], i: usize) -> Option<usize> {
    let debut = apres_le_protocole(c, i)?;
    let fin = fin_d_adresse(c, debut);
    let fin = if un_fichier_d_unix(c, debut) {
        fin.max(fin_d_unix(c, debut))
    } else {
        fin
    };
    (fin > debut).then_some(fin)
}

/// Après `://`, un chemin d'Unix (`file:///data/Mon Disque/x`, ou `\/data\/x`) : ses noms ont des
/// blancs et des signes.
/// Un lecteur (`file:///C:/…`, `file:///c%3A/…`), un serveur (`file:////nas/…`) et la marque d'un
/// dossier du profil (`file:\/\/\/%USERPROFILE%\…`, déjà nettoyé) sont de Windows.
fn un_fichier_d_unix(c: &[char], i: usize) -> bool {
    let barre = i + usize::from(a(c, i) == '\\');
    let nom = barre + 1;
    a(c, barre) == '/' && !separe(a(c, nom)) && !vide(a(c, nom)) && !un_nom_de_windows(c, nom)
}

/// L'adresse commencée à `debut` est-elle celle d'un fichier de Windows (`file:///C:/Users/exemple`) ?
pub(super) fn un_fichier_de_windows(c: &[char], debut: usize) -> bool {
    apres_le_protocole(c, debut).is_some_and(|d| un_nom_de_windows(c, tant_que(c, d, separe)))
}

/// Un lecteur, écrit ou en code, ou la marque d'un dossier du profil.
fn un_nom_de_windows(c: &[char], nom: usize) -> bool {
    let code = a(c, nom).is_ascii_alphabetic() && suit_mot(c, nom + 1, "%3a").is_some();
    let marque = DossierDuProfil::TOUS
        .into_iter()
        .any(|d| ecrit(c, nom, d.marque()));
    lecteur(c, nom) || code || marque
}

/// Où finit une adresse Web : la ponctuation de la phrase n'en est pas.
fn fin_d_adresse(c: &[char], i: usize) -> usize {
    let mut fin = tant_que(c, i, |x| !x.is_whitespace() && !r#""<>«»"#.contains(x));
    while fin > i && ".,;:!?)]}'".contains(avant(c, fin)) {
        fin -= 1;
    }
    fin
}

/// Ce qui peut faire la partie d'un courriel avant `@`.
fn de_courriel(x: char) -> bool {
    lettre(x) || "!#$&'*+-.^_~%".contains(x)
}

/// `nom@site` : dans le doute, même sans point après `@` ; et ce qui suit `@` si la partie d'avant
/// est entre guillemets.
fn courriel(c: &[char], i: usize) -> Option<usize> {
    if de_courriel(avant(c, i)) {
        return None;
    }
    let arobase = tant_que(c, i, de_courriel);
    if a(c, arobase) != '@' {
        return None;
    }
    let domaine = arobase + 1;
    let mut fin = tant_que(c, domaine, |x| lettre(x) || matches!(x, '.' | '-' | '_'));
    while fin > domaine && !lettre(avant(c, fin)) {
        fin -= 1;
    }
    let pointe = entre(c, domaine, fin).contains(&'.');
    (fin > domaine && (arobase > i || pointe)).then_some(fin)
}

/// Un nom de site (`www.…`, `poste.local`), son port et sa page avec.
fn site(c: &[char], i: usize) -> Option<usize> {
    let de_site = |x: char| lettre(x) || matches!(x, '.' | '-' | '_');
    if de_site(avant(c, i)) {
        return None;
    }
    let mut fin = tant_que(c, i, de_site);
    while fin > i && !lettre(avant(c, fin)) {
        fin -= 1;
    }
    let mot: String = entre(c, i, fin).iter().flat_map(|x| x.to_lowercase()).collect();
    let (nom, domaine) = mot.rsplit_once('.')?;
    let reconnu = mot.starts_with("www.") || DOMAINES.contains(&domaine);
    if !reconnu || !nom.contains(lettre) {
        return None;
    }
    Some(match a(c, fin) {
        ':' | '/' => fin_d_adresse(c, fin).max(fin),
        _ => fin,
    })
}

// ---------------------------------------------------------------------------------------------
// Adresses matérielles

/// `AA:BB:CC:DD:EE:FF` et ses écritures courantes ([`paires`], [`groupes`]).
fn materielle(c: &[char], i: usize) -> Option<usize> {
    if !hexa(a(c, i)) {
        return None;
    }
    paires(c, i).or_else(|| if lettre(avant(c, i)) { None } else { groupes(c, i) })
}

/// Au moins six paires hexadécimales et le même signe entre elles. `:` et `-` : même collées à un
/// mot ; les autres signes, seulement en mot entier (et avec une lettre si ce signe est un blanc, pour
/// des nombres qui se suivent). Des blancs de la ligne, de toutes sortes et autant qu'il y en a, comptent pour un
/// même signe : `AA BB`, `AA\tBB`, `AA  BB`.
fn paires(c: &[char], i: usize) -> Option<usize> {
    let signe = depart_de_paires(c, i)?;
    let (fin, lues) = suite_de_paires(c, i, signe);
    if lues < OCTETS {
        return None;
    }
    let en_mot = !lettre(avant(c, i));
    let avec_lettre = entre(c, i, fin).iter().any(|x| x.is_ascii_alphabetic());
    let sur = match signe {
        ':' | '-' => true,
        _ if blanc_de_ligne(signe) => en_mot && avec_lettre,
        _ => en_mot,
    };
    sur.then_some(fin)
}

/// Le signe qui suit la paire écrite à `i`, si une suite de paires peut commencer là. En blancs,
/// pas derrière une paire toute en chiffres elle-même derrière un blanc : la suite qui commence à
/// cette paire-là contient celle-ci, et n'a rien trouvé (sans quoi elle l'aurait remplacée) ;
/// recommencer ici relirait toute la suite, à chaque paire d'un vidage d'octets (`00 00 00 …`).
/// Collée à cette paire, celle-ci n'est pas en mot entier : elle ne trouverait rien non plus.
fn depart_de_paires(c: &[char], i: usize) -> Option<char> {
    let signe = a(c, i + 2);
    let blanc = blanc_de_ligne(signe);
    if !(blanc || matches!(signe, ':' | '-' | '.' | '_')) || !(hexa(a(c, i)) && hexa(a(c, i + 1))) {
        return None;
    }
    let mut paire = i;
    while blanc_de_ligne(avant(c, paire)) {
        paire -= 1;
    }
    let deja_lue = avant(c, paire).is_ascii_digit()
        && avant(c, paire - 1).is_ascii_digit()
        && blanc_de_ligne(avant(c, paire - 2));
    (!(blanc && deja_lue)).then_some(signe)
}

/// Où finit la suite de paires qui commence à `i`, séparées par `signe`, et combien elle en compte.
fn suite_de_paires(c: &[char], i: usize, signe: char) -> (usize, usize) {
    let apres_le_signe = |j: usize| {
        if blanc_de_ligne(signe) {
            tant_que(c, j, blanc_de_ligne)
        } else {
            j + usize::from(a(c, j) == signe)
        }
    };
    let (mut fin, mut lues) = (i + 2, 1);
    loop {
        let paire = apres_le_signe(fin);
        // La paire qui finit l'adresse, même collée au mot suivant (`AA BB CC DD EE FFlu`).
        let derniere = lues + 1 == OCTETS;
        let collee = !derniere && colle(signe, a(c, paire + 2));
        if paire == fin || !(hexa(a(c, paire)) && hexa(a(c, paire + 1))) || collee {
            break;
        }
        (fin, lues) = (paire + 2, lues + 1);
    }
    (fin, lues)
}

/// Une paire suivie d'une lettre n'en est pas une, sauf entre `:` ou `-`.
fn colle(signe: char, apres: char) -> bool {
    !matches!(signe, ':' | '-') && lettre(apres)
}

/// `aabb.ccdd.eeff`, `aabbcc-ddeeff`, ou six groupes sans leurs zéros (`0:1b:2c:3:4:5`).
fn groupes(c: &[char], i: usize) -> Option<usize> {
    let (mut fin, mut tailles) = (i, Vec::new());
    let signe = a(c, tant_que(c, i, hexa));
    while tailles.len() < 8 {
        let j = tant_que(c, fin, hexa);
        // Un groupe plus long n'est pas d'une adresse (et une longue suite se relirait sans fin).
        // Jamais vide : `groupes` commence sur un chiffre, et ne continue que devant un autre.
        if j - fin > 6 || lettre(a(c, j)) {
            return None;
        }
        tailles.push(j - fin);
        fin = j;
        if a(c, j) != signe || !hexa(a(c, j + 1)) {
            break;
        }
        fin += 1;
    }
    let chiffres = entre(c, i, fin).iter().any(char::is_ascii_digit);
    let connu = match signe {
        ':' if tailles.len() == OCTETS && tailles.iter().all(|t| *t <= 2) => true,
        ':' | '-' | '.' => tailles == [4, 4, 4] || (tailles == [6, 6] && chiffres),
        _ => false,
    };
    connu.then_some(fin)
}

// ---------------------------------------------------------------------------------------------
// Adresses IP

/// Quatre nombres et plus séparés par des points, leur port avec. Derrière un mot et son point
/// (`objet.1.2.3.4`), c'est la suite d'un autre nom.
fn ipv4(c: &[char], i: usize) -> Option<usize> {
    let x = avant(c, i);
    let suite_d_un_nom = x == '.' && lettre(avant(c, i - 1));
    if x.is_ascii_digit() || suite_d_un_nom || !a(c, i).is_ascii_digit() {
        return None;
    }
    let mut fin = tant_que(c, i, |x| x.is_ascii_digit() || x == '.');
    while avant(c, fin) == '.' {
        fin -= 1;
    }
    let nombres: Vec<usize> = entre(c, i, fin).split(|x| *x == '.').map(<[char]>::len).collect();
    if nombres.len() < 4 || nombres.contains(&0) {
        return None;
    }
    Some(suite_d_ip(c, fin))
}

/// `:8080`, `/24` ou `%eth0` derrière une adresse IP.
fn suite_d_ip(c: &[char], fin: usize) -> usize {
    let suite = match a(c, fin) {
        ':' | '/' => tant_que(c, fin + 1, |x| x.is_ascii_digit()),
        '%' => tant_que(c, fin + 1, lettre),
        _ => return fin,
    };
    if suite > fin + 1 { suite } else { fin }
}

/// `2001:db8::1`, `::1`, huit groupes, ou avec une IPv4 au bout.
fn ipv6(c: &[char], i: usize) -> Option<usize> {
    let x = a(c, i);
    if lettre(avant(c, i)) || !(hexa(x) || (x == ':' && a(c, i + 1) == ':' && avant(c, i) != ':')) {
        return None;
    }
    let mut fin = (i..=i + IPV6_MAX).find(|j| !hexa(a(c, *j)) && a(c, *j) != ':')?;
    // La ponctuation de la phrase (`fe80::1: absent`).
    if avant(c, fin) == ':' && avant(c, fin - 1) != ':' {
        fin -= 1;
    }
    let texte: String = entre(c, i, fin).iter().collect();
    let avec_ipv4 = a(c, fin) == '.';
    // Collée au mot suivant (`2001:db8::1lu`), avec un chiffre ; sans lui, c'est du code (`fa::de`).
    if lettre(a(c, fin)) && !avec_ipv4 && !texte.contains(|x: char| x.is_ascii_digit()) {
        return None;
    }
    let groupes: Vec<&str> = texte.split(':').filter(|g| !g.is_empty()).collect();
    let abrege =
        texte.matches("::").count() == 1 && !texte.contains(":::") && (1..=8).contains(&groupes.len());
    if groupes.iter().any(|g| g.len() > 4) || !(abrege || (groupes.len() == 8 && !texte.contains("::"))) {
        return None;
    }
    if avec_ipv4 {
        let dernier = fin - groupes.last().map_or(0, |g| g.len());
        return ipv4(c, dernier).or(Some(fin));
    }
    Some(suite_d_ip(c, fin))
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Une ligne de paires toutes en chiffres, séparées par des blancs (un vidage d'octets, sans
    /// lettre : jamais une adresse) : la suite n'est lue en entier que depuis ses deux premières
    /// paires, pas depuis chacune. Le nombre de paires lues croît comme la ligne, pas comme son
    /// carré.
    #[test]
    fn un_vidage_d_octets_n_est_lu_que_deux_fois() {
        for motif in ["00 ", "12  ", "00\t", "99\u{a0}"] {
            let combien = 4000;
            let c: Vec<char> = motif.repeat(combien).chars().collect();
            let lues: usize = (0..c.len())
                .filter_map(|i| depart_de_paires(&c, i).map(|signe| suite_de_paires(&c, i, signe).1))
                .sum();
            assert_eq!(lues, 2 * combien - 1, "{motif:?}");
            assert!((0..c.len()).all(|i| paires(&c, i).is_none()));
        }
    }

    /// Derrière une paire qui a une lettre, ou qui n'est pas derrière un blanc, on recommence :
    /// la suite d'avant n'a pas été lue (elle est collée à un mot) ou elle aurait été remplacée.
    #[test]
    fn un_depart_n_est_saute_que_derriere_une_paire_de_chiffres_lue() {
        let c: Vec<char> = "x00 11 22 33 44 55 66 a0 b1 c2 d3 e4 f5".chars().collect();
        assert_eq!(depart_de_paires(&c, 1), Some(' '));
        assert_eq!(depart_de_paires(&c, 4), Some(' '));
        assert_eq!(depart_de_paires(&c, 7), None);
        assert_eq!(depart_de_paires(&c, 22), None);
        assert_eq!(depart_de_paires(&c, 25), Some(' '));
        assert_eq!(depart_de_paires(&c, 28), Some(' '));
        assert_eq!(paires(&c, 4), Some(c.len()));
        assert_eq!(paires(&c, 28), None);
        // Sans blanc, toujours.
        let c: Vec<char> = " 00:11:22".chars().collect();
        assert_eq!(depart_de_paires(&c, 4), Some(':'));
    }
}
