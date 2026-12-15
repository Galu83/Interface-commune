//! La ligne du journal : `AAAA-MM-JJ HH:MM:SS,mmm [NIVEAU] auteur : message`, composée d'un
//! message nettoyé, et relue. Une ligne qui ne se relit pas n'est pas à nous.

use std::fmt;

use crate::nettoyage::Nettoye;
use crate::texte::couper;

/// La ligne la plus longue, en caractères.
pub const LIGNE_MAX: usize = 16_000;

/// Le nom d'auteur le plus long.
const AUTEUR_MAX: usize = 64;

/// La version du format du journal, écrite sur sa première ligne.
pub const FORMAT: u32 = 1;

/// Une heure locale déjà décomposée : elle est donnée, jamais lue ici.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Heure {
    annee: u16,
    mois: u8,
    jour: u8,
    heure: u8,
    minute: u8,
    seconde: u8,
    milli: u16,
}

impl Heure {
    /// Celle d'une ligne dont l'heure n'a pas pu être lue.
    pub const INCONNUE: Self = Self {
        annee: 1970,
        mois: 1,
        jour: 1,
        heure: 0,
        minute: 0,
        seconde: 0,
        milli: 0,
    };

    /// L'heure dont voici les morceaux ; `None` si l'un d'eux est impossible.
    pub fn new(
        annee: u16,
        mois: u8,
        jour: u8,
        heure: u8,
        minute: u8,
        seconde: u8,
        milli: u16,
    ) -> Option<Self> {
        let possible = annee <= 9999
            && (1..=12).contains(&mois)
            && (1..=31).contains(&jour)
            && heure < 24
            && minute < 60
            && seconde < 60
            && milli < 1000;
        possible.then_some(Self {
            annee,
            mois,
            jour,
            heure,
            minute,
            seconde,
            milli,
        })
    }

    /// Les secondes depuis un jour fixe : seule la différence entre deux heures a un sens.
    pub(crate) fn secondes(&self) -> i64 {
        // Le nombre de jours du calendrier (algorithme de Howard Hinnant) : l'année commence en
        // mars, pour que le 29 février soit son dernier jour.
        let (mois, jour) = (i64::from(self.mois), i64::from(self.jour));
        let annee = i64::from(self.annee) - i64::from(mois <= 2);
        let rang = (153 * ((mois + 9) % 12) + 2) / 5 + jour;
        let jours = 365 * annee + annee.div_euclid(4) - annee.div_euclid(100) + annee.div_euclid(400) + rang;
        jours * 86_400 + i64::from(self.heure) * 3600 + i64::from(self.minute) * 60 + i64::from(self.seconde)
    }
}

impl fmt::Display for Heure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            annee,
            mois,
            jour,
            heure,
            minute,
            seconde,
            milli,
        } = self;
        write!(
            f,
            "{annee:04}-{mois:02}-{jour:02} {heure:02}:{minute:02}:{seconde:02},{milli:03}"
        )
    }
}

/// L'importance d'une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NiveauDeLigne {
    /// Ce qui arrive d'ordinaire.
    Info,
    /// Quelque chose d'anormal, sans gravité.
    Attention,
    /// Quelque chose n'a pas marché.
    Erreur,
}

impl NiveauDeLigne {
    /// Tous les niveaux.
    pub const TOUS: [Self; 3] = [Self::Info, Self::Attention, Self::Erreur];

    /// Son nom dans la ligne.
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Attention => "ATTENTION",
            Self::Erreur => "ERREUR",
        }
    }
}

/// Une ligne relue, en morceaux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDuJournal<'a> {
    /// Quand.
    pub heure: Heure,
    /// Son importance.
    pub niveau: NiveauDeLigne,
    /// La partie du logiciel qui l'a notée.
    pub auteur: &'a str,
    /// Ce qu'elle dit.
    pub message: &'a str,
}

/// La ligne à écrire, sans sa fin de ligne : les retours du message deviennent ` / `. `auteur`
/// est un nom fixe du code (il ne passe pas au nettoyage, d'où `'static`) ; une lettre qui ne
/// convient pas devient `-`.
pub fn composer(heure: Heure, niveau: NiveauDeLigne, auteur: &'static str, message: &Nettoye) -> String {
    let auteur: String = auteur
        .chars()
        .take(AUTEUR_MAX)
        .map(|x| if d_auteur(x) { x } else { '-' })
        .collect();
    let auteur = if auteur.is_empty() { "-" } else { &auteur };
    let message = une_ligne(message.texte());
    couper(
        &format!("{heure} [{}] {auteur} : {message}", niveau.nom()),
        LIGNE_MAX,
    )
}

/// Les morceaux d'une ligne (sans sa fin de ligne) ; `None` si elle n'est pas de cette forme.
pub fn relire(ligne: &str) -> Option<LigneDuJournal<'_>> {
    if ligne.chars().nth(LIGNE_MAX).is_some() || ligne.chars().any(char::is_control) {
        return None;
    }
    let (annee, reste) = nombre(ligne, 4, "-")?;
    let (mois, reste) = nombre(reste, 2, "-")?;
    let (jour, reste) = nombre(reste, 2, " ")?;
    let (heure, reste) = nombre(reste, 2, ":")?;
    let (minute, reste) = nombre(reste, 2, ":")?;
    let (seconde, reste) = nombre(reste, 2, ",")?;
    let (milli, reste) = nombre(reste, 3, " [")?;
    let octet = |n: u16| u8::try_from(n).ok();
    let heure = Heure::new(
        annee,
        octet(mois)?,
        octet(jour)?,
        octet(heure)?,
        octet(minute)?,
        octet(seconde)?,
        milli,
    )?;
    let (nom, reste) = reste.split_once("] ")?;
    let niveau = NiveauDeLigne::TOUS.into_iter().find(|n| n.nom() == nom)?;
    let (auteur, message) = reste.split_once(" : ")?;
    let bon = !auteur.is_empty() && auteur.len() <= AUTEUR_MAX && auteur.chars().all(d_auteur);
    bon.then_some(LigneDuJournal {
        heure,
        niveau,
        auteur,
        message,
    })
}

/// La première ligne du journal de ce logiciel.
pub fn en_tete(logiciel: &'static str) -> String {
    format!("Journal de {logiciel}, format {FORMAT}")
}

/// Ce qui peut faire un nom d'auteur.
fn d_auteur(x: char) -> bool {
    x.is_ascii_alphanumeric() || matches!(x, '.' | '_' | '-')
}

/// Le message sur une seule ligne.
fn une_ligne(message: &str) -> String {
    let fin = |x: char| matches!(x, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
    let lignes: Vec<String> = message
        .split(fin)
        .map(|l| l.replace('\t', " ").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    lignes.join(" / ")
}

/// `chiffres` chiffres au début de `texte`, suivis de `apres` : le nombre, et le reste.
fn nombre<'a>(texte: &'a str, chiffres: usize, apres: &str) -> Option<(u16, &'a str)> {
    let (n, reste) = texte.split_at_checked(chiffres)?;
    if !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((n.parse().ok()?, reste.strip_prefix(apres)?))
}
