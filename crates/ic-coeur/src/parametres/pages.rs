//! Les pages des Paramètres : leurs clés, leur ordre, la page demandée sur la ligne de commande
//! (`--parametres <page>`), et les pages qui arrivent après l'ouverture (la page montrée reste
//! si elle existe encore, sinon Général).

use crate::contrat::Page;
use crate::textes::Textes;
use crate::theme::icones;

/// Les clés des pages communes. Toute clé de page y est déclarée, et seulement là : la racine
/// les ré-exporte en entier (`parametres::modele`), sans liste à tenir. Un essai
/// (`chaque_page_commune_a_sa_cle_exportee`) exige autant de clés que de pages dans
/// [`PageCommune::TOUTES`].
pub mod cles {
    /// La clé de la page « Accueil », que le logiciel a ou non.
    pub const ACCUEIL: &str = "accueil";
    /// La clé de la page « Général ».
    pub const GENERAL: &str = "general";
    /// La clé de la page « Mise à jour ».
    pub const MISE_A_JOUR: &str = "mise_a_jour";
    /// La clé de la page « À propos ».
    pub const A_PROPOS: &str = "a_propos";
}

pub use cles::{A_PROPOS, ACCUEIL, GENERAL, MISE_A_JOUR};

/// Une page commune des Paramètres : Général, Mise à jour et À propos, dessinées par la
/// bibliothèque ; l'Accueil, facultatif, dessiné par le logiciel dans son cadre. Toute autre clé
/// est une page du logiciel.
///
/// Une page commune nouvelle : sa variante et sa place dans [`PageCommune::TOUTES`]. Le
/// compilateur demande alors son rang ([`PageCommune::rang`], qui ne compile pas tant qu'elle
/// manque à `TOUTES`), sa clé ([`PageCommune::cle`]), son entrée dans la navigation
/// ([`PageCommune::page`] : titre, icône, mots de recherche) et son dessin (le `match` des
/// Paramètres est complet). [`pages_communes`] et [`navigation`] découlent de `TOUTES` : elles
/// ne peuvent pas l'oublier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageCommune {
    /// L'Accueil ([`ACCUEIL`]).
    Accueil,
    /// Général ([`GENERAL`]).
    General,
    /// Mise à jour ([`MISE_A_JOUR`]).
    MiseAJour,
    /// À propos ([`A_PROPOS`]).
    APropos,
}

impl PageCommune {
    /// Toutes les pages communes, dans l'ordre de la navigation : l'Accueil, facultatif, en
    /// premier ; les autres, toujours montrées, en bas ([`pages_communes`]).
    pub const TOUTES: [PageCommune; 4] = [
        PageCommune::Accueil,
        PageCommune::General,
        PageCommune::MiseAJour,
        PageCommune::APropos,
    ];

    /// Le rang de cette page dans [`PageCommune::TOUTES`], l'ordre de la navigation. Le `match`
    /// est complet : une variante nouvelle ne compile pas sans son bras ; et chaque bras cherche
    /// sa page dans `TOUTES` **à la compilation** (`const`) : une page qui y manque ne compile
    /// pas.
    pub const fn rang(self) -> usize {
        match self {
            PageCommune::Accueil => const { rang_dans_toutes(PageCommune::Accueil) },
            PageCommune::General => const { rang_dans_toutes(PageCommune::General) },
            PageCommune::MiseAJour => const { rang_dans_toutes(PageCommune::MiseAJour) },
            PageCommune::APropos => const { rang_dans_toutes(PageCommune::APropos) },
        }
    }

    /// La clé de cette page.
    pub const fn cle(self) -> &'static str {
        match self {
            PageCommune::Accueil => ACCUEIL,
            PageCommune::General => GENERAL,
            PageCommune::MiseAJour => MISE_A_JOUR,
            PageCommune::APropos => A_PROPOS,
        }
    }

    /// La page commune de cette clé ; `None` : une page du logiciel.
    pub fn de_cle(cle: &str) -> Option<PageCommune> {
        PageCommune::TOUTES.into_iter().find(|p| p.cle() == cle)
    }

    /// Sa page dans la navigation : sa clé, son nom (dans la langue de `t`), son icône et les
    /// mots de recherche de ce qu'elle montre.
    pub fn page(self, t: &Textes) -> Page {
        match self {
            PageCommune::Accueil => Page::new(ACCUEIL, t.accueil, icones::ACCUEIL),
            PageCommune::General => Page::new(GENERAL, t.general, icones::REGLAGES).avec_mots(&[
                t.demarrer_avec_windows,
                t.langue,
                t.notifications,
                t.journal,
                t.ouvrir_le_journal,
                t.effacer_le_journal,
                t.journal_detaille,
                t.remise_a_zero,
                t.retablir,
            ]),
            PageCommune::MiseAJour => {
                Page::new(MISE_A_JOUR, t.mise_a_jour, icones::MISE_A_JOUR).avec_mots(&[
                    t.rechercher_mise_a_jour,
                    t.chercher_mises_a_jour,
                    t.dossier_installateurs,
                    t.installer_maintenant,
                    t.nouveautes,
                ])
            }
            PageCommune::APropos => Page::new(A_PROPOS, t.a_propos, icones::A_PROPOS).avec_mots(&[
                t.version.trim_end_matches("{}").trim(),
                t.licence,
                t.voir_licences,
                t.credits,
            ]),
        }
    }
}

/// La place de `p` dans [`PageCommune::TOUTES`]. Appelée à la compilation par
/// [`PageCommune::rang`] : une page absente de `TOUTES` arrête la compilation.
const fn rang_dans_toutes(p: PageCommune) -> usize {
    let mut reste: &[PageCommune] = &PageCommune::TOUTES;
    let mut rang = 0;
    while let [premiere, suite @ ..] = reste {
        if *premiere as u8 == p as u8 {
            break;
        }
        rang += 1;
        reste = suite;
    }
    assert!(
        rang < PageCommune::TOUTES.len(),
        "une variante de PageCommune manque à PageCommune::TOUTES"
    );
    rang
}

// Pas de doublon dans `TOUTES` : chaque page y est à son rang (vérifié à la compilation).
const _: () = {
    let mut reste: &[PageCommune] = &PageCommune::TOUTES;
    let mut i = 0;
    while let [premiere, suite @ ..] = reste {
        assert!(
            premiere.rang() == i,
            "une page commune est deux fois dans PageCommune::TOUTES"
        );
        i += 1;
        reste = suite;
    }
};

/// Les pages communes toujours en bas de la navigation : toutes celles de
/// [`PageCommune::TOUTES`] sauf la première, l'Accueil (facultatif, en premier :
/// [`page_accueil`]), dans cet ordre. Leur nombre suit `TOUTES` ; le tableau rendu fait partie
/// de l'API (`tests/compatibilite/`).
pub fn pages_communes(t: &Textes) -> [Page; PageCommune::TOUTES.len() - 1] {
    let [_accueil, en_bas @ ..] = PageCommune::TOUTES;
    en_bas.map(|p| p.page(t))
}

/// La page « Accueil », facultative, en premier.
pub fn page_accueil(t: &Textes) -> Page {
    PageCommune::Accueil.page(t)
}

/// Toute la navigation : l'Accueil s'il est voulu, les pages propres au logiciel (sans
/// doublon avec une clé commune), puis Général, Mise à jour, À propos.
pub fn navigation(t: &Textes, accueil: bool, propres: &[Page]) -> Vec<Page> {
    let communes = pages_communes(t);
    let reservee = |c: &str| PageCommune::de_cle(c).is_some();
    let mut v = Vec::new();
    if accueil {
        v.push(page_accueil(t));
    }
    for p in propres {
        if !reservee(&p.cle) && !v.iter().any(|q: &Page| q.cle == p.cle) {
            v.push(p.clone());
        }
    }
    v.extend(communes);
    v
}

/// Ajoute aux pages communes (l'Accueil, Général, Mise à jour, À propos) les mots que le logiciel
/// donne pour ce qu'il y montre à lui (`mots`, par la clé de la page). Les pages propres portent
/// déjà les leurs ([`Page::avec_mots`]).
pub fn ajouter_mots_communs(pages: &mut [Page], mots: impl Fn(&str) -> Vec<String>) {
    for p in pages.iter_mut().filter(|p| PageCommune::de_cle(&p.cle).is_some()) {
        p.mots.extend(mots(&p.cle));
    }
}

/// La ligne de commande demande-t-elle les Paramètres ? `None` : non ; `Some(None)` : oui,
/// sans page ; `Some(Some(clé))` : à cette page (`--parametres <page>`, ou
/// `--parametres=<page>`). Une clé est bornée à 40 caractères simples ; une autre valeur
/// compte comme « sans page ».
pub fn page_demandee<S: AsRef<str>>(args: &[S]) -> Option<Option<String>> {
    let valable = |c: &str| {
        let c = c.trim().to_lowercase();
        (!c.is_empty()
            && c.len() <= 40
            && c.chars()
                .all(|x| x.is_ascii_alphanumeric() || x == '_' || x == '-'))
        .then(|| c.replace('-', "_"))
    };
    let mut i = args.iter().map(AsRef::as_ref);
    while let Some(a) = i.next() {
        if let Some(v) = a.strip_prefix("--parametres=") {
            return Some(valable(v));
        }
        if a == "--parametres" {
            return Some(i.next().filter(|v| !v.starts_with("--")).and_then(valable));
        }
    }
    None
}

/// Le rang de la page de cette clé dans la navigation ; une clé inconnue : la première page.
pub fn rang_de_page(pages: &[Page], cle: Option<&str>) -> usize {
    cle.and_then(|c| rang_de_cle(pages, c)).unwrap_or(0)
}

/// Le rang de la page de cette clé, si elle existe (aller à une page : rien ne bouge sinon).
pub fn rang_de_cle(pages: &[Page], cle: &str) -> Option<usize> {
    pages.iter().position(|p| p.cle == cle)
}

/// Avec quoi la navigation a été faite : l'Accueil et les clés des pages propres. Des pages
/// qui changent (envoyées après l'ouverture) la font refaire ; seules les clés comptent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SuiviNavigation {
    accueil: bool,
    cles: Vec<String>,
}

impl SuiviNavigation {
    /// La navigation vient d'être faite avec ces pages.
    pub fn de(accueil: bool, propres: &[Page]) -> SuiviNavigation {
        SuiviNavigation {
            accueil,
            cles: propres.iter().map(|p| p.cle.clone()).collect(),
        }
    }

    /// Les mêmes pages qu'à la dernière fois (mêmes clés, dans le même ordre) ?
    pub fn memes_pages(&self, accueil: bool, propres: &[Page]) -> bool {
        self.accueil == accueil
            && self.cles.len() == propres.len()
            && self.cles.iter().zip(propres).all(|(a, p)| *a == p.cle)
    }
}

/// Ce que devient la page montrée quand la navigation est refaite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSuivie {
    /// Elle existe encore, à ce rang : la sous-page et la recherche restent.
    Gardee(usize),
    /// Elle a disparu : Général (ce rang), sans sous-page ni recherche.
    Perdue(usize),
}

/// La page de clé `cle` dans la nouvelle navigation `pages`.
pub fn page_suivie(pages: &[Page], cle: &str) -> PageSuivie {
    match rang_de_cle(pages, cle) {
        Some(i) => PageSuivie::Gardee(i),
        None => PageSuivie::Perdue(rang_de_page(pages, Some(GENERAL))),
    }
}
