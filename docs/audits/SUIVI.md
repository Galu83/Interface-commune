# Suivi des défauts d'audit

Un défaut se ferme seulement à l'audit de suivi (méthode, §4 bis), jamais par l'Atelier.
L'Atelier note dans « État » ce qui a été fait (commit) ; l'auditeur de suivi écrit « fermé »,
« en partie » ou « non ».

## Audit complet du 12 décembre 2026 (`refonte` cc3c646) : pas à la hauteur

Rapport : `docs/audits/2026-12-12.md`. 38 défauts ; bloquants : A12-1, A12-2, A12-3, A12-18.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12-1 | E1, bloquant | — | `refonte` n'est pas recalée sur `main` | corrigé (f336c78), à confirmer |
| A12-2 | E3, bloquant ; critère 6 | — | `docs/SECURITE.md` manque | corrigé (e0dd9c7, 929ff1d, 78a4fee), à confirmer |
| A12-3 | E4, bloquant | — | Aucun budget de sobriété mesuré | corrigé (c987df1, 394c4a6), à confirmer |
| A12-4 | majeur, critères 2 et 6 | racine | La règle de reprise après une fenêtre perdue est écrite deux fois | corrigé (5e0f4c1), à confirmer |
| A12-5 | majeur, critère 4 | racine | Le pied du volet ne demande pas la confirmation | corrigé (90a23bc), à confirmer |
| A12-6 | moyen, critère 1 | racine | Plus de trois types publics du même nom | corrigé (feadfde à 5f0d0fa), à confirmer |
| A12-7 | moyen, critère 1 | racine | Commentaires devenus faux | corrigé (60d6449), à confirmer |
| A12-8 | moyen, critère 2 | racine | Des durées et des décisions du produit vivent dans les bords et le dessin | corrigé (a544bc0 à 2dbc0e6, c2da4fe, 44527ba), à confirmer |
| A12-9 | moyen, critère 2 | racine | Le dessin prend une fonction par la façade des bords | corrigé (60d6449), à confirmer |
| A12-10 | moyen, critère 3 | racine | Le seuil de 3 s du chien des créations en deux copies | corrigé (329f766), à confirmer |
| A12-11 | moyen, critères 3 et 5a | racine | Pas de lanceur de fils unique | corrigé (9452417), à confirmer |
| A12-12 | moyen, critère 3 | racine | Mesures et nombres en dur dans le dessin, alors que le plan veut une seule copie | corrigé (8f80a5e), à confirmer |
| A12-13 | moyen, critère 5a | racine | Des résultats lâchés hors de `ignorer` | corrigé (c0464b7), à confirmer |
| A12-14 | moyen, critères 5a et 6 | racine | Un verrou tenu pendant un appel à egui, contre l'organigramme (§6) | corrigé (60d6449), à confirmer |
| A12-15 | moyen, critère 5a | racine | Une fonction publique plante sur une entrée du logiciel | corrigé (88b7a78), à confirmer |
| A12-16 | moyen, critères 5a et 2 | racine | L'heure réelle est lue au milieu de la logique | corrigé (5e0f4c1, 1acecee), à confirmer |
| A12-17 | moyen, critère 4 | racine | Une page commune oubliée part chez le logiciel sans erreur | corrigé (07f3d8b), à confirmer |
| A12-18 | majeur, bloquant (décision de l'Atelier Master, 12 déc. ; l'audit : moyen), critère 5b | racine | La comparaison des 50 images se saute sans échec | corrigé (a162aaf), à confirmer |
| A12-19 | moyen, critère 5b | racine | `tests/etages.rs` ne cherche dans le dessin ni l'heure, ni le disque, ni l'état global, ni `crate::bords` | corrigé (c102ae2), à confirmer |
| A12-20 | moyen, critère 5b | racine | Aucun résultat de mutation pour la racine (`delais.rs`, `reprise.rs`, `unique/codage.rs`) | corrigé (9e069ea), à confirmer |
| A12-21 | moyen, critère 6 | racine | Le plan sans changements types ni vocabulaire ; `docs/CARTE.md` cite un nom absent | corrigé (d63cfbb, 94d3499), à confirmer |
| A12-22 | mineur, critère 5b | racine | Essais miroirs ou liés à l'heure réelle | corrigé (0d5288a), à confirmer |
| A12-23 | mineur, critère 3 | racine | Des exemples et des essais écrivent dans le dossier temporaire du système | corrigé (a497af1), à confirmer |
| A12-24 | majeur, critère 1 | `ic-coeur` | `Rect` (gauche, haut, droite, bas) rendu là où le résultat est une `Place` (largeur, hauteur) | corrigé (47784ba, 94d3499), à confirmer |
| A12-25 | moyen, critère 1 | `ic-coeur` | Homonymes publics dans le paquet | corrigé (feadfde, 11f2081, bf5e45c, 5f0d0fa), à confirmer |
| A12-26 | moyen, critères 1 et 6 | `ic-coeur` | `Action` dite « du contrat » alors qu'elle est dans `gestes/menu.rs` | corrigé (5ca821b), à confirmer |
| A12-27 | moyen, critère 3 | `ic-coeur` | La table état → glyphe et couleur en deux copies | corrigé (bf35902), à confirmer |
| A12-28 | moyen, critère 3 | `ic-coeur` | Le code redondant connu (`docs/MUTATIONS.md`) est toujours là | corrigé (342758a), à confirmer |
| A12-29 | moyen, critère 4 | `ic-coeur` | Liste des pages communes recopiée à la main | corrigé (07f3d8b), à confirmer |
| A12-30 | mineur | `ic-coeur` | `48` écrit quatre fois dans `placement.rs` ; modules d'essais `tests` ou `essais` ; `docs/CARTE.md:18` faux | corrigé (4e1dc48), à confirmer |
| A12-31 | moyen, critères 6 et 5a | `journal` | Un troisième verrou, global | corrigé (b7d8927), à confirmer |
| A12-32 | moyen, critère 2 | `journal` | Des décisions dans le bord | corrigé (29d5da4), à confirmer |
| A12-33 | moyen, critère 3 | `journal` | Code jamais exécuté en production, non marqué | corrigé (e54750a), à confirmer |
| A12-34 | moyen, critère 5a | `journal` | L'heure lue hors de la couture | corrigé (87d9e3f), à confirmer |
| A12-35 | mineur | `journal` | Commentaire faux, refus d'écrire le sel sans trace, essais avec `sleep`, « trois crates », pas de mutation | en partie (461adaf : commentaire, sel, essai) ; la mutation suit |
| A12-36 | moyen, critère 4 | `journal/coeur` | Oublis silencieux à l'ajout d'une règle de nettoyage | corrigé (10e5180), à confirmer |
| A12-37 | moyen, critère 5b | `journal/coeur` | Aucun résultat de mutation pour ce paquet, qui porte le nettoyage des données privées | ouvert |
| A12-38 | mineur | `journal/coeur` | `"version":1` et `16_000` en dur ; homonymes `Geste` et `Reprise` avec `ic-coeur` ; un essai qui ne compare que des longueurs | corrigé (0d05d59, a4d7cd1), à confirmer |
