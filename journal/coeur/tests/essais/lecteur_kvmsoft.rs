//! Le lecteur strict des déclarations de KVMSoft (`crates/journaux_partages/src/json.rs`, branche
//! `claude/journaux-partages`, 10 déc. 2026), recopié tel quel sauf son type d'erreur : si l'essai
//! croisé casse, c'est notre écriture qui ne suit plus le contrat. À confirmer quand KVMSoft l'aura
//! intégré.

use std::iter::Peekable;
use std::str::Chars;

/// La seule version de la déclaration connue.
const VERSION: &str = "1";

/// Le chemin que déclare un logiciel : `{"version": 1, "journal": "<chemin>"}`. Il n'est pas
/// encore jugé.
pub fn lire_declaration(octets: &[u8]) -> Option<String> {
    std::str::from_utf8(octets)
        .ok()
        .and_then(|texte| Lecteur(texte.trim_start_matches('\u{feff}').chars().peekable()).declaration())
}

/// La lecture, caractère par caractère ; `None` : pas la forme attendue.
struct Lecteur<'a>(Peekable<Chars<'a>>);

impl Lecteur<'_> {
    fn declaration(&mut self) -> Option<String> {
        let (mut version, mut journal) = (false, None);
        self.signe('{')?;
        loop {
            self.blancs();
            let cle = self.chaine()?;
            self.signe(':')?;
            self.blancs();
            match cle.as_str() {
                "version" if !version => {
                    self.version()?;
                    version = true;
                }
                "journal" if journal.is_none() => journal = Some(self.chaine()?),
                _ => return None,
            }
            self.blancs();
            match self.0.next()? {
                ',' => {}
                '}' => break,
                _ => return None,
            }
        }
        self.blancs();
        if self.0.next().is_some() || !version {
            return None;
        }
        journal
    }

    fn blancs(&mut self) {
        while self
            .0
            .next_if(|c| matches!(c, ' ' | '\t' | '\r' | '\n'))
            .is_some()
        {}
    }

    fn signe(&mut self, attendu: char) -> Option<()> {
        self.blancs();
        self.0.next_if_eq(&attendu).map(|_| ())
    }

    fn version(&mut self) -> Option<()> {
        let mut nombre = String::new();
        while let Some(c) = self
            .0
            .next_if(|c| !matches!(c, ',' | '}' | ' ' | '\t' | '\r' | '\n'))
        {
            nombre.push(c);
        }
        (nombre == VERSION).then_some(())
    }

    fn chaine(&mut self) -> Option<String> {
        self.0.next_if_eq(&'"')?;
        let mut s = String::new();
        loop {
            match self.0.next()? {
                '"' => return Some(s),
                '\\' => s.push(self.echappe()?),
                c if c < ' ' => return None,
                c => s.push(c),
            }
        }
    }

    fn echappe(&mut self) -> Option<char> {
        Some(match self.0.next()? {
            '"' => '"',
            '\\' => '\\',
            '/' => '/',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => return self.unicode(),
            _ => return None,
        })
    }

    /// `\uXXXX`, ou une paire `\uD8XX\uDCXX` ; une moitié seule est refusée.
    fn unicode(&mut self) -> Option<char> {
        let haut = self.quatre()?;
        if !(0xD800..0xDC00).contains(&haut) {
            return char::from_u32(haut);
        }
        self.0.next_if_eq(&'\\')?;
        self.0.next_if_eq(&'u')?;
        let bas = self.quatre()?;
        (0xDC00..0xE000)
            .contains(&bas)
            .then(|| 0x10000 + ((haut - 0xD800) << 10) + (bas - 0xDC00))
            .and_then(char::from_u32)
    }

    fn quatre(&mut self) -> Option<u32> {
        let mut n = 0;
        for _ in 0..4 {
            n = n * 16 + self.0.next()?.to_digit(16)?;
        }
        Some(n)
    }
}
