//! La déclaration : le petit fichier qui dit où est le journal (contrat `JOURNAUX_PARTAGES` de
//! KVMSoft, dans sa version [`VERSION`] : `{"version":…,"journal":"<chemin complet>"}`). Ici, ce
//! qu'elle contient et quand elle a le droit d'exister ; le fichier est écrit par le bord.

use crate::texte::separe;

/// La taille la plus grande d'une déclaration, en octets.
pub const DECLARATION_MAX: usize = 4096;

/// Le dossier des déclarations (contrat `JOURNAUX_PARTAGES`), sous le dossier local du profil : la
/// seule écriture de son nom.
pub const DOSSIER: &str = "JournauxPartages";

/// La version du contrat que suit la déclaration écrite ici.
pub const VERSION: u32 = 1;

/// La déclaration déjà là.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presente<'a> {
    /// Il n'y en a pas.
    Non,
    /// Son contenu.
    Oui(&'a str),
    /// Windows refuse de la lire, ou ce n'est pas du texte.
    Illisible,
}

/// Ce qui décide d'une déclaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Situation<'a> {
    /// Le logiciel en veut une.
    pub voulue: bool,
    /// Ce lancement est le principal : les autres n'y touchent pas.
    pub principal: bool,
    /// Le logiciel est installé (une copie d'essai ne se déclare pas).
    pub installe: bool,
    /// Le mode détaillé est allumé.
    pub detaille: bool,
    /// Le journal est à nous : toutes ses lignes ont été nettoyées.
    pub a_nous: bool,
    /// Le chemin complet du journal ; `None` s'il n'est pas de l'Unicode.
    pub chemin: Option<&'a str>,
    /// La déclaration déjà là.
    pub presente: Presente<'a>,
}

/// Que faire de la déclaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// L'écrire, d'un seul coup.
    Poser(String),
    /// L'effacer.
    Retirer,
    /// N'y pas toucher.
    Laisser,
}

/// Que faire de la déclaration. Au moindre doute sur le journal, pas de déclaration ; celle d'un
/// autre dossier n'est jamais retirée.
pub fn decider(s: Situation<'_>) -> Decision {
    if !s.principal {
        return Decision::Laisser;
    }
    let permise = s.voulue && s.installe && s.a_nous && !s.detaille;
    match (s.chemin.filter(|_| permise).and_then(contenu), s.presente) {
        (Some(texte), Presente::Oui(deja)) if texte == deja => Decision::Laisser,
        (Some(texte), _) => Decision::Poser(texte),
        (None, Presente::Non) => Decision::Laisser,
        // Illisible, elle ne sert à personne.
        (None, Presente::Illisible) => Decision::Retirer,
        (None, Presente::Oui(deja)) => match (journal_declare(deja), s.chemin) {
            (Some(journal), Some(ici)) if meme_chemin(&journal, ici) => Decision::Retirer,
            (Some(_), _) => Decision::Laisser,
            (None, _) => Decision::Retirer,
        },
    }
}

/// Ce que contient la déclaration de ce journal ; `None` si elle dépasse [`DECLARATION_MAX`].
pub fn contenu(chemin: &str) -> Option<String> {
    let mut cite = String::with_capacity(chemin.len() * 2);
    for x in chemin.chars() {
        match x {
            '"' | '\\' => cite.extend(['\\', x]),
            x if x < ' ' => cite.push_str(&format!("\\u{:04x}", u32::from(x))),
            x => cite.push(x),
        }
    }
    let texte = format!(r#"{{"version":{VERSION},"journal":"{cite}"}}"#);
    (texte.len() <= DECLARATION_MAX).then_some(texte)
}

/// Le journal que désigne une déclaration, quelle que soit la version qui l'a écrite ; `None` si
/// elle est illisible.
pub fn journal_declare(texte: &str) -> Option<String> {
    let (_, reste) = texte.split_once(r#""journal""#)?;
    let mut lettres = reste
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?
        .chars();
    let mut chemin = String::new();
    loop {
        match lettres.next()? {
            '"' => return Some(chemin),
            '\\' => chemin.push(match lettres.next()? {
                'u' => {
                    let code: String = lettres.by_ref().take(4).collect();
                    // Une moitié de lettre rare : sans importance pour une comparaison.
                    char::from_u32(u32::from_str_radix(&code, 16).ok()?).unwrap_or('\u{FFFD}')
                }
                x => x,
            }),
            x => chemin.push(x),
        }
    }
}

/// Deux écritures d'un même chemin : Windows ne distingue ni la casse, ni `\` de `/`.
fn meme_chemin(un: &str, deux: &str) -> bool {
    let plie = |t: &str| -> String {
        t.chars()
            .flat_map(char::to_lowercase)
            .map(|x| if separe(x) { '\\' } else { x })
            .collect()
    };
    plie(un) == plie(deux)
}
