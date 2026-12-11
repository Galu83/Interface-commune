//! Les filets de compatibilité (C-114) : ce que chacun des trois logiciels prend de la
//! bibliothèque, relevé dans leur code le 24 nov. 2026 (KVMSoft, PowerPeek, Vocalis),
//! complété le 25 nov. avec les usages de KVMSoft et de PowerPeek sur la rev e077572.
//!
//! Chaque module reprend :
//! - tous les chemins que le logiciel importe ou écrit en entier (`use … as _` : le chemin doit
//!   exister) ;
//! - la signature de chaque fonction libre qu'il appelle (un pointeur de fonction typé) ;
//! - les méthodes des traits qu'il remplace, avec leur signature exacte.
//!
//! Si un de ces essais ne compile plus, le logiciel ne compilera plus non plus en changeant
//! seulement son `rev` : le changement d'API doit alors être écrit dans `MIGRATION.md` et
//! dans le plan de la refonte, avec la façon de mettre le logiciel à jour.
//!
//! Le relevé se refait à chaque nouvel import dans un logiciel ; l'API entière de `main`, prise ou
//! non par un logiciel, est dans `compatibilite/api`. Ces modules ne vérifient que
//! les noms et les types, pas le comportement (les autres essais s'en chargent).
#![cfg(windows)]
#![allow(
    unused_imports,
    reason = "chaque chemin importé sert seulement à vérifier qu'il existe encore"
)]
#![allow(
    clippy::type_complexity,
    reason = "les signatures vérifiées sont recopiées telles quelles, sans alias"
)]
#![allow(
    clippy::let_underscore_must_use,
    reason = "un `let _` n'y sert qu'à vérifier un type : rien n'est lancé"
)]

use interface_commune::Identite;

/// Une identité inventée, la même pour les trois.
fn identite() -> Identite {
    Identite {
        nom: "Imité".into(),
        version: "0.0.1".into(),
        licence: "MIT".into(),
        description: "Un logiciel inventé pour les essais de compatibilité.".into(),
        icone: |_, _| Vec::new(),
        logo: None,
    }
}

// Un fichier par logiciel.
#[path = "compatibilite/kvmsoft.rs"]
mod kvmsoft;
#[path = "compatibilite/powerpeek.rs"]
mod powerpeek;
#[path = "compatibilite/vocalis.rs"]
mod vocalis;

// Toute l'API de `main` (`api`), puis ce que le report de `main` a ajouté, un fichier par sujet.
mod compatibilite {
    mod api;
    mod autres_fenetres;
    mod ecrans_pas_vus;
    mod presse_papiers;
    mod repos;
    mod signaler;
    mod volet;
}
