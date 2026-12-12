# Suivi des défauts d'audit

Un défaut se ferme seulement à l'audit de suivi (méthode, §4 bis), jamais par l'Atelier.
L'Atelier note dans « État » ce qui a été fait (commit) ; l'auditeur de suivi écrit « fermé »,
« en partie » ou « non ».

## Audit complet du 12 décembre 2026 (`refonte` cc3c646) : pas à la hauteur

Rapport : `docs/audits/2026-12-12.md`. 38 défauts ; bloquants : A12-1, A12-2, A12-3, A12-18.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12-1 | E1, bloquant | — | `refonte` n'est pas recalée sur `main` | fermé (suivi du 12 déc.) |
| A12-2 | E3, bloquant ; critère 6 | — | `docs/SECURITE.md` manque | fermé (suivi du 12 déc.) |
| A12-3 | E4, bloquant | — | Aucun budget de sobriété mesuré | fermé (suivi du 12 déc.) |
| A12-4 | majeur, critères 2 et 6 | racine | La règle de reprise après une fenêtre perdue est écrite deux fois | fermé (suivi du 12 déc.) |
| A12-5 | majeur, critère 4 | racine | Le pied du volet ne demande pas la confirmation | fermé (suivi du 12 déc.) |
| A12-6 | moyen, critère 1 | racine | Plus de trois types publics du même nom | **en partie** (suivi du 12 déc.) ; corrigé (a290537, 8d76eb4, 605f21d), à confirmer |
| A12-7 | moyen, critère 1 | racine | Commentaires devenus faux | fermé (suivi du 12 déc.) |
| A12-8 | moyen, critère 2 | racine | Des durées et des décisions du produit vivent dans les bords et le dessin | **en partie** (suivi du 12 déc.) ; corrigé (8a7fa9e), à confirmer |
| A12-9 | moyen, critère 2 | racine | Le dessin prend une fonction par la façade des bords | **en partie** (suivi du 12 déc.) ; corrigé (3587328), à confirmer |
| A12-10 | moyen, critère 3 | racine | Le seuil de 3 s du chien des créations en deux copies | fermé (suivi du 12 déc.) |
| A12-11 | moyen, critères 3 et 5a | racine | Pas de lanceur de fils unique | fermé (suivi du 12 déc.) |
| A12-12 | moyen, critère 3 | racine | Mesures et nombres en dur dans le dessin, alors que le plan veut une seule copie | **en partie** (suivi du 12 déc.) ; corrigé (c3a5780, 85c6c89), à confirmer |
| A12-13 | moyen, critère 5a | racine | Des résultats lâchés hors de `ignorer` | **en partie** (suivi du 12 déc.) ; corrigé (bc7c32f), à confirmer |
| A12-14 | moyen, critères 5a et 6 | racine | Un verrou tenu pendant un appel à egui, contre l'organigramme (§6) | fermé (suivi du 12 déc.) |
| A12-15 | moyen, critère 5a | racine | Une fonction publique plante sur une entrée du logiciel | fermé (suivi du 12 déc.) |
| A12-16 | moyen, critères 5a et 2 | racine | L'heure réelle est lue au milieu de la logique | fermé (suivi du 12 déc.) |
| A12-17 | moyen, critère 4 | racine | Une page commune oubliée part chez le logiciel sans erreur | fermé (suivi du 12 déc.) |
| A12-18 | majeur, bloquant (décision de l'Atelier Master, 12 déc. ; l'audit : moyen), critère 5b | racine | La comparaison des 50 images se saute sans échec | fermé (suivi du 12 déc.) |
| A12-19 | moyen, critère 5b | racine | `tests/etages.rs` ne cherche dans le dessin ni l'heure, ni le disque, ni l'état global, ni `crate::bords` | **en partie** (suivi du 12 déc.) ; corrigé (3587328), à confirmer |
| A12-20 | moyen, critère 5b | racine | Aucun résultat de mutation pour la racine (`delais.rs`, `reprise.rs`, `unique/codage.rs`) | fermé (suivi du 12 déc.) |
| A12-21 | moyen, critère 6 | racine | Le plan sans changements types ni vocabulaire ; `docs/CARTE.md` cite un nom absent | fermé (suivi du 12 déc.) |
| A12-22 | mineur, critère 5b | racine | Essais miroirs ou liés à l'heure réelle | **en partie** (suivi du 12 déc.) ; corrigé (3f34b0f), à confirmer |
| A12-23 | mineur, critère 3 | racine | Des exemples et des essais écrivent dans le dossier temporaire du système | fermé (suivi du 12 déc.) |
| A12-24 | majeur, critère 1 | `ic-coeur` | `Rect` (gauche, haut, droite, bas) rendu là où le résultat est une `Place` (largeur, hauteur) | **en partie** (suivi du 12 déc.) ; corrigé (8a7fa9e), à confirmer |
| A12-25 | moyen, critère 1 | `ic-coeur` | Homonymes publics dans le paquet | fermé (suivi du 12 déc.) |
| A12-26 | moyen, critères 1 et 6 | `ic-coeur` | `Action` dite « du contrat » alors qu'elle est dans `gestes/menu.rs` | fermé (suivi du 12 déc.) |
| A12-27 | moyen, critère 3 | `ic-coeur` | La table état → glyphe et couleur en deux copies | fermé (suivi du 12 déc.) |
| A12-28 | moyen, critère 3 | `ic-coeur` | Le code redondant connu (`docs/MUTATIONS.md`) est toujours là | fermé (suivi du 12 déc.) |
| A12-29 | moyen, critère 4 | `ic-coeur` | Liste des pages communes recopiée à la main | **en partie** (suivi du 12 déc.) ; corrigé (ee64851), à confirmer |
| A12-30 | mineur | `ic-coeur` | `48` écrit quatre fois dans `placement.rs` ; modules d'essais `tests` ou `essais` ; `docs/CARTE.md:18` faux | fermé (suivi du 12 déc.) |
| A12-31 | moyen, critères 6 et 5a | `journal` | Un troisième verrou, global | fermé (suivi du 12 déc.) |
| A12-32 | moyen, critère 2 | `journal` | Des décisions dans le bord | fermé (suivi du 12 déc.) |
| A12-33 | moyen, critère 3 | `journal` | Code jamais exécuté en production, non marqué | fermé (suivi du 12 déc.) |
| A12-34 | moyen, critère 5a | `journal` | L'heure lue hors de la couture | fermé (suivi du 12 déc.) |
| A12-35 | mineur | `journal` | Commentaire faux, refus d'écrire le sel sans trace, essais avec `sleep`, « trois crates », pas de mutation | **en partie** (suivi du 12 déc.) ; corrigé (8388ddd), à confirmer |
| A12-36 | moyen, critère 4 | `journal/coeur` | Oublis silencieux à l'ajout d'une règle de nettoyage | fermé (suivi du 12 déc.) |
| A12-37 | moyen, critère 5b | `journal/coeur` | Aucun résultat de mutation pour ce paquet, qui porte le nettoyage des données privées | fermé (suivi du 12 déc.) |
| A12-38 | mineur | `journal/coeur` | `"version":1` et `16_000` en dur ; homonymes `Geste` et `Reprise` avec `ic-coeur` ; un essai qui ne compare que des longueurs | fermé (suivi du 12 déc.) |

## Audit de suivi du 12 décembre 2026 (`refonte` 0fece72) : pas à la hauteur

Rapport : `docs/audits/2026-12-12-suivi.md`. 28 défauts fermés, 10 « en partie » (bloquants au
prochain audit s'ils ne sont pas fermés) ; 33 défauts nouveaux, plus 3 ajoutés par l'Atelier
Master. Bloquant : A12b-27. Notes sous le plancher : lisibilité de la racine 7,5 (A12-6),
fidélité de la racine 8,5 (A12b-13, A12b-12, A12-9). Décisions de l'Atelier Master : A12b-27
majeur ; A12-9 à fermer (les polices sortent des bords, ou l'écart est écrit au plan avec sa
raison) ; arrondi vers le bas.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12b-1 | moyen, 5a | racine | Un réveil différé perdu sans trace si le fil ne part pas | corrigé (e12e6b3), à confirmer |
| A12b-2 | mineur, 5a | racine | La fonction du logiciel appelée sous le verrou (`toutes_faites.rs`) | corrigé (8a99ecf), à confirmer |
| A12b-3 | mineur, 5a | racine | Le pied du volet reste cliquable pendant l'alerte | corrigé (7c9fef2), à confirmer |
| A12b-4 | moyen, 3 | racine | La création de `.local/essais` recopiée dans 11 essais | corrigé (dbf891b), à confirmer |
| A12b-5 | mineur, 3 | racine | Un clone à chaque image (`toutes_faites.rs`) | corrigé (8a99ecf), à confirmer |
| A12b-6 | mineur, 3 | racine | `Ouvreur::perdue` vide, pour les essais seuls | corrigé (0fb994f), à confirmer |
| A12b-7 | mineur, 4 | racine | « 3 s » et « trois pertes » recopiés dans des commentaires et des documents | corrigé (0fb994f, 7f85a28), à confirmer |
| A12b-8 | mineur, 1 | racine | Renvois au registre d'audit dans le code, futur, alias `cfg(test)` | corrigé (0fb994f), à confirmer |
| A12b-9 | mineur, 2 | racine | L'heure réelle en repli dans le dessin (`parametres.rs`) | corrigé (3587328), à confirmer |
| A12b-10 | mineur, 5b | racine | `tests/securite.rs` ne cherche ni les imports renommés ni le réseau | corrigé (c41f574), à confirmer |
| A12b-11 | mineur, 5b | racine | Dossier d'essai rangé seulement si l'essai réussit | corrigé (dbf891b), à confirmer |
| A12b-12 | moyen, 6 | racine | §15 point 2 : `Confirmation` ambigu, et `Action` à confirmer non dite | corrigé (0fb994f), à confirmer |
| A12b-13 | moyen, 6 ; plafond 8,5 | racine | `docs/SECURITE.md` cite `codage.rs`, qui n'existe plus | corrigé (d752957), à confirmer |
| A12b-14 | moyen, 6 et 4 | `ic-coeur` | Le plan dit que `chaque_page_commune_a_sa_cle` suffit : faux pour `pages_communes` | corrigé (ee64851), à confirmer |
| A12b-15 | moyen, 3 ; plafond 8 | `ic-coeur` | « Une place vaut si largeur et hauteur > 0 » en deux copies, sur des tableaux | corrigé (8a7fa9e), à confirmer |
| A12b-16 | mineur, 3 | `ic-coeur` | Le centre calculé de trois façons | corrigé (8a7fa9e), à confirmer |
| A12b-17 | mineur, 3 | `ic-coeur` | « (16, 4 Ko) » en dur dans un texte | corrigé (888eb58), à confirmer |
| A12b-18 | mineur, 3 | `ic-coeur` | Une branche impossible et deux jeux de phrases dans `secours.rs` | corrigé (3f34b0f), à confirmer |
| A12b-19 | mineur, 1 | `ic-coeur` | « Reprise » pour trois choses ; liste de `gestes.rs` incomplète ; `valider` rend un tuple | corrigé (fbaa425), à confirmer |
| A12b-20 | mineur, 6 | `ic-coeur` | Le plan décrit encore `place::Rect` sans `Emplacement` ni `Limites` | corrigé (8a7fa9e), à confirmer |
| A12b-21 | moyen, 5b | `journal` | Un essai de reprise échoue parfois | corrigé (8388ddd, b609d91), à confirmer |
| A12b-22 | mineur, 5b | `journal` | Borne sur l'heure réelle ; disque imité sans secondes ; garde des fichiers d'essais dans le paquet voisin | corrigé (8388ddd), à confirmer |
| A12b-23 | mineur, 1 | `journal` | Variables `gestes` au lieu d'`Operation` ; commentaire collé à un `assert!` | corrigé (8388ddd), à confirmer |
| A12b-24 | mineur, 3 | `journal` | Les essais du sel rangés à deux endroits | corrigé (8388ddd), à confirmer |
| A12b-25 | mineur, 6 | `journal` | Une phrase mal placée dans l'organigramme du journal | corrigé (8fe19df), à confirmer |
| A12b-26 | moyen, 4 | `journal` | `JournauxPartages` recopié | corrigé (8388ddd, 8fe19df), à confirmer |
| A12b-27 | **majeur**, bloquant (décision de l'Atelier Master, 12 déc. ; l'audit : moyen), 5a | `journal/coeur` | Deux fuites du nettoyage : « AB12,34 » laisse « ,34 » ; un nom avec « � » n'est pas caché | corrigé (d119499, b609d91), à confirmer |
| A12b-28 | moyen, 5b | `journal/coeur` | La propriété `le_sel_ne_change_que_les_codes` peut échouer au hasard | corrigé (d119499, b609d91), à confirmer |
| A12b-29 | moyen, 4 et 6 | `journal/coeur` | Le changement type « une donnée privée de plus » oublie `piege()` | corrigé (d119499, 8fe19df), à confirmer |
| A12b-30 | moyen, 3 | `journal/coeur` | Cinq morceaux de code redondant laissés | corrigé (05b8223, b609d91, 8388ddd), à confirmer |
| A12b-31 | mineur, 5b | `journal/coeur` | `marques_tenues` saute les marques avec une espace | corrigé (a8ff6a3), à confirmer |
| A12b-32 | mineur, 5a | `journal/coeur` | `Nettoye::plantage_seul` public | corrigé (5841148), à confirmer |
| A12b-33 | mineur, 1 | `journal/coeur` | « version 1 » en dur dans la doc de la déclaration | corrigé (8388ddd), à confirmer |
| A12b-34 | mineur, 3 (ajouté par l'Atelier Master) | racine | Le code hors de Windows ne compile pas et rien ne le contrôle | corrigé (c0bc0f8, 56e7b1f), à confirmer |
| A12b-35 | mineur, 5a (ajouté par l'Atelier Master) | racine | `Marques::attente` (`registre.rs`) mêle la décision et l'heure | corrigé (a0eebfa), à confirmer |
| A12b-36 | moyen, 5a (ajouté par l'Atelier Master) | racine | Procédures `extern "system"` de `signe.rs` et `echelle.rs` sans garde contre une panique | corrigé (1832361), à confirmer |
