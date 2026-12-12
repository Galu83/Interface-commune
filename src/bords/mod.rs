//! Les bords Windows (ORGANIGRAMME.md, §3.3 et §10) : le seul endroit où `unsafe` est permis,
//! chaque appel commenté. Les blocs J à O y entrent un à un (PLAN-REFONTE.md, §2) ; leurs types
//! publics restent repris à leurs chemins d'aujourd'hui.
//!
//! - `fenetres` : les boucles des fenêtres, le volet, les Paramètres, les autres fenêtres
//!   (bloc J) ;
//! - `icone` : les icônes près de l'horloge, `horloge::Horloge` et `zone::Zone` (bloc M) ;
//! - `garde` : une panique ne traverse jamais une procédure que Windows appelle ;
//! - `ignorer` : un résultat lâché exprès, avec la raison ;
//! - `lanceur` : le seul lanceur de fils, qui note au journal un lancement refusé ;
//! - `poste` : le guichet des messages de Windows (`horloge::Poste`, bloc K) ;
//! - `presse_papiers` : le copier-coller des champs (C-142) ;
//! - `reprise` : le dessin des fenêtres attend la fin d'un réveil de Windows ;
//! - `signe` : le signe de vie du fil des fenêtres, sans image (C-132) ;
//! - `sonde` : la sonde des fils, le chien de garde et le journal (bloc O) ;
//! - `systeme` : fenêtres, écran, échelle, thème, polices, sélecteur de dossier (bloc L) ;
//! - `unique` : une seule copie du logiciel (bloc N) ;
//! - `verification` : chaque caractère affiché existe dans les polices de Windows (bloc L) ;
//! - `verrou` : le seul mécanisme de verrou, qui reprend un verrou empoisonné.

/// Le dossier d'essai à soi, effacé même en échec : le même que celui des essais de `tests/`.
#[cfg(test)]
#[path = "../../tests/commun/garde.rs"]
pub(crate) mod dossier_d_essai;
pub(crate) mod fenetres;
#[cfg(windows)]
pub(crate) mod garde;
#[cfg(windows)]
pub(crate) mod icone;
pub(crate) mod ignorer;
pub(crate) mod lanceur;
#[cfg(windows)]
pub(crate) mod poste;
#[cfg(windows)]
pub(crate) mod presse_papiers;
pub(crate) mod reprise;
#[cfg(windows)]
pub(crate) mod signe;
pub(crate) mod sonde;
pub(crate) mod systeme;
pub(crate) mod unique;
pub(crate) mod verification;
pub(crate) mod verrou;
