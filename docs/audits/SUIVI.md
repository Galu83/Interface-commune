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
| A12-6 | moyen, critère 1 | racine | Plus de trois types publics du même nom | fermé (suivi n° 3) |
| A12-7 | moyen, critère 1 | racine | Commentaires devenus faux | fermé (suivi du 12 déc.) |
| A12-8 | moyen, critère 2 | racine | Des durées et des décisions du produit vivent dans les bords et le dessin | fermé (suivi n° 3) |
| A12-9 | moyen, critère 2 | racine | Le dessin prend une fonction par la façade des bords | fermé (suivi n° 2) |
| A12-10 | moyen, critère 3 | racine | Le seuil de 3 s du chien des créations en deux copies | fermé (suivi du 12 déc.) |
| A12-11 | moyen, critères 3 et 5a | racine | Pas de lanceur de fils unique | fermé (suivi du 12 déc.) |
| A12-12 | moyen, critère 3 | racine | Mesures et nombres en dur dans le dessin, alors que le plan veut une seule copie | fermé (suivi n° 2) |
| A12-13 | moyen, critère 5a | racine | Des résultats lâchés hors de `ignorer` | fermé (suivi n° 2) |
| A12-14 | moyen, critères 5a et 6 | racine | Un verrou tenu pendant un appel à egui, contre l'organigramme (§6) | fermé (suivi du 12 déc.) |
| A12-15 | moyen, critère 5a | racine | Une fonction publique plante sur une entrée du logiciel | fermé (suivi du 12 déc.) |
| A12-16 | moyen, critères 5a et 2 | racine | L'heure réelle est lue au milieu de la logique | fermé (suivi du 12 déc.) |
| A12-17 | moyen, critère 4 | racine | Une page commune oubliée part chez le logiciel sans erreur | fermé (suivi du 12 déc.) |
| A12-18 | majeur, bloquant (décision de l'Atelier Master, 12 déc. ; l'audit : moyen), critère 5b | racine | La comparaison des 50 images se saute sans échec | fermé (suivi du 12 déc.) |
| A12-19 | moyen, critère 5b | racine | `tests/etages.rs` ne cherche dans le dessin ni l'heure, ni le disque, ni l'état global, ni `crate::bords` | fermé (suivi n° 2) |
| A12-20 | moyen, critère 5b | racine | Aucun résultat de mutation pour la racine (`delais.rs`, `reprise.rs`, `unique/codage.rs`) | fermé (suivi du 12 déc.) |
| A12-21 | moyen, critère 6 | racine | Le plan sans changements types ni vocabulaire ; `docs/CARTE.md` cite un nom absent | fermé (suivi du 12 déc.) |
| A12-22 | mineur, critère 5b | racine | Essais miroirs ou liés à l'heure réelle | fermé (suivi n° 2) |
| A12-23 | mineur, critère 3 | racine | Des exemples et des essais écrivent dans le dossier temporaire du système | fermé (suivi du 12 déc.) |
| A12-24 | majeur, critère 1 | `ic-coeur` | `Rect` (gauche, haut, droite, bas) rendu là où le résultat est une `Place` (largeur, hauteur) | fermé (suivi n° 2) |
| A12-25 | moyen, critère 1 | `ic-coeur` | Homonymes publics dans le paquet | fermé (suivi du 12 déc.) |
| A12-26 | moyen, critères 1 et 6 | `ic-coeur` | `Action` dite « du contrat » alors qu'elle est dans `gestes/menu.rs` | fermé (suivi du 12 déc.) |
| A12-27 | moyen, critère 3 | `ic-coeur` | La table état → glyphe et couleur en deux copies | fermé (suivi du 12 déc.) |
| A12-28 | moyen, critère 3 | `ic-coeur` | Le code redondant connu (`docs/MUTATIONS.md`) est toujours là | fermé (suivi du 12 déc.) |
| A12-29 | moyen, critère 4 | `ic-coeur` | Liste des pages communes recopiée à la main | fermé (suivi n° 2) |
| A12-30 | mineur | `ic-coeur` | `48` écrit quatre fois dans `placement.rs` ; modules d'essais `tests` ou `essais` ; `docs/CARTE.md:18` faux | fermé (suivi du 12 déc.) |
| A12-31 | moyen, critères 6 et 5a | `journal` | Un troisième verrou, global | fermé (suivi du 12 déc.) |
| A12-32 | moyen, critère 2 | `journal` | Des décisions dans le bord | fermé (suivi du 12 déc.) |
| A12-33 | moyen, critère 3 | `journal` | Code jamais exécuté en production, non marqué | fermé (suivi du 12 déc.) |
| A12-34 | moyen, critère 5a | `journal` | L'heure lue hors de la couture | fermé (suivi du 12 déc.) |
| A12-35 | mineur | `journal` | Commentaire faux, refus d'écrire le sel sans trace, essais avec `sleep`, « trois crates », pas de mutation | fermé (suivi n° 2) |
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
| A12b-1 | moyen, 5a | racine | Un réveil différé perdu sans trace si le fil ne part pas | fermé (suivi n° 2) |
| A12b-2 | mineur, 5a | racine | La fonction du logiciel appelée sous le verrou (`toutes_faites.rs`) | fermé (suivi n° 2) |
| A12b-3 | mineur, 5a | racine | Le pied du volet reste cliquable pendant l'alerte | fermé (suivi n° 2) |
| A12b-4 | moyen, 3 | racine | La création de `.local/essais` recopiée dans 11 essais | fermé (suivi n° 2) |
| A12b-5 | mineur, 3 | racine | Un clone à chaque image (`toutes_faites.rs`) | fermé (suivi n° 2) |
| A12b-6 | mineur, 3 | racine | `Ouvreur::perdue` vide, pour les essais seuls | fermé (suivi n° 2) |
| A12b-7 | mineur, 4 | racine | « 3 s » et « trois pertes » recopiés dans des commentaires et des documents | fermé (suivi n° 2) |
| A12b-8 | mineur, 1 | racine | Renvois au registre d'audit dans le code, futur, alias `cfg(test)` | fermé (suivi n° 2) |
| A12b-9 | mineur, 2 | racine | L'heure réelle en repli dans le dessin (`parametres.rs`) | fermé (suivi n° 2) |
| A12b-10 | mineur, 5b | racine | `tests/securite.rs` ne cherche ni les imports renommés ni le réseau | fermé (suivi n° 2) |
| A12b-11 | mineur, 5b | racine | Dossier d'essai rangé seulement si l'essai réussit | fermé (suivi n° 2) |
| A12b-12 | moyen, 6 | racine | §15 point 2 : `Confirmation` ambigu, et `Action` à confirmer non dite | fermé (suivi n° 2) |
| A12b-13 | moyen, 6 ; plafond 8,5 | racine | `docs/SECURITE.md` cite `codage.rs`, qui n'existe plus | fermé (suivi n° 2) |
| A12b-14 | moyen, 6 et 4 | `ic-coeur` | Le plan dit que `chaque_page_commune_a_sa_cle` suffit : faux pour `pages_communes` | fermé (suivi n° 2) |
| A12b-15 | moyen, 3 ; plafond 8 | `ic-coeur` | « Une place vaut si largeur et hauteur > 0 » en deux copies, sur des tableaux | fermé (suivi n° 2) |
| A12b-16 | mineur, 3 | `ic-coeur` | Le centre calculé de trois façons | fermé (suivi n° 2) |
| A12b-17 | mineur, 3 | `ic-coeur` | « (16, 4 Ko) » en dur dans un texte | fermé (suivi n° 2) |
| A12b-18 | mineur, 3 | `ic-coeur` | Une branche impossible et deux jeux de phrases dans `secours.rs` | fermé (suivi n° 2) |
| A12b-19 | mineur, 1 | `ic-coeur` | « Reprise » pour trois choses ; liste de `gestes.rs` incomplète ; `valider` rend un tuple | fermé (suivi n° 2) |
| A12b-20 | mineur, 6 | `ic-coeur` | Le plan décrit encore `place::Rect` sans `Emplacement` ni `Limites` | fermé (suivi n° 2) |
| A12b-21 | moyen, 5b | `journal` | Un essai de reprise échoue parfois | fermé (suivi n° 2) |
| A12b-22 | mineur, 5b | `journal` | Borne sur l'heure réelle ; disque imité sans secondes ; garde des fichiers d'essais dans le paquet voisin | fermé (suivi n° 2) |
| A12b-23 | mineur, 1 | `journal` | Variables `gestes` au lieu d'`Operation` ; commentaire collé à un `assert!` | fermé (suivi n° 2) |
| A12b-24 | mineur, 3 | `journal` | Les essais du sel rangés à deux endroits | fermé (suivi n° 2) |
| A12b-25 | mineur, 6 | `journal` | Une phrase mal placée dans l'organigramme du journal | fermé (suivi n° 2) |
| A12b-26 | moyen, 4 | `journal` | `JournauxPartages` recopié | fermé (suivi n° 2) |
| A12b-27 | **majeur**, bloquant (décision de l'Atelier Master, 12 déc. ; l'audit : moyen), 5a | `journal/coeur` | Deux fuites du nettoyage : « AB12,34 » laisse « ,34 » ; un nom avec « � » n'est pas caché | fermé (suivi n° 2) |
| A12b-28 | moyen, 5b | `journal/coeur` | La propriété `le_sel_ne_change_que_les_codes` peut échouer au hasard | fermé (suivi n° 2) |
| A12b-29 | moyen, 4 et 6 | `journal/coeur` | Le changement type « une donnée privée de plus » oublie `piege()` | fermé (suivi n° 2) |
| A12b-30 | moyen, 3 | `journal/coeur` | Cinq morceaux de code redondant laissés | fermé (suivi n° 2) |
| A12b-31 | mineur, 5b | `journal/coeur` | `marques_tenues` saute les marques avec une espace | fermé (suivi n° 2) |
| A12b-32 | mineur, 5a | `journal/coeur` | `Nettoye::plantage_seul` public | fermé (suivi n° 2) |
| A12b-33 | mineur, 1 | `journal/coeur` | « version 1 » en dur dans la doc de la déclaration | fermé (suivi n° 2) |
| A12b-34 | mineur, 3 (ajouté par l'Atelier Master) | racine | Le code hors de Windows ne compile pas et rien ne le contrôle | fermé (suivi n° 2) |
| A12b-35 | mineur, 5a (ajouté par l'Atelier Master) | racine | `Marques::attente` (`registre.rs`) mêle la décision et l'heure | fermé (suivi n° 2) |
| A12b-36 | moyen, 5a (ajouté par l'Atelier Master) | racine | Procédures `extern "system"` de `signe.rs` et `echelle.rs` sans garde contre une panique | fermé (suivi n° 2) |

## Deuxième audit de suivi du 12 décembre 2026 (`refonte` e273c4a) : pas à la hauteur

Rapport : `docs/audits/2026-12-12-suivi-2.md`. 44 défauts fermés sur 46 ; aucune note sous le
plancher. Bloquants : E2 (A12-6 et A12-8 « en partie » deux fois), A12c-1 (majeur en 5a), la
baisse de la racine en facilité à modifier (A12c-3, A12c-11). Décisions de l'Atelier Master :
les noms en double à l'intérieur d'un même paquet ne comptent pas ; A12c-5 et A12c-6 à faire
avant la bascule ; E4 se lit à la lettre (la mesure de sobriété est à refaire sur le commit
final) ; E3 demande l'entrée de relecture de d119499 et de la correction d'A12c-1. L'épreuve du
nouveau venu laisse deux flous : le §15.3 du plan (chaque endroit qui gère une fenêtre perdue
suit-il `decider_la_reprise` ?) et le §11 de l'organigramme du journal (chemins complets, « marque »
au vocabulaire).

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12c-1 | **majeur**, bloquant, 5a | `journal/coeur` | Un numéro en morceaux séparés par deux espaces, une tabulation ou une insécable laisse sa fin lisible | fermé (suivi n° 3) |
| A12c-2 | moyen, 5a | racine | `Poignee::changer` appelé dans `changer` : le changement intérieur est écrasé sans trace | fermé (suivi n° 3) |
| A12c-3 | moyen, 4 ; bloquant par la baisse | racine | Changer le nombre de pertes oblige à toucher `src/bords/fenetres/essais.rs`, que le plan ne nomme pas | fermé (suivi n° 4) |
| A12c-4 | mineur (oubli silencieux), 4 | `ic-coeur` | Une variante de `PageCommune` oubliée dans `TOUTES` compile sans signal | fermé (suivi n° 3) |
| A12c-5 | moyen, 5b | `journal/coeur` | Mutations pas refaites sur le code neuf du nettoyage | fermé (suivi n° 3) |
| A12c-6 | moyen, 5b | `ic-coeur` | Mutations du cœur antérieures aux réécritures du placement, de `secours` et des pages | fermé (suivi n° 3) |
| A12c-7 | mineur, 5b | `journal` | La mutation `plantage.rs:85` n'est vue par aucun essai | fermé (suivi n° 3) |
| A12c-8 | mineur, 5b | `journal` | Une boucle d'essai sans borne (`ce_pc.rs:165`) | fermé (suivi n° 3) |
| A12c-9 | mineur, 4 | `journal` | Quatre essais comptent exactement les lectures de l'horloge | fermé (suivi n° 3) |
| A12c-10 | mineur, 5b | `journal/coeur` | `le_calcul_est_siphash` ne garde pas `Sel::empreinte` | fermé (suivi n° 3) |
| A12c-11 | moyen, 4 ; bloquant par la baisse | racine | `heure()` en `Option` : un réglage changé peut être jeté sans trace (6 endroits) | fermé (suivi n° 3) |
| A12c-12 | mineur, 5b | racine | Rien n'exige que chaque `extern "system"` passe par `sans_panique` | fermé (suivi n° 3) |
| A12c-13 | mineur, 5b | racine | Ce que l'essai d'étage ne voit pas encore (façades, `super::super`, alias d'`Instant`) | fermé (suivi n° 3) |
| A12c-14 | mineur, 5b | racine | `la_police_posee_repond_comme_la_police_lue` passe sans rien vérifier sans la police | fermé (suivi n° 3) |
| A12c-15 | mineur, 3 | racine | Deux réponses à « ce glyphe existe-t-il ? » | fermé (suivi n° 3) |
| A12c-16 | mineur, 3 | racine | La fenêtre cachée garde sa propre copie de la garde de panique | fermé (suivi n° 3) |
| A12c-17 | écart non écrit, 6 | racine | La table du plan place `semibold` dans les bords | fermé (suivi n° 3) |
| A12c-18 | mineur, 6 | `journal` | La CI Linux ne compile pas le journal, alors que le commit le promet | fermé (suivi n° 3) |
| A12c-19 | mineur, 5b (ajouté par l'Atelier Master) | racine, `journal` | Trois essais à délais réels ont échoué une fois sous la charge | fermé (suivi n° 3) |
| A12c-20 | mineur, sécurité (ajouté par l'Atelier Master) | racine | `tokio` dans `Cargo.lock` sans être dans la liste des crates réseau défendues | fermé (suivi n° 3) |

### Après le deuxième suivi : ce qui a été fait en plus des corrections

- **E3** : la relecture de sécurité du nettoyage a été faite par une session neuve, qui n'avait pas écrit
  ce code. Elle couvre d119499, la correction d'A12c-1 et le principe des annonceurs. Son entrée est
  dans `docs/SECURITE.md`, section « Relectures » (0ca24cd, 36693b7). Tous les constats y sont
  corrigés (36693b7, e6af95d à d5dc765), sauf ceux laissés avec leur raison sous « Ce qui n'est pas
  couvert ».
- **Principe des annonceurs** (décision de sécurité de l'Atelier Master) : derrière un mot qui annonce
  un numéro, tout le champ est caché, sans découpage en morceaux. Les annonceurs sont réunis dans une
  seule table, `ANNONCEURS`. « clé », « key », « numéro » et « number », suivis d'un blanc, annoncent
  quand leurs trois premiers morceaux ressemblent à un numéro. Un annonceur seul sur sa ligne prend la
  première ligne non vide qui suit (72973e3, 5d5e0e1, 698b72e).
- **E4** : la sobriété a été mesurée de nouveau sur ec7b119 (passage n° 49001611234). Depuis, ni `src/`, ni
  `crates/`, ni les exemples, ni les dépendances n'ont changé. Tous les budgets sont tenus
  (`docs/SOBRIETE.md`).
- **« Signaler un problème » sur un petit écran** : la fenêtre s'ouvre maintenant à une taille bornée
  par la zone de travail (d182007, 4b2adab).
- **Mutations** : celles du cœur ont été repassées sur tout le code réécrit (0ce8e24, 5821fbf, 3fce1f8),
  celles du nettoyage sur la règle neuve (ec7b119, dcc2723, d5dc765).

## Troisième audit de suivi du 12 décembre 2026 (`refonte` d2552ed) : pas à la hauteur

Rapport : `docs/audits/2026-12-12-suivi-3.md`. E1 à E6 tenues ; A12-6, A12-8 et les A12c fermés,
sauf A12c-3 (« en partie », 1re fois : bloquant s'il reste ouvert au prochain audit). Aucune note
sous le plancher. Bloquants : deux baisses en facilité à modifier (racine 9 → 8,5 ; `journal/coeur`
10 → 8,5), par A12c-3, A12d-3 et A12d-4. Décisions de l'Atelier Master : un chiffre collé à un
annonceur l'annonce (A12d-1), avec la même règle des quatre signes dont un chiffre pour garder
lisibles « n°2 » et « page n°3 sur 12 » ; la propriété tire ses annonceurs de la table elle-même
(A12d-3) ; la limite « séries : » s'écrit dans « Ce qui n'est pas couvert » ; pas de relecture à part
des corrections du masquage, que le suivi n° 4 lira.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12d-1 | moyen, 5a | `journal/coeur` | Un annonceur suivi d'un chiffre collé (`n°12345678`, `SN7XYZ1234`) n'annonce rien | fermé (suivi n° 4) |
| A12d-2 | mineur, 5a | `journal/coeur` | Un annonceur fermé par `”`, `»`, `)` ou `]` n'annonce rien | fermé (suivi n° 4) |
| A12d-3 | mineur, 4 (sa baisse est bloquante) | `journal/coeur` | Rien ne lie `ANNONCES` des propriétés à la table `ANNONCEURS` (`nº` déjà oublié) | fermé (suivi n° 4) |
| A12d-4 | mineur, 4 (sa baisse est bloquante) | racine | La liste fermée des clés de pages (`src/parametres/modele.rs`) ne suit pas `TOUTES` | fermé (suivi n° 4) |
| A12d-5 | mineur, 4 | racine | Un essai du bord recopie la taille attendue du cœur | fermé (suivi n° 4) |
| A12d-6 | mineur, 5b | racine | Des délais réels dans des essais que DECISIONS n° 20 ne cite pas | fermé (suivi n° 4) |
| A12d-7 | mineur, 5b | racine | La garde des procédures accepte le mot `sans_panique` sans appel, et ne lit que `src/` | fermé (suivi n° 4) |
| A12d-8 | mineur, 5b | racine | Seul le premier bloc `tokio` du `Cargo.lock` est lu | fermé (suivi n° 4) |
| A12d-9 | mineur, 1 | `ic-coeur` | La doc de `taille_d_ouverture` ne dit pas le cas d'une échelle négative | fermé (suivi n° 4) |
| A12d-10 | mineur, 5b | `journal` | Un essai du sel compare l'écrivain à lui-même | fermé (suivi n° 4) |

### Après le troisième suivi

Les documents suivent : `docs/SECURITE.md` (la parade des annonceurs, la limite « séries : »,
le prix d'un mot fermé), `docs/ORGANIGRAMME-JOURNAL.md` §2 et §11, `docs/ORGANIGRAMME.md`
§15 points 1 et 3, `docs/DECISIONS.md` n° 20 et 23, `docs/MUTATIONS.md` (587ff91, 092cb4c,
8c149fd, 2c7adf4, f909b25). Mutations : `numeros.rs` 179 vues sur 181 (une rattrapée par un
essai, une équivalente déjà connue) ; `taille_d_ouverture` 11 sur 11. Le code de la boucle de
rendu n'a pas changé depuis la mesure de sobriété (ec7b119) : seuls `tests/`, des essais, le
journal et deux fonctions du cœur (les clés des pages, la taille de « Signaler ») ont bougé.

## Quatrième audit de suivi du 12 décembre 2026 (`refonte` afa6bad) : pas à la hauteur

Rapport : `docs/audits/2026-12-12-suivi-4.md`. E1, E2, E3, E5, E6 tenues ; E4 attend la mesure de
sobriété sur afa6bad (passage n° 49020941890). Les onze défauts ouverts sont fermés ; aucun oubli
silencieux sur les quatre changements types. Un seul bloquant : la baisse de la racine en
fidélité (A12e-4). Décisions de l'Atelier Master : un annonceur, mot entier ou abréviation, collé
à un chiffre se traite exactement comme s'il était suivi d'un blanc (une seule règle, celle des
trois premiers morceaux) ; un point ou un tiret juste après l'annonceur compte comme un signe ;
`’` et `›` ferment ; les documents citent des noms de fonctions plutôt que des numéros de ligne ;
la CI doit être verte sur le commit donné. Pourquoi `verifier-branche` a rendu LIVRABLE avec une
CI rouge : il ne compile que sous Windows et ne lit pas la CI (noté dans les outils communs).
E4 : passage n° 49020941890, les 17 budgets tenus. En plus, un essai du journal qui bloquait
parfois sans fin (`le_rapport_attend_un_instant`, un fil d'essai lu fini trop tôt, puis un arrêt
mesuré au temps arrêté) : corrigé en 2866670, toutes les attentes des essais du journal bornées
(DECISIONS n° 24). Ces corrections ne touchent ni `src/` ni `crates/` : pas de mesure de sobriété neuve.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12e-1 | moyen, 5a | `journal/coeur` | Un chiffre collé n'est pesé que sur le premier morceau : `n°06 12 34 56 78` reste lisible | fermé (suivi n° 5) |
| A12e-2 | mineur, 5a | `journal/coeur` | Des voisins qui fuient : `S/N. …`, `N°. …`, `numéro-…`, les guillemets `’` et `›` | fermé (suivi n° 5) |
| A12e-3 | mineur, 5a | `journal/coeur` | Le choix « chiffre collé derrière les abréviations seulement » repose sur une raison fausse | fermé (suivi n° 5) |
| A12e-4 | mineur, 6 (sa baisse est bloquante) | racine (`docs/`) | `docs/SECURITE.md` cite des numéros de ligne de `numeros.rs` qui ont glissé | fermé (suivi n° 5) |
| A12e-5 | moyen, 5b | `journal` | La CI « Vérifications » de `refonte` est rouge depuis c92dc49 : le programme d'essai ne se lie pas sous Linux | fermé (suivi n° 5) |

## Cinquième audit de suivi (13 déc., sur `refonte` 1812fd3)

Rapport : `docs/audits/2026-12-13-suivi-5.md`. **À la hauteur** : E1 à E6 tenues, CI verte
(passage n° 49035862660), aucun bloquant, aucune baisse, aucune note sous son plancher. A12e-1 à
A12e-5 sont fermés. Décision de l'Atelier Master sur A12f-1 : pas d'exception, un point juste
derrière l'annonceur vaut un blanc, même pour un annonceur qui annonce toujours (`S/N. ABCDEFGH`
et `Serial. 123` sont cachés). Les A12f se corrigent dans une petite passe, versée dans `refonte`
avant la bascule ; le prochain audit de suivi les juge. Remarques à corriger avec eux : la
dépendance inutile vue par clippy sous Linux, et `docs/SOBRIETE.md` qui doit citer la mesure
n° 49020941890 sur afa6bad.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12f-1 | mineur, 5a | `journal/coeur` | Derrière un point, un annonceur qui annonce toujours pèse sa valeur : `S/N. ABCDEFGH` reste lisible | fermé (suivi n° 6) |
| A12f-2 | mineur, 5a | `journal/coeur` | Une ouverture collée (`n°(…`, `N°«…`) et un chiffre collé derrière un mot fermé (`[SN]7…`) fuient | fermé (suivi n° 6) |
| A12f-3 | mineur, 6 | racine (`docs/`) | Deux raisons fausses dans « Ce qui n'est pas couvert » de `docs/SECURITE.md` | fermé (suivi n° 6) |
| A12f-4 | mineur, 5b | `journal` | Des attentes sans borne restent dans les essais par le programme d'essai ; DECISIONS n° 24 dit trop | fermé (suivi n° 6) |

## Sixième audit de suivi (13 déc., sur `refonte` 157eee9, diff 1812fd3..157eee9)

Rapport : `docs/audits/2026-12-13-suivi-6.md`. **À la hauteur** : A12f-1 à A12f-4 sont fermés, aucune
note ne baisse, la racine passe à 10 en fidélité. Commit 157eee9 corrigeant A12f (CI n° 49041914652
verte ; `src/` et `crates/` inchangés, mesure de sobriété n° 49020941890 toujours valable). Décision de
l'Atelier Master : les trois A12g se corrigent avant la bascule, dans une petite passe, sans nouvel
audit complet ; il relit le diff lui-même.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12g-1 | mineur, 5a | `journal/coeur` | Un mot ordinaire suivi sans blanc de `>`, `\` ou d'une ouverture absente des listes n'annonce pas : `<numero>12345678</numero>` reste lisible | fermé au suivi n° 7 (ef79615) |
| A12g-2 | mineur, 5a | `journal/coeur` | Le point final de « S.N. » et « Ser. No. » fait peser le collé : `S.N.ABCDEFGH` reste lisible | fermé au suivi n° 7 (ef79615) |
| A12g-3 | mineur, 5b | `journal` | L'attente de `mklink` dans `jonction` n'est pas bornée ; DECISIONS n° 24 dit trop | fermé au suivi n° 7 (a75591a) |

## Septième audit de suivi (15 déc., sur `main` 95e7116, diff 157eee9..95e7116)

Rapport : `docs/audits/2026-12-15-suivi-7.md`. **Pas à la hauteur**, par une seule règle : trois notes
de la racine perdent un demi-point (lisibilité, tests, fidélité : 9,5). A12g-1 à A12g-3 sont fermés ;
aucun défaut dans le code de la bibliothèque ; les planchers sont tenus. Décisions de l'Atelier
Master : 95e7116 reste le commit à prendre pour les logiciels ; seule une version publique attend ;
les quatre défauts se corrigent dans une petite passe, avec un nouveau passage du banc, puis un audit
de suivi n° 8 limité à eux et à leur diff. Remarque à traiter dans la même passe : rejouer les
mutations de `morceau`, `a_empreinte`, `releve` et `pas_de_veille`.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12h-1 | mineur, 5b | racine | Dans le banc, une mesure absente vaut zéro, et zéro passe (compteurs non lus, temps de processeur refusé, liste de fils vide) | fermé au suivi n° 8 (17bce41) |
| A12h-2 | mineur, 6 | racine | `CARTE.md` ne cite pas `theme_winit` | fermé au suivi n° 8 (995b5af) |
| A12h-3 | mineur, 6 | racine | `ORGANIGRAMME.md` §12 garde un doute périmé sur les essais SendInput | fermé au suivi n° 8 (995b5af) |
| A12h-4 | mineur, 1 | racine | L'en-tête de `examples/demo.rs` met dans le petit menu deux actions qui n'y sont pas | fermé au suivi n° 8 (995b5af) |

**Un recul manqué par cet audit**, trouvé le 15 déc. à la lecture par l'Atelier de PowerPeek : depuis
d119499, un chemin réseau collé derrière un « ? » (`mot?\\serveur\partage`) restait lisible au
journal. État : corrigé selon nous, commits c7a40ed et 776c596 ; ils couvrent aussi les points, « … »
et « % » collés devant. Ce qui reste lisible est dans `docs/SECURITE.md`, « Ce qui n'est pas couvert ».

**L'audit de suivi n° 8 couvre les quatre A12h et tout le diff depuis 95e7116** (décision de
l'Atelier Master, 15 déc.), et non plus eux seuls. À cause de ce recul, Vocalis et KVMSoft livrent sur
le `main` qui porte ces corrections, et non sur 95e7116.

## Huitième audit de suivi (15 déc., sur `main` 4a03311, diff 95e7116..4a03311)

Rapport : `docs/audits/2026-12-15-suivi-8.md`. **Pas à la hauteur** : la correction du chemin réseau
collé (c7a40ed, 776c596) a créé un recul majeur au journal. A12h-1 à A12h-4 sont fermés ; les six
conditions passent ; le banc et la sobriété valent encore. La comparaison de 776c596 (« aucun n'est
moins bien caché ») était fausse : elle n'essayait pas les formes du recul. Décisions de l'Atelier
Master : corriger la cause, pas les exemples ; couvrir aussi ces formes en début de texte ; un essai
au hasard garde la règle elle-même ; la comparaison avec 8a7287d est refaite et ses formes restent
dans le dépôt ; aucun logiciel ne livre sur 4a03311 ni ne revient à 95e7116 ; puis un audit n° 9
limité à `journal/coeur` et aux documents touchés.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12i-1 | **majeur**, 5a | `journal/coeur` | Derrière `...`, `…`, un point ou `%` collés, la règle réseau retire le premier mot et laisse lire la suite d'un chemin, d'un nom ou d'une adresse | fermé (suivi n° 9), commits 72b45c8 à b18beb2 |
| A12i-2 | mineur, 5b | `journal/coeur` | L'essai des signes collés ne tire que des serveurs d'un seul mot | fermé (suivi n° 9), commits 72b45c8 à b18beb2 |
| A12i-3 | mineur, 6 | racine | `SECURITE.md` : « quel que soit le signe » est faux, et ce qui reste lisible n'est pas tout dit | fermé (suivi n° 9), commits 72b45c8 à b18beb2 |
| A12i-4 | mineur, 5a | `journal/coeur` | Deux adresses matérielles séparées par une insécable : la fin de la seconde reste lisible | fermé (suivi n° 9), commits 72b45c8 à b18beb2 |

## Neuvième audit de suivi (15 déc., sur `main` c07d7e1, diff 4a03311..c07d7e1)

Rapport : `docs/audits/2026-12-15-suivi-9.md`. **Pas à la hauteur**, de peu : A12i-1 à A12i-4 sont
fermés, les six conditions passent, le nouveau principe du nettoyage est bon et reste. Quatre défauts
neufs dans `journal/coeur` ; deux, mineurs, bloquent par la baisse de leur note. Décisions de l'Atelier
Master : corriger A12j-1 d'abord, sans changer ce qui est caché ; déclarer A12j-2 plutôt que relire nos
propres marques ; puis un audit n° 10 limité à ce diff et à ces quatre défauts. D'ici là, aucune
version publique d'un logiciel avec ce journal.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12j-1 | moyen, 5a | `journal/coeur` | 64 Kio de `?` coûtent la longueur fois le nombre de noms : 38 s avec 256 noms | fermé (suivi n° 10), commit b9714f9 |
| A12j-2 | mineur, 5a | `journal/coeur` | Une marque déjà dans le texte d'origine échappe à la garantie | fermé (suivi n° 11), commit 9fa927f |
| A12j-3 | mineur, 4 (bloquant par la note) | `journal/coeur` | Oublier `SEULES` passe en silence | fermé (suivi n° 10), commit 3783b96 |
| A12j-4 | mineur, 1 (bloquant par la note) | `journal/coeur` | Le commentaire de `REGLES` dit que l'ordre ne compte pas | fermé (suivi n° 10), commit 3783b96 |

Remarques du rapport traitées dans la même passe : R-1 et R-5 (`docs/SECURITE.md`), R-4 (la phrase sur
les pertes ne vaut que pour nos tirages), R-6 (la garantie compte les mots de moins de trois lettres).

## Dixième audit de suivi (15 déc., sur `main` 6cbda06, diff c07d7e1..6cbda06)

Rapport : `docs/audits/2026-12-15-suivi-10.md`. **À la hauteur**, de peu : A12j-1, A12j-3 et A12j-4 sont
fermés, les six conditions passent, la note est 9,5. L'Atelier Master lève le blocage des versions
publiques à partir de 6cbda06, jamais sur c07d7e1 ni avant.

**La réserve de l'auditeur** : ce verdict tient à son choix de compter le reste d'A12j-2 une seule fois, en
5a. Compté aussi en fidélité de la racine, il ferait « pas à la hauteur ». L'Atelier Master accepte ce
choix : ce n'est pas un recul (c07d7e1 fait pareil), et il faut qu'un logiciel écrive lui-même une de nos
marques avec une donnée collée. **A12j-2 bloquera s'il reste « en partie » au prochain audit.**

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12j-2 (reste) | mineur, 5a | `journal/coeur` | La déclaration disait cachée une donnée collée à `#numéro-…` ou à `%USERPROFILE%`, et l'essai l'excusait sans le dire | fermé (suivi n° 11), commit 9fa927f |
| A12k-1 | mineur, 1 | `journal/coeur` | Le commentaire de `morceau_d_un_nom` disait « la seule exception » : il y en a deux | fermé (suivi n° 11), commit 9fa927f |

Relu par l'Atelier Master le 15 déc. : l'essai excusait encore un dossier du profil devant un blanc, alors
que `docs/SECURITE.md` ne le disait pas. Rien ne s'y lit : l'excuse est resserrée. Le tirage des signes
collés a montré qu'un signe derrière `C:\…` laisse lire la suite : déclaré.

Remarques traitées dans la même passe : R-1 et R-2 (un essai de temps qui compare deux lignes, et ne dépend
plus de la machine), R-3 (la longueur des noms, `docs/MUTATIONS.md`), R-4 (l'essai tire les marques de
`MARQUES`), R-5 (`journal/LISEZ-MOI.md`), R-6 (l'arrondi d'un début illisible). Ce que le nettoyage rend ne
change pas.

## Onzième audit de suivi (16 déc., sur `main` fe61251, diff 6cbda06..fe61251)

Rapport : `docs/audits/2026-12-16-suivi-11.md`. **Pas à la hauteur**, de peu, par A12l-1 seul : les six
conditions passent, A12j-2 et A12k-1 sont fermés, la garde des boutons sensibles tient. La note de la racine
pour la facilité à modifier passe de 10 à 8,5. Décision de l'Atelier Master : aucune version publique d'un
logiciel sur fe61251 avant l'audit n° 12 ; 6cbda06 et e77f8cb restent permis.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12l-1 | mineur, 4 (bloquant par la note) | racine | Un bouton qui efface, ajouté sans `sensible`, ne se voit nulle part | fermé (suivi n° 12), commit fd0cf84 |

Remarques traitées dans la même passe : R-1 (« Entrée ou Espace », `docs/SECURITE.md`) ; R-2 (un essai du
branchement de la garde, par une image entière de la fenêtre sans Windows) ; R-3 (`refus.rs` et
`sensible.rs`, `docs/MUTATIONS.md`) ; R-4 (les trois cas d'A12j-2, `docs/ORGANIGRAMME-JOURNAL.md`) ; R-6 (un
essai pour chaque question) ; et l'entrée de relecture demandée par E3.

**R-6 était plus large** : `Parametres::aller_a` et une page disparue ne refermaient aucune des deux questions.
Un seul endroit de la bibliothèque change maintenant de page (`montrer_la_page`), et un champ neuf de `Parametres` n'y compile
pas tant qu'on n'a pas décidé s'il se remet à zéro.

Pas traitées : R-5 (l'essai du pont refuse aussi une crate `accesskit_…` qui ne serait pas le pont : le bon
côté où se tromper, dit l'auditeur) et R-7 (un appui commencé pendant la garde retire l'alerte sans rien
faire : sans danger).

## Douzième audit de suivi (16 déc., sur `main` 9a349be, diff fe61251..9a349be)

Rapport : `docs/audits/2026-12-16-suivi-12.md`. **Pas à la hauteur**, de très peu, par A12m-1 seul : A12l-1 et
la remarque R-6 du n° 11 sont fermés, les six conditions passent, la note est 9,5. La note de la racine pour la
fidélité au plan passe de 10 à 9,5. Décision de l'Atelier Master : le verdict est gardé ; un contrôle de ces
seules lignes suffira, sans refaire un audit entier. D'ici là, aucune version publique d'un logiciel sur fe61251
ni 9a349be ; 6cbda06 et e77f8cb restent permis.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12m-1 | mineur, 6 (bloquant par la note) | racine | `SECURITE.md` dit que la question se referme « par quelque chemin que ce soit » : faux si un logiciel écrit le champ public `page` | fermé (contrôle du suivi n° 12), commit 39b339c |

Le champ `page` reste public (décision de l'Atelier Master) : le fermer casserait l'interface publique, et aucun
logiciel ne l'écrit.

Remarques traitées dans la même passe : R-1 (« jamais une aide », au-dessus de `PERMISES`) et R-2 (un essai pour
la page disparue). Pas traitées : R-3 (la règle « une ligne permise ne sert qu'une fois » marche, sans essai à
elle) et R-4 (le modèle des deux relectures n'est pas connu de façon sûre).

**Contrôle du 16 déc., sur `main` 4ea380e** (diff 9a349be..4ea380e) :
`docs/audits/2026-12-16-suivi-12-controle.md`. **À la hauteur** : A12m-1 est fermé, aucun défaut neuf, la note est
10. La réserve du rapport (deux passages GitHub encore en cours) est levée par l'Atelier Master, qui les a lus
réussis : 49693279272 (vérifications) et 49693279422 (sobriété). **Le blocage des versions publiques est levé** :
4ea380e est permis, comme 6cbda06 et e77f8cb ; fe61251 et 9a349be ne le sont pas.

## Treizième audit de suivi (16 déc., sur `main` 539feb9, diff 4ea380e..539feb9)

Rapport : `docs/audits/2026-12-16-suivi-13.md`. **Pas à la hauteur** : le délai après un focus posé par un autre
programme se contournait. Rien n'est exposé aujourd'hui (le pont est coupé). Les six conditions passent ; la note
de la racine est 8,5. Décision de l'Atelier Master : tout se corrige en un seul lot, puis un contrôle court, limité
à ces points. D'ici là, aucune version publique d'un logiciel sur 539feb9 ni 922ff10 ; 4ea380e, 6cbda06 et e77f8cb
restent permis.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A12n-1 | majeur, 5a (bloquant) | racine | une seconde demande de focus, qu'egui écarte, efface le délai | fermé (contrôle du suivi n° 13), commit 5074df5 : le greffon regarde où egui a mis le focus |
| A12n-2 | moyen, 5a (bloquant par la note) | racine | un contrôle qui devient sensible sous le focus n'a pas de délai ; un « oui » prend le numéro et le focus de sa question | fermé (contrôle du suivi n° 13), commit 5074df5 : le délai part aussi à ce moment, et chaque contrôle sensible a son numéro |
| A12n-3 | mineur, 6 (bloquant par la note) | racine | une touche tenue depuis une autre fenêtre passe pour un appui neuf | fermé (contrôle du suivi n° 13), commit 5074df5 : le délai part aussi au retour de la fenêtre ; le reste est déclaré |
| A12n-4 | moyen, 4 (bloquant par la note) | racine | un interrupteur qui coupe une protection, oublié sans `sensible`, ne se voit nulle part | fermé (contrôle du suivi n° 13), commit 5074df5 : `tests/oublis_des_parametres.rs`, changement type n° 5 |
| A12n-5 | moyen, 5b (bloquant par la note) | racine | quatre fautes du délai passent tous les essais | fermé (contrôle du suivi n° 13), commit 5074df5 : `tests/boutons_sensibles/delai.rs` |

Remarques traitées dans la même passe : R-1 (une touche tenue ouvrait une question et la confirmait : elle ne
confirme plus jamais) et R-2 (un mot de recherche oublié dans `parametres/pages.rs` : un essai le voit, et le §15 de
l'organigramme cite le fichier).

**Contrôle du 16 déc., sur `main` 9c259c4** (diff 539feb9..9c259c4) : `docs/audits/2026-12-16-suivi-13-controle.md`.
**À la hauteur** : A12n-1 à A12n-5, R-1 et R-2 sont fermés, la note est 9,5. Les trois passages GitHub
(49721244130, 49721244737, 49721248034), déclarés dans le rapport, ont été lus réussis par l'Atelier Master. **Le
blocage des versions publiques est levé sur 9c259c4** ; 4ea380e, 6cbda06 et e77f8cb restent permis ; fe61251,
9a349be, 922ff10 et 539feb9 ne le sont pas.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A13c-1 | mineur, 5a | racine | après « Non » au clavier, le focus est perdu ; Tab repart de la recherche | fermé (suivi n° 14), commit b48d3b1 : le focus revient au bouton de la question, la touche une fois relâchée |
| A13c-2 | mineur, 5b | racine | aucun essai ne tient la remise à zéro de l'heure de l'accent (`simple.rs`) | fermé (suivi n° 14), commit b48d3b1 : `fenetre_simple_un_accent_sensible_revenu_attend_de_nouveau` |

**Décision de l'Atelier Master sur la baisse des notes** : 5a et 5b sont un demi-point sous le contrôle du n° 12,
mais la règle compte la baisse « entre deux audits », donc depuis le n° 13 : aucune baisse. En contrepartie,
A13c-1 et A13c-2 doivent être corrigés avant le prochain audit : s'ils restent ouverts, il les jugera bloquants.

Remarques traitées dans la même passe, dans les textes : R-1 (le délai de répétition « plus long que celui
d'origine »), R-2 (un numéro par ligne d'une liste, une clé par objet), R-3 (ne jamais poser soi-même le focus sur
un bouton sensible) et R-4 (ce que l'essai des mots de recherche lit vraiment, au §15).

**Signalé après ce contrôle, par PowerPeek (16 déc.)** : un effet de la correction du n° 13, à juger avec A13c-1 et
A13c-2 par le prochain audit.

| Défaut | Paquet | En bref | État |
|---|---|---|---|
| Volet trop haut | racine | chaque appareil au petit bouton sensible grandit le volet de 2 points (`src/dessin/briques/appareil.rs`) | fermé (suivi n° 14), commit 9be3fd9 : `volet_un_bouton_sensible_ne_grandit_pas_le_volet` |

Décision de l'Atelier Master : le prochain audit part au prochain vrai changement de la bibliothèque, ou dès qu'un
logiciel a besoin de ces corrections en version publique, et dans tous les cas avant d'activer `accesskit`. D'ici
là, les logiciels restent sur 9c259c4.

## Quatorzième audit de suivi (18 déc., sur `main` 0496eb5, diff 9c259c4..0496eb5)

Rapport : `docs/audits/2026-12-18-suivi-14.md`. Déclenché par KVMSoft, qui demande en version publique la correction
du volet qui ne s'ouvrait plus au clic gauche (C-146, b79493d). Il couvre b48d3b1, bdb1193, 9be3fd9, 949303c et
b79493d. **À la hauteur**, sous réserve d'E1, que l'auditeur ne pouvait pas lancer. L'Atelier Master a vérifié E1 :
`verifier-branche` LIVRABLE après b79493d, et 0496eb5 ne touche que la documentation. Les vérifications GitHub de
b79493d sont réussies (passage n° 50277136005). La note de la racine reste 9,5 (5a et 5b à 9,5, le reste à 10) ;
`ic-coeur` est à 10 partout ; aucune note ne baisse. **Le blocage des versions publiques est levé sur 0496eb5 et
b79493d** ; 9c259c4, 4ea380e, 6cbda06 et e77f8cb restent permis.

A13c-1, A13c-2 et « Volet trop haut » sont fermés (tableaux du n° 13).

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A14-1 | mineur, 5a | racine | quand Windows refuse l'opacité, `surface_prete` n'est jamais posée : le clic ferme à l'aveugle, et un volet montré puis vu réduit peut encore se bloquer comme avant C-146 ; non écrit | fermé (suivi n° 15), commit 61c50d4 : le clic lit une poignée à part, retenue même sans opacité ; `sans_opacite_le_clic_regarde_quand_meme_la_fenetre` |
| A14-2 | mineur, 5b | racine | les lectures de Windows du bord ne sont essayées qu'avec une poignée nulle ou inexistante : quatre fautes passent (`montree_pour_windows` inversé, `visible` de `deja_montree` inversé, réveil de la surveillance retiré, appel de `volet/app.rs` retiré) | fermé (suivi n° 15), commit 61c50d4 : `tests/clic_sur_le_volet.rs` sur la vraie fenêtre voilée, et le réveil vérifié ; les quatre fautes échouent |

Remarques, non notées : R-1 (dans `cacher`, noter « rien d'ouvert » avant de cacher la fenêtre), R-2 (écrire au
C-146 le risque d'abandon à tort à 2 s, au retour de veille ou sur un PC chargé), R-3 (le commentaire de
`volet/app.rs` sur la logique ne cite pas la surveillance ; `docs/ETAT.md` omettait b48d3b1). Traitées toutes les
trois avec A14-1 et A14-2.

Décision de l'Atelier Master : A14-1 et A14-2 se corrigent avant le prochain audit, avec le prochain vrai changement
de la bibliothèque. S'ils restent ouverts deux audits de suite, ils deviendront bloquants.

## Quinzième audit de suivi (23 déc., sur `main` 61c50d4, diff 0496eb5..61c50d4)

Rapport : `docs/audits/2026-12-23-suivi-15.md`. Il juge les corrections d'A14-1 et d'A14-2 (61c50d4) ; 440f199 ne
touche que la documentation. **À la hauteur**, sous réserve d'E1 et d'E4, que l'auditeur ne pouvait pas contrôler.
A14-1 et A14-2 sont fermés (tableau du n° 14) ; R-1 à R-3 sont faites. L'Atelier Master a relu les trois preuves.

- **E1** : `verifier-branche` LIVRABLE sur 61c50d4 exactement (1 210 essais), et les vérifications GitHub de ce
  commit sont réussies (passage n° 51273946688).
- **E4** : la sobriété et le banc n'avaient pas été relancés depuis 949303c, donc jamais avec C-146 (b79493d) ;
  l'audit n° 14 ne l'avait pas relevé. Décision de l'Atelier Master : aucune version publique sur 61c50d4 tant que
  les deux passages sur ce commit ne sont pas verts et qu'il ne l'a pas écrit ; 0496eb5 reste permis. **Les deux passages
  sont verts** (23 déc.) : sobriété n° 51277896150, 17 budgets tenus sur 17 ; banc n° 51277900361, 0 écart sur 8
  vérifications. **Réserve levée par l'Atelier Master (23 déc.) : versions publiques permises sur 61c50d4**, et sur
  e0b8119, qui ne touche que la documentation ; les commits déjà permis le restent.
- **À surveiller** : la préparation de la fenêtre, 272 ms pour une limite de 281 (essais de 258 à 327). Si le
  prochain passage la dépasse, le relancer une fois avant de chercher une cause, et donner les deux chiffres à
  l'Atelier Master.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A15-1 | mineur, 5a | racine | l'ouverture par le logiciel (`ouvrir_le_volet`, C-123) ne regarde pas Windows : volet noté ouvert mais vu réduit, elle reste sans effet jusqu'au prochain clic sur l'icône ; présent avant ce diff | fermé (suivi n° 16), commit c134f8f : elle lit la même poignée que le clic et redemande le volet ; `ouvrir_le_volet_par_le_logiciel` (pas montré, montré, aucune fenêtre connue) |

**Décision de l'Atelier Master sur la note** : A15-1 était la remarque S-3 de l'auditeur ; relue et confirmée, elle
est inscrite comme défaut. 5a de la racine est donc à 9,5 au lieu de 10 : aucune baisse depuis le n° 14. 5b passe à
10, le reste est à 10 ; `ic-coeur` est à 10 partout. Note du projet : 9,5.

Remarques, non notées : S-1 (le scénario « réduit » de `tests/clic_sur_le_volet.rs` sans le réveil fait par
l'essai), S-2 (la phrase de `docs/ETAT.md` sur la seule preuve ; faite), S-4 (la doc d'`Aiguillage::Envoye` quand
`surface_prete` vaut 0). S-1 et S-4 sont faites
avec A15-1 : pour S-1, la fenêtre de l'essai refuse tout réveil du dehors, car retirer le seul réveil de l'essai ne
prouvait rien (celui de `Demandes::send` la remontrait).

## Seizième audit de suivi (27 déc., sur `main` 437d348, diff 61c50d4..437d348)

Rapport : `docs/audits/2026-12-27-suivi-16.md`. Il juge la correction d'A15-1 (c134f8f) et les chemins d'Unix du
nettoyage (49b807a, 437d348). **Pas à la hauteur** : A15-1 est fermé (tableau du n° 15), S-1 et S-4 sont faites ;
cinq défauts nouveaux, tous dans des chemins d'avant ce diff, aucun créé par lui. Note du projet : 8,5
(`journal/coeur` : critère 1 à 9,5, 5a à 8,5 ; racine : 5a à 9,5 ; le reste à 10).

- **E1** : réserve levée par l'Atelier Master. `verifier-branche` LIVRABLE, 1 216 essais ; le relevé ne cite pas le
  commit, mais ses dates et l'historique local le rattachent à 437d348. Vérifications GitHub : n° 52156709573.
- **E3** : ce changement et cet audit sont inscrits dans « Relectures » de `docs/SECURITE.md`.
- **E4** : tenue. Sobriété n° 52156752961, 17 budgets sur 17 ; banc n° 52156755802, 0 écart. **La préparation de la
  fenêtre n'est plus à surveiller** (276,7 ms pour 289,7 ; l'écart avec l'ancienne version passe de 7,4 à 0,8 ms).

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A16-1 | moyen, 5a | `journal/coeur` | la fin d'un chemin d'Unix est cherchée avec les règles de Windows : `"`, `<`, `>`, `\|`, `»`, et `:` devant un chiffre l'arrêtent, et la suite se lit ; non écrit | fermé (suivi n° 17), par l'exécution ; correction : d36e904, `fin_d_unix` ; essais `un_chemin_d_unix_aux_signes_dans_un_nom_disparait`, `une_racine_ecrite_a_l_envers_garde_les_regles_de_windows` ; complété en 5c51ed0 pour un chemin écrit `\/` et pour `file:///…` ; essais `un_chemin_d_unix_aux_barres_echappees_disparait`, `l_adresse_d_un_fichier_d_unix_disparait` ; complété encore après une relecture : derrière `/media/x/Clé : …`, l'erreur part, comme avant, car un vrai numéro peut s'y trouver (`derriere_un_chemin_d_unix_un_annonceur_cache_ce_qui_le_suit`), un secret derrière `file:///data/x --api-key:` part aussi, et `file:\/\/\/…` part ; ce qui reste est écrit et figé (`ce_qui_se_lit_encore_d_un_chemin_d_unix`, `la_fin_qui_se_lit_encore_d_un_chemin_d_unix`, `ce_qui_se_lit_encore_derriere_une_lettre_et_deux_points`) |
| A16-2 | moyen, 5a | `journal/coeur` | un dossier au nom inhabituel sous une racine d'Unix ou `/home` (`[Zorglub]`, `@zorglub`, `_zorglub`) laisse lire le chemin entier ; `~nom/`, `$HOME/…`, un chemin relatif à `/`, `file://localhost/…` à espace : non écrits | fermé (suivi n° 17), par l'exécution ; correction : d36e904 ; essais `un_chemin_d_unix_au_nom_qui_commence_par_un_signe_disparait`, `un_profil_d_unix_connu_disparait_entier` ; les autres formes écrites dans `docs/SECURITE.md` et `journal/LISEZ-MOI.md` |
| A16-3 | mineur, 1 | `journal/coeur` | le commentaire de `RACINES` dit `/dev` et `/etc` pareils chez tout le monde : faux pour `/dev/disk/by-…` et `/etc/NetworkManager/…` | fermé (suivi n° 17), par l'exécution ; correction : d36e904, ces dossiers sont dans `RACINES` ; essai `les_noms_des_disques_et_des_reseaux_d_unix_disparaissent` |
| A16-4 | mineur, 5a | `journal/coeur` | `a\b` suivi d'une longue suite de `/` : le temps croît comme le carré (0,4 s au plus par ligne livrée) | fermé (suivi n° 17), par l'exécution ; correction : d36e904 ; essai `un_chemin_sans_fin_ne_traine_pas` (11 s avant, 70 ms après, à 48 000 signes) ; même défaut trouvé et corrigé pour les mots annonceurs collés (`n°n°n°…` : 8 s avant, moins de 0,25 s après, à 64 Kio ; même essai, et `un_mot_ou_un_nom_sans_fin_se_cache`) |
| A16-5 | mineur, 5a | racine | une ouverture demandée par le logiciel pendant le fondu de fermeture du volet (83 ms) est perdue, sans trace | fermé (suivi n° 17), par la lecture seule (le volet n'a pas tourné) ; correction : cc26fb4, complété en 5c51ed0 (un clic venu après la demande ferme) ; essais `le_volet_redemande_pendant_sa_fermeture_se_rouvre`, `un_clic_pendant_la_fermeture_ne_rouvre_pas`, `le_volet_redemande_avant_sa_fermeture_reste`, `un_clic_venu_apres_la_demande_du_logiciel_ferme`, `un_clic_pendant_la_lecture_de_la_demande_ferme` (les deux fils au même moment) |

Décisions de l'Atelier Master (27 déc.) :

- **aucune version publique sur 437d348**. Les versions publiques déjà permises le restent pour un logiciel
  **Windows seul**. Pour un logiciel qui tourne sous Linux ou sur un Mac, elles ne le sont plus : ces commits
  laissent lire encore plus de chemins. Elles attendent l'audit n° 17 ;
- une version d'essai pour le propriétaire peut prendre 437d348, qui cache plus que les commits d'avant ;
- les cinq défauts se corrigent tout de suite. Pour A16-3, `/dev/disk/by-…` et `/etc/NetworkManager/…` se cachent,
  au lieu de seulement changer le commentaire ;
- ce qui reste lisible après la correction s'écrit, forme par forme, dans `docs/SECURITE.md` et
  `journal/LISEZ-MOI.md` : une fuite connue mais non écrite serait de nouveau un défaut moyen.

Remarques, non notées : R-1 (une image dessinée entre la pose de l'alerte et la lecture de la demande peut la
prendre, puis la réouverture la retirer ; quelques millisecondes, jamais observé), R-2 (écrire ` : ` après un
chemin, à dire dans `journal/LISEZ-MOI.md`), R-3 (deux essais de plus, et des racines d'Unix dans les tirages au
hasard), R-4 (`docs/COMPORTEMENTS.md` ne cite pas le nouvel essai de l'alerte ; des lignes de `docs/MUTATIONS.md` à
rafraîchir), R-5 (l'`assert!` de `sourde.rs` ne peut pas faire échouer l'essai). R-2 à R-5 sont faites avec les corrections, sur
demande de l'Atelier Master : R-3 et ses tirages en d36e904, R-5 en cc26fb4, R-2 et R-4 dans les documents.

## Dix-septième audit de suivi (28 déc., sur `main` 3a4870d, diff fe9b77c..3a4870d)

Rapport : `docs/audits/2026-12-28-suivi-17.md`. Il juge les corrections d'A16-1 à A16-5. **À la hauteur** : les cinq
sont fermés, A16-1 à A16-4 par l'exécution, A16-5 par la lecture seule ; aucun défaut nouveau. Note du projet : 10,
partout.

- **E1** : `verifier-branche` LIVRABLE, 1 242 essais ; le relevé ne cite ni le dépôt, ni le commit, ni le verdict
  (R-5). Vérifications GitHub : n° 52197713440, réussies.
- **E3** : ce changement et cet audit sont inscrits dans « Relectures » de `docs/SECURITE.md`.
- **E4** : tenue. Sobriété n° 52197725214, 17 budgets sur 17 ; banc n° 52197728188, réussi.

Décisions de l'Atelier Master (28 déc.) :

- **versions publiques permises sur 3a4870d**, aussi pour un logiciel qui tourne sous Linux ou sur un Mac. Sur
  437d348, elles restent interdites ;
- R-1 d'abord, avant tout autre changement du nettoyage : une relecture suffit, pas d'audit.

Remarques, non notées : R-1 (`bout.max(fin_d_unix(c, i))`, `journal/coeur/src/nettoyage/chemins.rs`, est juste, mais
aucun essai ne le tient ; `docs/SECURITE.md` annonce deux exceptions à la garantie, il en manque une), R-2 (`VIDAGE_MAX`
est un seuil, pas un maximum ; mesurer deux fois avant de refuser), R-3 (rien ne compare les deux listes de limites,
`docs/SECURITE.md` et `journal/LISEZ-MOI.md`), R-4 (la R-1 du n° 16 demeure, très rare), R-5 (le relevé de
`verifier-branche` : à faire dans les outils communs). R-1 à R-3 sont faites : 151ab70 (l'essai
`un_chemin_d_unix_trop_long_pour_etre_relu_garde_sa_fin`), 714d29d (`COMPARE_DES`, et un refus se mesure deux fois)
et d698ff3 (`journal/coeur/tests/essais/limites.rs`).

## Dix-huitième audit de suivi (28 déc., sur la branche `secret-option` e71a14d, diff 852a269..e71a14d)

Rapport : `docs/audits/2026-12-28-suivi-18.md`. Il juge, avant leur intégration, le secret d'une option et le numéro
donné en groupe. **Pas à la hauteur** : trois défauts nouveaux ; `journal/coeur` passe de 10 à 9 en fidélité
(critère 6) et de 10 à 9,5 pour ses essais (5b). Aucun défaut ancien n'était ouvert.

- **E1** : passée avec une réserve, le relevé de `verifier-branche` ne cite ni le commit ni le verdict (R-5).
- **E3** : passée avec une réserve, levée en inscrivant ce changement et cet audit dans « Relectures » de
  `docs/SECURITE.md`.
- **E4** : passée ; les budgets n'ont pas été remesurés, rien qui tourne au repos n'est touché.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A18-1 | moyen, 6 | `journal/coeur` | la limite « une ligne sur un million environ change encore au second nettoyage » a été retirée, mais elle est encore vraie (`S/N:\4C53" série"`) ; rien ne se lit | fermé (suivi n° 19), par l'exécution ; correction : 7971a67 : la phrase est remise dans `docs/SECURITE.md`, et les trois promesses sans réserve y renvoient ; essai `ce_qui_change_encore_au_second_nettoyage` |
| A18-2 | mineur, 6 | `journal/coeur` | `"SN", «» 4C530001234` (et `“”`) se lit en entier, `main` le cachait ; non écrit | fermé (suivi n° 19), par l'exécution ; correction : 7971a67 : écrit comme limite et figé (`ce_qui_se_lit_encore_pres_d_un_groupe`), le code au chantier suivant |
| A18-3 | mineur, 5b | `journal/coeur` | aucun essai ne tient l'accent grave de `DEVANT_UNE_OPTION`, ni le blanc devant un guillemet dans `groupes.rs` | fermé (suivi n° 19), par l'exécution ; correction : 7971a67 : `une_option_se_reconnait_derriere_chaque_signe_annonce`, `la_suite_d_un_groupe_part_avec_lui`, vus échouer avec la faute |

Décisions de l'Atelier Master (28 déc.) :

- ne pas intégrer la branche avant un audit n° 19, limité au diff depuis e71a14d ;
- A18-2 s'écrit comme limite dans cette branche ; `«»` et `“”` vides se comporteront comme `""` dans le chantier
  suivant, avec `["SN:", "…"]` et les noms entre guillemets typographiques ;
- les autres points jugés par l'audit (a2, a3, b à g) sont acceptés comme limites ;
- un écart connu s'écrit avant l'audit n° 19 : un mot annonceur ou une option collés à un signe qui n'annonce rien
  (`{serial}: 4C53…`, `**Serial**: 4C53…`), et ce qui suit un `;` ou un `|`, se lisent. `main` (852a269) fait de même
  pour les mots annonceurs ; le code se corrige au chantier suivant.

Remarques, non notées : R-1 (aucune mesure de mutation de `groupes.rs` ni des lignes changées), R-2 (sept fautes non
vues, surtout « cache trop »), R-3 (citer deux exemples dans `docs/SECURITE.md`), R-4 (`["SN:", "…"]` en premier
après la branche), R-5 (le relevé pour E1). R-2 et R-3 sont faites avec les corrections (7971a67) ; R-1
est inscrite par 528688d. La mesure est dans `docs/MUTATIONS.md` : 259 mutations, 18 non vues, dont neuf changeaient un résultat ; un essai
voit maintenant chacune.

## Dix-neuvième audit de suivi (28 déc., sur la branche `secret-option` c3b1fd1, diff e71a14d..c3b1fd1)

Rapport : `docs/audits/2026-12-28-suivi-19.md`. Il ferme A18-1, A18-2 et A18-3, et trouve quatre défauts dans les essais
et les textes ; le code livré est jugé juste. **Pas à la hauteur** : les essais de `journal/coeur` (5b) passent de 9,5
à 9 ; la fidélité (critère 6) reste à 9.

- **E1** : passée avec une réserve, le relevé de `verifier-branche` ne cite ni le commit ni le verdict (déjà dit aux
  n° 17 et 18).
- **E3** : passée ; cet audit est inscrit dans « Relectures » de `docs/SECURITE.md`.
- **E4** : passée, aucun code changé.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A19-1 | mineur, 6 | `journal/coeur` | deux phrases de `docs/SECURITE.md` promettent trop : `SN: () 4C53…` et `(SN), 4C53…` se lisent | fermé (suivi n° 20), par l'exécution ; correction : 9028a69 : phrases refaites, exemples figés (`ce_qui_se_lit_encore_derriere_un_signe_colle`) |
| A19-2 | mineur, 6 | `journal/coeur` | un message coupé à 16 000 signes au milieu d'une marque change d'empreinte au second nettoyage ; non écrit | fermé (suivi n° 20), par l'exécution ; correction : 9028a69 : écrit, et figé (`ce_qui_change_encore_au_second_nettoyage`) |
| A19-3 | moyen, 5b | `journal/coeur` | `une_option_ne_cache_jamais_moins_que_le_mot` échoue parfois sur le code bon ; la promesse a une exception | fermé (suivi n° 20), par l'exécution ; correction : 9028a69 : l'exception est écrite (`docs/DECISIONS.md`, n° 31) et figée (`une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot`) ; l'essai au hasard, qui n'écarte qu'elle, est maintenant dans `journal/coeur/src/nettoyage/essais/options.rs` |
| A19-4 | mineur, 5b | `journal/coeur` | aucun essai ne tient un filtre de `numeros.rs` (`"SN", :[]4C530001234`) | fermé (suivi n° 20), par l'exécution ; correction : 9028a69 : `une_parenthese_derriere_une_virgule_et_un_signe_ne_ferme_rien`, vu échouer sans le filtre |

Décisions de l'Atelier Master (28 déc.) :

- le nettoyage ne change pas pour A19-3 : l'exception s'écrit, et l'essai au hasard écarte cette seule forme ;
- avant l'audit n° 20, chaque essai au hasard du paquet passe 5 000 000 de tirages sans échec, et chaque phrase absolue
  sur le journal est essayée contre un exemple contraire, puis gardée ou corrigée.

L'exception d'A19-3 existe aussi sur une seule ligne (`--cle "ab" zorglubserial--token`), ce que l'audit n'avait pas
vu : elle a la même cause et s'écrit avec l'autre (accord de l'Atelier Master). Seul s'y lit ce qui vient après la
valeur de l'option ; l'essai au hasard vérifie aussi que la valeur elle-même ne se lit pas. Il échoue 5 fois sur 5
avec l'ordre inverse, avec une option rendue muette, et avec une valeur prise trop loin (sans fichier de rejeu).

Même famille : `un_champ_annonce_ne_survit_pas` refusait à tort une valeur prise en entier avec son mot pour une adresse
(`Serno.-d.LU`), ou avec la fin de son mot (`s n.-à.eU D`) ; il accepte maintenant `<adresse>` derrière ce qui reste
du mot. Les 5 000 000 de tirages en montrent trois autres, sans fuite :

- `un_mot_ordinaire_laisse_la_phrase` tirait `clé -KeY sur 12`, où `-KeY` est une option, dont la suite part comme
  `docs/SECURITE.md` le dit : il ne demande plus alors que le mot (`la clé -key #*`, `la clé -#*` pour `-xkey`,
  exemples figés) ;
- `nettoyer_deux_fois_ne_change_rien` tirait `s/n://-<adresse>;<adresse>`, dont l'empreinte change au second nettoyage,
  sur `main` aussi : la limite d'A18-1, sous une autre forme, ajoutée aux exemples figés et à `docs/SECURITE.md` ;
- `un_chemin_d_unix_aux_noms_libres_ne_survit_pas` tirait `/home/{-qzapwd : panne`, dont le nom finit comme une
  option (`pwd`) : la panne part, comme `docs/SECURITE.md` le dit. Le tirage n'a plus de « w », l'exemple est figé
  (`ce_qu_une_option_emporte_avec_elle`).

Remarques, non notées : l'inscription de R-1 du n° 18 (corrigée plus haut), trois exemples ou précisions à ajouter dans
`docs/SECURITE.md` (faits), le relevé pour E1.

## Vingtième audit de suivi (28 déc., sur la branche `secret-option` aa69836, diff c3b1fd1..aa69836)

Rapport : `docs/audits/2026-12-28-suivi-20.md`. **À la hauteur** : A19-1 à A19-4 sont fermés, par l'exécution. Un défaut
nouveau, mineur, dans les textes ; aucun code livré n'avait changé. `journal/coeur` : 10 partout, 9,5 en fidélité
(critère 6). La branche est intégrée telle quelle dans `main` (aa69836).

- **E1** : passée avec une réserve, le relevé de `verifier-branche` ne cite ni le commit ni le verdict (R-2).
- **E3** : passée ; cet audit est inscrit dans « Relectures » de `docs/SECURITE.md`.
- **E4** : passée, aucun code changé.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A20-1 | mineur, 6 | `journal/coeur` | l'exception d'A19-3 est mal décrite : (a) il y en a deux, le groupe derrière une option laisse aussi lire la suite, dès le premier passage (`app "--cle", (4C530001234) : zorglub`) ; (b) dans l'exemple à deux lignes, c'est la valeur `number` qui annonce la ligne suivante, pas `cle` | fermé (suivi n° 21), par l'exécution ; correction : a6e697c (textes, et `une_option_laisse_lire_ce_qui_suit_son_groupe`) |

Décisions de l'Atelier Master (28 déc.) :

- aa69836 s'intègre tel quel ; A20-1 et R-1 se corrigent en premier dans la branche suivante, sans changer le code du
  nettoyage pour eux ;
- la lisibilité n'est pas plafonnée à 8 : aucun changement du code n'a rendu faux les commentaires d'A20-1, ils étaient
  inexacts dès leur écriture (même lecture qu'au n° 16 pour A16-3) ;
- ordre du chantier suivant : `**Serial**: …` et `| Serial | … |`, puis `{serial}…`, `["SN:", "…"]` et les guillemets
  typographiques vides. Un audit de suivi le jugera.

Remarques, non notées : R-1 (aucun essai ne tient le `-` du domaine d'un courriel : `nom@mon-poste` doit devenir
`<adresse>` ; essai ajouté, a6e697c), R-2 (le relevé pour E1 devrait porter l'empreinte et le verdict ; fait dans les
outils communs, 3b3c2e6 : `verifier-branche` garde un relevé qui cite les deux). Corrigées toutes deux (suivi n° 21).

**Version publique** : permise sur aa69836, pour Windows, Linux et Mac (décision de l'Atelier Master, 28 déc.). Depuis
3a4870d, seul le nettoyage et des documents changent : la sobriété et le banc de 3a4870d valent encore. Les conditions
propres à chaque logiciel restent.

## Vingt et unième audit de suivi (28 déc., sur la branche `marque-collee` 7435980, diff aa69836..7435980)

Rapport : `docs/audits/2026-12-28-suivi-21.md`. Il ferme A20-1 et trouve cinq défauts, tous mineurs, dans les textes
et les essais ; le code livré est jugé bon : les cinq formes se cachent, sans recul sur une ligne plausible. **Pas à la
hauteur** : dans `journal/coeur`, la lisibilité passe de 10 à 8, les essais (5b) de 10 à 9,5, la fidélité (critère 6)
de 9,5 à 9. Les trois autres paquets restent à 10. La branche n'est pas intégrée ; `main` et la permission de version
publique sur aa69836 ne changent pas.

- **E1** : passée, par le relevé de `verifier-branche`, qui cite le commit et le verdict.
- **E3** : passée ; cet audit est inscrit dans « Relectures » de `docs/SECURITE.md`.
- **E4** : passée avec une réserve, aucun budget écrit ne vise le temps du nettoyage sur une ligne hostile (R21-3).

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A21-1 | mineur, 1 | `journal/coeur` | quatre commentaires de `numeros.rs` que le code neuf a rendus faux (`S.N.\|zorglub`, `numéro* 4C53…` se cachent) | fermé (suivi n° 22) ; correction : commit 301f3e6 |
| A21-2 | mineur, 6 | `journal/coeur` | la garantie de `docs/SECURITE.md` et `docs/ORGANIGRAMME-JOURNAL.md` ignorent `}`, `*`, le tableau, `["SN:", …]` et les fichiers neufs | fermé (suivi n° 22) ; correction : dans le commit qui inscrit cet audit |
| A21-3 | mineur, 6 | `journal/coeur` | trois phrases trop absolues sur les tableaux ; surtout, des cases collées partent ensemble (`INFO\|serial\|port ouvert\|COM3`) | fermé (suivi n° 22) ; correction : dans le commit qui inscrit cet audit (`docs/SECURITE.md`, `docs/DECISIONS.md` n° 32) et 301f3e6 (le commentaire de l'essai) |
| A21-4 | mineur, 6 | `journal/coeur` | une cause de recul n'est pas écrite : `["SN:",\|zorglub` et `["SN:",;zorglub` se lisent, `main` les cachait | corrigé selon nous, commit 301f3e6 : la première se cache (`une_liste_dont_le_nom_porte_son_signe_cache_sa_valeur`), la seconde est une limite figée (`ce_qui_se_lit_encore_dans_un_tableau_ou_une_liste`) ; les causes sont dans `docs/MUTATIONS.md` ; en partie (suivi n° 22), la suite est au n° 22 |
| A21-5 | mineur, 5b | `journal/coeur` | deux conditions qu'aucun essai ne tient (`Serial *zorglub`, `\| clé \| usb \| 4C53… \|`) | fermé (suivi n° 22), par l'exécution ; correction : commit 301f3e6 : `un_mot_entre_deux_signes_annonce_sa_valeur` et `ce_qui_n_annonce_rien_se_lit`, vus échouer sans elles |

Décisions de l'Atelier Master (28 déc.) :

- pour A21-4, la case derrière la virgule se cache ; le `;` finit un champ, là comme ailleurs : une limite écrite ;
- aucune forme neuve dans ce passage : l'audit n° 22 porte sur ces défauts et sur le diff depuis 7435980.

Remarques, non notées : R21-1 (« la seule exception » au second nettoyage : corrigé, 301f3e6), R21-2 (l'essai au hasard
ne voit pas l'excuse ôtée : laissé tel quel, l'essai fixe `seul_un_groupe_derriere_une_virgule_est_excuse` la tient),
R21-3 (le temps sur une ligne hostile) et R21-4 (le prix de `}` et de `*`) : écrits dans `docs/SECURITE.md`.

## Vingt-deuxième audit de suivi (28 déc., sur la branche `marque-collee` cea7969, diff 7435980..cea7969)

Rapport : `docs/audits/2026-12-28-suivi-22.md`. Il ferme A21-1, A21-2, A21-3 et A21-5, laisse A21-4 en partie, et trouve
deux défauts, mineurs. **Pas à la hauteur**, pour une seule note : les essais (5b) de `journal/coeur`, 9,5 contre 10 au
n° 20, à cause d'A22-2 seul. Sa lisibilité remonte à 10, sa fidélité (critère 6) à 9,5 ; les trois autres paquets restent
à 10. La branche n'est pas intégrée ; `main` et la permission de version publique sur aa69836 ne changent pas.

- **E1** : passée, par le relevé de `verifier-branche`, qui cite le commit et le verdict.
- **E3** : passée ; cet audit est inscrit dans « Relectures » de `docs/SECURITE.md`.
- **E4** : passée, avec la réserve du n° 21, maintenant écrite dans `docs/SECURITE.md`.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A21-4 (reste) | mineur, 6 | `journal/coeur` | derrière une flèche, la case d'une liste se lit encore (`["SN->",\|zorglub`, `["SN=>",\|zorglub`) ; d'un groupe ouvert devant un `\|`, seule la première case se cache (`"serial", (\|zorglub\| 4C530001234`), et cette cause n'est pas écrite | fermé (suivi n° 23), par l'exécution ; correction : commit b92bf2a : les deux se cachent (`une_liste_dont_le_nom_porte_son_signe_cache_sa_valeur`, `un_groupe_ouvert_devant_une_case_part_en_entier`) ; les causes sont dans `docs/MUTATIONS.md` |
| A22-1 | mineur, 6 | `journal/coeur` | deux phrases trop absolues : un mot ordinaire « avec son signe » ne cache pas toujours la case (`\| **Clé** : \| absente \|`), et la valeur d'une liste ne finit à son guillemet que si c'est celui du nom | fermé (suivi n° 23), par l'exécution ; correction : dans le commit qui inscrit cet audit (`docs/SECURITE.md`, `docs/DECISIONS.md` n° 32) ; la première limite est tenue par un essai (`ce_qui_se_lit_encore_dans_un_tableau_ou_une_liste`) |
| A22-2 | mineur, 5b | `journal/coeur` | dans `case_suivante`, `;`, `<`, `\` et la fin de la ligne n'ont aucun essai | fermé (suivi n° 23), par l'exécution ; correction : commit b92bf2a : `ce_qui_coupe_le_mot_de_la_case_ne_l_annonce_pas`, quatre lignes, chacune vue échouer sans son morceau |

Décisions de l'Atelier Master (28 déc.) :

- **on compare les notes au dernier audit à la hauteur et intégré**, ici le n° 20, et non au précédent : sinon un audit
  raté abaisserait le niveau exigé au suivant, et `main` y perdrait. L'écart avec l'audit précédent se donne aussi, pour
  information. Ici, face au n° 21 : lisibilité +2, essais 0, fidélité +0,5 ; face au n° 20 : essais −0,5, le reste 0 ;
- A21-4 devient bloquant s'il est encore « en partie » au n° 23 ;
- A19-4, A21-5 et A22-2 sont la même faute, un morceau de condition que rien ne tient : chaque signe et chaque
  condition d'`entourage.rs` et de `numeros/derriere.rs` est ôté un par un avant de rendre
  (résultats : `docs/MUTATIONS.md`) ;
- aucune forme neuve dans ce passage : l'audit n° 23 porte sur ces points et sur le diff depuis cea7969.

Remarques, non notées : R22-1 (les douze propriétés n'étaient pas nommées : elles le sont, `docs/MUTATIONS.md`), R22-2
(le commentaire de `finit_par_un_point` a deux exceptions très improbables : il les dit, sans changer le code).

## Vingt-troisième audit de suivi (28 déc., sur la branche `marque-collee` 8bf8957, diff cea7969..8bf8957)

Rapport : `docs/audits/2026-12-28-suivi-23.md`. **À la hauteur** : A21-4, A22-1 et A22-2 sont fermés, par l'exécution.
Deux défauts nouveaux, mineurs, restent ouverts. `journal/coeur` : 10 partout, 9,5 en fidélité (critère 6) ; les trois
autres paquets, 10. Face au n° 20, la référence : aucun écart. Face au n° 22, pour information : essais (5b) +0,5. La
branche s'intègre dans `main`, sans aucune ligne de code ni d'essai changée après 8bf8957.

- **E1** : passée, par le relevé de `verifier-branche`, qui cite le commit et le verdict.
- **E2** : passée, aucun défaut resté ouvert depuis deux audits.
- **E3** : passée ; cet audit est inscrit dans « Relectures » de `docs/SECURITE.md`.
- **E4** : non remesurée ; le diff n'ajoute ni fil, ni dépendance, ni état.

| Défaut | Classe, critère | Paquet | En bref | État |
|---|---|---|---|---|
| A23-1 | mineur, 6 | `journal/coeur` | un groupe ouvert devant un `\|` se lit derrière un nom que `}` ou `*` ferme (`"**serial**", (\|zorglub\| 4C530001234`), alors que `docs/SECURITE.md` et un commentaire le disent caché ; cea7969 cachait la case, a66359f non | **ouvert** ; les documents sont bornés dans le commit qui inscrit cet audit ; restent le code (`numeros/derriere.rs:51-53` et `:67-69`), son commentaire (`:48-49`) et un essai |
| A23-2 | mineur, 6 | `journal/coeur` | `["SN:", Some(\|zorglub`, `["SN:",>\|zorglub` et `["SN:",\\|zorglub` se lisent, a66359f les cachait ; « tous derrière un `;` » (`docs/MUTATIONS.md`) était donc faux | **ouvert** ; les documents sont bornés dans le même commit ; restent les essais (`ce_qui_se_lit_encore_dans_un_tableau_ou_une_liste`) |

Décisions de l'Atelier Master (28 déc.) :

- le verdict est gardé. L'auditeur signale deux classements discutables, chacun pouvant l'inverser ; tous deux sont
  gardés :
  - A23-1 reste en fidélité (critère 6), pas en solidité : même sorte qu'A19-1, A21-4 et A22-1, et `main` laissait déjà
    lire ces lignes. Rien de ce qui est en service ne recule par lui ;
  - A23-2 est un défaut à part, pas la suite d'A21-4 : les deux restes d'A21-4 inscrits au registre sont corrigés, et
    seul l'auditeur ferme un défaut ;
- le code d'A23-1, le commentaire et les essais attendent la prochaine branche qui touchera le nettoyage ; son audit de
  suivi les jugera. Pas de branche ni d'audit exprès : ces écritures sont très improbables dans un vrai journal.

Remarques, non notées : R23-1 (`S.N.\|ABCDEFGH` se lit, et un `/` collé part avec la valeur, `S.N./|ABCDEFGH` ; le
commentaire de `finit_par_un_point` ne cite pas `\`) et R23-2 (`| Clé := > | absente |` et `| Clé ==> | absente |` se
lisent, comme sur a66359f). Écrites dans `docs/SECURITE.md` ; le commentaire attend la même branche.

**Version publique** : permise sur le code de 8bf8957, pour Windows, Linux et Mac, dès que `main` le contient et que son
dernier commit est LIVRABLE (décision de l'Atelier Master, 28 déc.). Les conditions propres à chaque logiciel restent. Les
projets le prennent à leur prochaine version ; aucune n'est à construire exprès.
