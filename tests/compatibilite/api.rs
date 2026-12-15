//! Toute l'API publique de `main`, nom par nom (C-114), relevée le 11 déc. 2026 par la
//! documentation de Rust (`rustdoc`, sortie JSON) de ses sources : chaque module, fonction,
//! méthode, type, champ, variante, constante et trait, à chacun de ses chemins, avec sa signature.
//! S'y ajoutent les noms que `main` n'avait pas. Manquent, exprès, les deux méthodes de `Logiciel`
//! que la refonte retire (`docs/PLAN-REFONTE.md`, §4), `dessiner_rapides` et `largeur_rapides`, et
//! les noms rendus internes (`docs/MIGRATION.md`, « Les noms rendus internes »).
//!
//! Comment chaque nom est vérifié (rien n'est exécuté, tout est dans les types) :
//! - une fonction, une méthode : rangée dans un pointeur de fonction de sa signature ;
//! - une structure : défaite champ par champ ; sans `..`, un champ de plus se verrait aussi, parce
//!   qu'il empêcherait un logiciel de l'écrire en entier ;
//! - une énumération : un `match` sans `_`, avec ce que porte chaque variante ;
//! - un type à deux chemins : le même aux deux.
//!
//! Un nom retiré exprès (`docs/PLAN-REFONTE.md`, §4, ligne 1) perd ici sa ligne dans le même commit.

mod l_icone_et_windows;
mod la_racine;
mod le_dessin;
mod le_volet;
mod les_fenetres;
mod les_generiques;
mod les_menus;
mod les_parametres;
mod les_toutes_faites;
mod les_traits;
