# Les tests de mutation

Une section par paquet : `ic-coeur`, `journal-commun-coeur`, `journal-commun`.

## `ic-coeur`

Passage complet : nuit du 12 décembre 2026, sur `refonte` (9fb1518), puis les essais ajoutés
(cbb55fe et 5e41a46). Le code réécrit depuis (le placement, les règles venues des bords) a été
repassé le 12 déc. dans l'après-midi, sur `refonte` (f82c313), puis l'essai ajouté (e670a95) :
voir « Le passage sur le code réécrit » plus bas. Le code neuf ou réécrit ensuite (0ce8e24 à
0c0edee) a été passé le 12 déc. en fin d'après-midi : voir « Le passage sur le code neuf ».
Règle : 80 % au moins de mutations vues dans
les modules critiques (méthode, note 5b).

### Comment le relancer

`cargo mutants -p ic-coeur --shard k/8 --jobs 2 --timeout 60 --no-shuffle`, la nuit, chaque
tranche par `chacun-son-tour --fond` (environ 4 minutes chacune). **`TMP`, `TEMP` et `TMPDIR`
hors du dossier du dépôt** (`.Commun\.local\essais\…`) : sous le dépôt, la copie de
cargo-mutants hérite du `.cargo/config.toml` local, toutes les mutations se construisent dans
un seul dossier et les résultats sont faux (perdu une fois, le 12 déc.). Jamais
`CARGO_TARGET_DIR` sur cet appel.

### Le résultat du passage complet

Les chiffres de la nuit du 12 déc. Pour le placement et les fichiers des règles venues des
bords, réécrits depuis, les chiffres qui valent sont ceux du passage sur le code réécrit (plus
bas).

| | Premier passage | Après les essais |
|---|---|---|
| Mutations essayées (sans celles qui ne compilent pas) | 1 453 | 1 453 |
| Vues (une trop lente comptée vue) | 1 242 (85,5 %) | 1 411 (97,1 %) |
| Non vues | 211 | 42, toutes équivalentes (ci-dessous) |

Avant les essais, sept fichiers étaient sous 80 % : `theme/mesures.rs` (0 %), `gestes/temps.rs`
(60 %), `placement.rs` (66 %), `theme/formes.rs` (66 %), `textes/raccourcis.rs` (74 %),
`theme/animation.rs` (75 %), `theme/couleurs.rs` (77 %). Après : `placement.rs` 92 %,
`textes/raccourcis.rs` 92 %, `theme/couleurs.rs` 98 %, `gestes/temps.rs` 60 % (voir plus bas),
tous les autres fichiers 100 %.

### Le passage sur le code réécrit (12 déc. 2026, après-midi)

Depuis le passage complet, `placement.rs`, `placement/pixels.rs` et `gestes/secours.rs` ont été
réécrits, et les règles venues des bords ont bougé. Repassés sur `refonte` (f82c313) : tout le
placement (`placement.rs` et `placement/`) et les quatre fichiers des règles venues des bords
qui le demandaient (`gestes/secours.rs`, `gestes/attentes.rs`, `gestes/lancement.rs`,
`gestes/simple.rs`). Depuis une copie extraite par `git archive` hors du dépôt, `TMP`, `TEMP`
et `TMPDIR` dans cette copie, en quatre tranches d'environ 3 minutes, chacune par
`chacun-son-tour --fond` :

`cargo mutants -p ic-coeur -f crates/ic-coeur/src/placement.rs -f 'crates/ic-coeur/src/placement/*.rs'
-f crates/ic-coeur/src/gestes/secours.rs -f crates/ic-coeur/src/gestes/attentes.rs
-f crates/ic-coeur/src/gestes/lancement.rs -f crates/ic-coeur/src/gestes/simple.rs --shard k/4
--jobs 2 --timeout 60 --no-shuffle`

711 mutations, dont 32 qui ne compilent pas (non comptées). Aucune trop lente. Puis l'essai
ajouté (e670a95), et les 38 mutations des lignes de `couvre` et de `tient` de `loin_de`
relancées seules (`--re '^crates/ic-coeur/src/placement\.rs:45[3-5]:'`) : toutes vues.

| Fichier | Essayées | Vues avant l'essai | Vues après | Non vues |
|---|---|---|---|---|
| `placement.rs` | 256 | 255 (99,6 %) | 256 (100 %) | 0 |
| `placement/pixels.rs` | 70 | 66 (94,3 %) | 66 (94,3 %) | 4, équivalentes |
| `placement/plan.rs` | 145 | 145 (100 %) | 145 (100 %) | 0 |
| `placement/surface.rs` | 101 | 101 (100 %) | 101 (100 %) | 0 |
| `gestes/secours.rs` | 29 | 29 (100 %) | 29 (100 %) | 0 |
| `gestes/attentes.rs` | 28 | 28 (100 %) | 28 (100 %) | 0 |
| `gestes/lancement.rs` | 35 | 35 (100 %) | 35 (100 %) | 0 |
| `gestes/simple.rs` | 15 | 15 (100 %) | 15 (100 %) | 0 |
| **Total** | **679** | **674 (99,3 %)** | **675 (99,4 %)** | **4** |

La mutation vue grâce à l'essai : `placement.rs`, dans `couvre` de `loin_de`, la marge sous la
place centrée (`c[1] + h + m` en `c[1] + h - m`). Les essais regardaient le point juste à droite
de la place centrée, pas dessous : `loin_de_juste_a_cote_du_centre` le regarde maintenant des
quatre côtés, à la marge près. Aucun code redondant trouvé.

Mesurés le même jour, de la même façon, sans essai ajouté : les autres fichiers du cœur changés
depuis le passage complet (`contrat.rs`, `gestes/aiguilleur.rs`, `alerte.rs`, `clics.rs`,
`demandes.rs`, `garage.rs`, `icone.rs`, `menu.rs`, `ouverture.rs`, `presse_papiers.rs`,
`signaler.rs`, `parametres/conserver.rs`, `envois.rs`, `textes/raccourcis.rs`, `theme/animation.rs`,
`marque.rs`, `mesures.rs`, `registre.rs`, `ton.rs` ; pas `parametres/pages.rs`, en chantier) :
489 mutations, 69 qui ne compilent pas, 420 essayées, 418 vues (99,5 %, une trop lente comptée
vue : `theme/animation.rs`, `||` en `&&` dans `ouverture`), et deux non vues :
`theme/mesures.rs`, `PLACE_PETIT_GLYPHE` (`+` en `-` ou en `*`). Toutes trois réglées depuis :
voir « Le passage sur le code neuf ».

### Le passage sur le code neuf (12 déc. 2026, fin d'après-midi)

Le code du cœur ajouté ou réécrit de 0ce8e24 à 0c0edee, hors essais
(`git diff 0ce8e24 0c0edee -- crates/ic-coeur/src`) : les règles venues des bords et
`parametres/pages.rs`, réécrit en entier (le rang exhaustif `PageCommune::rang`, vérifié à la
compilation). Depuis une copie extraite par `git archive` hors du dépôt, `TMP`, `TEMP` et
`TMPDIR` dans cette copie, chaque lancement par `chacun-son-tour --fond` (moins d'une minute
chacun) :

`cargo mutants -p ic-coeur --in-diff <diff> -e crates/ic-coeur/src/parametres/pages.rs --jobs 2
--timeout 60 --no-shuffle`, puis `-f crates/ic-coeur/src/parametres/pages.rs` (le fichier
entier).

Puis, sur le commit des essais et de la règle de taille de « Signaler un problème » (d182007 ;
passé avant le recalage sur `refonte`, sous le nom 2015c1d, au même code du cœur),
la même chose pour le code neuf de ce commit (`--in-diff`, `taille_d_ouverture`), et
`theme/mesures.rs` et `theme/animation.rs` en entier (`-f`), pour les trois mutations qui
restaient.

| Fichier | Essayées | Vues | Non vues | Équivalentes | Ne compilent pas |
|---|---|---|---|---|---|
| `gestes/ouverture.rs` (`fermer_sans_choix`) | 4 | 4 | 0 | 0 | 0 |
| `gestes/secours.rs` (`message_de_panique`) | 2 | 2 | 0 | 0 | 0 |
| `gestes/toutes_faites.rs` | 2 | 2 | 0 | 0 | 1 |
| `parametres/pages.rs` (entier) | 38 | 38 | 0 | 0 | 17 |
| `gestes/signaler.rs` (`taille_d_ouverture`, après la garde de l'échelle négative) | 11 | 11 | 0 | 0 | 0 |
| `theme/mesures.rs` (entier, d182007) | 10 | 10 | 0 | 0 | 0 |
| `theme/animation.rs` (entier, d182007) | 37 | 37 | 0 | 0 | 3 |
| **Total** | **104** | **104 (100 %)** | **0** | **0** | **21** |

Le code neuf de `gestes/signaler.rs` (avant d182007), `gestes/simple.rs`, `gestes/sonde.rs` et
`theme/mesures.rs` n'est que des constantes écrites telles quelles : cargo-mutants n'y trouve
rien à changer. Aucune trop lente.

**Les 17 de `parametres/pages.rs` qui ne compilent pas.** Neuf sont refusées par les
vérifications que le fichier fait à la compilation : les mutations de `PageCommune::rang`, de
`rang_dans_toutes` (son résultat, son `==`, son `+=`) et du `+=` du bloc qui refuse un doublon
dans `TOUTES` arrêtent la compilation (« une page commune est deux fois dans
PageCommune::TOUTES », ou un débordement sous zéro) : la règle est vue par le compilateur, avant
tout essai. Les huit autres ne sont pas des mutations possibles (un `Default::default()` sur
un type qui n'en a pas : `PageCommune`, `Page`, `PageSuivie` ; le `- 1` de la longueur du
tableau rendu par `pages_communes`, qui change son type).

**Réglées dans ce passage.**
- `theme/mesures.rs`, `PLACE_PETIT_GLYPHE`, `+` en `-` et en `*` : la constante dit une règle
  (la place d'un petit glyphe dans une ligne : le glyphe à `TAILLE_PETIT`, puis `ECART_PETIT`,
  ni plus ni moins) ; l'essai `place_d_un_petit_glyphe` la fixe.
- `theme/animation.rs`, `||` en `&&` dans `ouverture` (trop lente) : l'essai
  `un_retard_ne_fait_pas_sauter_l_animation` comptait les images jusqu'à la fin de l'ouverture,
  sans borne ; une ouverture qui ne finit jamais (effets actifs, avec la mutation) le faisait
  tourner jusqu'à la limite de temps. La boucle échoue maintenant au bout de 60 images : la
  mutation est vue en moins d'une seconde.

### Relance du 15 décembre 2026 : le filet « clic en dehors » (septième audit de suivi)

Les fonctions neuves de `gestes/ouverture.rs` (`Appuis::releve`, `pas_de_veille`, C-132), depuis une
copie `git archive` hors du dépôt, en un seul lancement (`--file`, `--re` sur ces noms, `--jobs 2`,
`--timeout 60`), moins d'une minute : 14 mutations essayées, 14 vues (100 %).

### Relance du 16 décembre 2026 : les boutons sensibles (onzième audit de suivi, R-3)

Sur fd0cf84, depuis une copie `git archive` hors du dépôt, `--jobs 2`, `--timeout 60` :

| Fichier | Essais lancés | Mutations | Vues | Ne compilent pas |
|---|---|---|---|---|
| `crates/ic-coeur/src/gestes/refus.rs` | ceux d'`ic-coeur` | 6 | 6 (100 %) | 0 |
| `src/dessin/controles/sensible.rs` (racine) | `tests/boutons_sensibles.rs` **seulement** | 12 | 8 sur 8 (100 %) | 4 |

Pour la racine, toujours `-- --test boutons_sensibles` : sans ce filtre, chaque mutation lancerait aussi
les essais qui ouvrent de vraies fenêtres.

### Relance du 16 décembre 2026 : le focus posé par un autre programme (C-145)

Sur 1cb1ddb, depuis une copie `git archive` hors du dépôt, `--jobs 2`, `--timeout 60`. Les deux commits
suivants (74a3fec, 922ff10) ne touchent aucun de ces fichiers.

| Fichier | Essais lancés | Mutations | Vues | Ne compilent pas |
|---|---|---|---|---|
| `crates/ic-coeur/src/gestes/refus.rs` | ceux d'`ic-coeur` | 11 | 11 (100 %) | 0 |
| `src/dessin/controles/sensible.rs` (racine) | `tests/boutons_sensibles.rs` seulement | 18 | 12 sur 12 (100 %) | 6 |
| `src/dessin/controles/sensible/focus.rs` (racine) | `tests/boutons_sensibles.rs` seulement | 27 | 18 sur 20 | 7 |

Les deux non vues sont équivalentes : elles changent le nom du greffon (`debug_name`), qu'egui ne
donne qu'à ses mesures de performance.

### Relance du 16 décembre 2026 : le délai du focus corrigé (treizième audit de suivi)

Sur a5a23a7, depuis une copie `git archive` hors du dépôt, `--jobs 2`, `--timeout 60`, par morceaux
(`--shard`) :

| Fichier | Essais lancés | Mutations | Vues | Ne compilent pas |
|---|---|---|---|---|
| `crates/ic-coeur/src/gestes/refus.rs` | ceux d'`ic-coeur` | 11 | 11 (100 %) | 0 |
| `src/dessin/controles/sensible.rs` (racine) | `tests/boutons_sensibles.rs` seulement | 27 | 20 sur 21 | 6 |
| `src/dessin/controles/sensible/focus.rs` (racine) | `tests/boutons_sensibles.rs` seulement | 38 | 31 sur 33 | 5 |

Celle de `sensible.rs` (`est_dessine` toujours faux) a depuis son essai,
`rien_n_est_retenu_pour_un_controle_deja_dessine` : posée à la main, il la voit. Les deux de `focus.rs`
sont équivalentes (le nom du greffon, comme plus haut).

### Les mutations équivalentes (aucune entrée ne change le résultat)

- **`placement/pixels.rs`, `aire`, les deux `> 0` en `>= 0`** : un côté nul donne un produit nul,
  le même 0 que la branche « sans surface ». (Ce sont les deux `> 0` d'`ecran_de` d'avant : la
  règle de surface n'a plus qu'une copie, dans `aire`.)
- **`placement/pixels.rs`, `sature`, `>` en `>=` et `<` en `<=`** : à `i32::MAX` tout juste (ou
  `i32::MIN`), la branche rend la même valeur que la conversion. (Ce sont les deux mutations du
  repli de `vers_i32` d'avant : une seule fonction pour tout le placement.)
- **`theme/couleurs.rs`, `>` en `>=` dans `contraste`** : à luminances égales, même paire
  (passage complet ; fichier pas repassé, inchangé).
- **`gestes/temps.rs`, 2 mutations de `<impl Horodatage for Instant>::depuis`** : pas
  équivalentes, mais impossibles à essayer dans le cœur (un `Instant` ne se crée que par
  `Instant::now`, interdit au cœur par `tests/etages.rs`) ; la logique pure passe par la fausse
  horloge.

Disparues avec le code redondant retiré (ci-dessous) : les 16 mutations de la garde des zones
vides et des places de départ de `placer`, `placer_au_point` et `placer_contre_l_icone` (le
calcul commun `Pose` porte une seule garde, nécessaire), le `!` de `loin_de`, et les 4 de
`textes/raccourcis.rs` (relancé alors : 45 vues sur 45). Retirer le `!couvre` de `loin_de` a
montré des mutations de `couvre` que plus aucun essai ne voyait : `loin_de_juste_a_cote_du_centre`
les voit.

## Code redondant trouvé (traité le 12 déc., audit A12-28)

- `placer` : la garde `z[2].max(zg + 1)` / `z[3].max(zh + 1)` ne servait à rien, mais elle est
  nécessaire dans `placer_au_point` et `garder_visible` (sans elle, `clamp` plante sur une zone
  inversée). Les quatre fonctions recopiaient le même début et la même fin (zone, marge, taille
  rapetissée, `clamp` final) : c'est maintenant un seul calcul, `Pose`, qui porte la garde une
  fois.
- `placer` : les places de départ des côtés recopiaient les bornes du `clamp` final ; elles
  prennent maintenant ces bornes (`Pose::x_min`, `x_max`, `y_min`, `y_max`).
- `loin_de` : le test `!couvre` du premier `find` est retiré (une place candidate est toujours à
  `MARGE_LOIN` du point).
- `textes/raccourcis.rs` : `touche_de_fonction` et sa garde, et la branche `(Some(un), None)` de
  `touche`, sont retirées : la première lettre en majuscule, la suite telle qu'écrite, donne le
  même résultat (« f5 » : « F5 »).

## Les règles venues des bords et du dessin (A12-8, A12-20 ; 12 déc. 2026)

Premier passage, la nuit du 12 déc., sur une branche de travail depuis intégrée et
recalée : le commit qu'elle portait n'est pas dans l'histoire de `refonte`, et ces fichiers ont
changé depuis (`gestes/secours.rs` surtout, réécrit). **Les chiffres qui valent** sont ceux du
passage sur le code réécrit (section `ic-coeur`, 12 déc. après-midi, sur `refonte` (f82c313),
puis e670a95), où ces fichiers sont repassés avec le placement ; `theme/marque.rs`, changé
aussi, est repassé le même jour avec les autres fichiers changés du cœur.

| Fichier | Ce qu'il a reçu | Premier passage | Repassé le 12 déc. après-midi |
|---|---|---|---|
| `gestes/attentes.rs` | `bords/fenetres/autres/delais.rs`, `bords/reprise.rs` | 28 sur 28 | 28 sur 28 (100 %) |
| `gestes/lancement.rs` | `bords/unique/codage.rs` | 35 sur 35 | 35 sur 35 (100 %) |
| `gestes/simple.rs` | `dessin/toutes_faites/simple.rs` | 15 sur 15 | 15 sur 15 (100 %) |
| `gestes/secours.rs` | `ATTENTE_FERMETURE` (`bords/icone/fil.rs`) | 24 sur 24 | 29 sur 29 (100 %) |
| `theme/marque.rs` | `dessin/pastilles/cases.rs` | 22 sur 22 | 12 sur 12 (100 %) |
| **Total** | | **124 sur 124** | **119 sur 119 (100 %)** |

Les mutations qui ne compilent pas (un `Default::default()` sur un type qui n'en a pas :
`Marque`, `VueCase`, `GenreCase`, `Rgb`, `Duration` dans un `const fn`, `CauseDAttente`,
`Decision`, `Reprise`, `Relance`) ne sont pas comptées : 13 au dernier passage. Aucune
mutation non vue, aucune trop lente : rien à classer comme équivalent, aucun code redondant
trouvé. Les essais écrits pour ce passage
sont ceux qui partent avec les règles (bornes exactes, destruction constatée à la limite, la
dernière destruction qui l'emporte, la cause de la première attente, Entrée sur un bouton à
confirmer, les erreurs du second lancement qui se disent chacune autrement).

## `journal-commun-coeur` (le nettoyage des données privées)

Premier passage : 12 décembre 2026 (nuit), sur `audit/a12-journal-mut` (f336c78), 1 648
mutations. Puis les essais ajoutés, et les lignes non vues essayées de nouveau (546 mutations). Le
nettoyage est la partie qui doit le moins laisser passer : visé plus de 80 % par fichier.

### Comment le relancer

Depuis une copie propre du dépôt hors du dossier du dépôt (`git archive HEAD | tar -x -C …`,
sous `.Commun\.local\essais\…`) : elle n'hérite pas du `.cargo/config.toml` local. Puis, la nuit,
chaque tranche par `chacun-son-tour --fond` :

`cargo mutants -p journal-commun-coeur --shard k/16 --jobs 2 --timeout 60 --no-shuffle -o …`

avec **`TMP`, `TEMP` et `TMPDIR` hors du dépôt** (comme pour `ic-coeur`), jamais
`CARGO_TARGET_DIR`, et **`CARGO_PROFILE_TEST_OPT_LEVEL=1`** : sans lui, l'essai du piège de
64 Kio (`bornes::une_ligne_piege_ne_fait_pas_trainer`) fait passer chaque mutation de 3 à 32
secondes, et une tranche dépasse l'heure ; avec, une tranche dure 5 à 8 minutes. Aucun fichier
n'est changé (les vérifications de dépassement restent).

**Une mutation peut boucler en prenant toute la mémoire** (une boucle sans fin de `remplacer`
qui ajoute à sa sortie : 52 Go vus). La pause de `chacun-son-tour` sur la mémoire ne la
rattrape pas : surveiller les programmes d'essai sous le `TMP` choisi, et arrêter, par son
numéro, celui qui dépasse 3 Go (il compte alors comme trop lent, donc vu).

**Une propriété en échec se garde dans la copie de travail.** Quand `proptest` trouve un
contre-exemple, il l'écrit à côté des essais, dans la copie de `cargo-mutants`, et le rejoue
d'abord aux mutations suivantes de cette copie. Un contre-exemple vrai sur le code non muté (voir
plus bas, `le_sel_ne_change_que_les_codes`) fait alors « voir » toutes les mutations suivantes.
Avant de compter, relire les journaux : une mutation dont le seul essai en échec est une
propriété, avec `successes: 0`, n'est pas vue.

**Les lignes non vues se relancent seules** : un `--re` par fichier, de la forme
`^journal/coeur/src/texte\.rs:(93|183):`, depuis une copie qui porte les essais ajoutés.

### Le résultat

| | Premier passage | Après les essais |
|---|---|---|
| Mutations essayées (sans les 32 qui ne compilent pas) | 1 616 | 1 616 |
| Vues (une trop lente comptée vue) | 1 405 (86,9 %) | 1 582 (97,9 %) |
| Non vues | 211 | 34, équivalentes ou sans effet (ci-dessous) |

Par fichier (vues, avant → après) :

| Fichier | Mutations | Avant | Après |
|---|---|---|---|
| `nettoyage/adresses.rs` | 235 | 88,9 % | 98,3 % |
| `nettoyage/appareils.rs` | 69 | 84,1 % | 100 % |
| `nettoyage/caches.rs` | 32 | 71,9 % | 100 % |
| `nettoyage/chemins.rs` | 221 | 85,5 % | 96,4 % |
| `nettoyage/marques.rs` | 62 | 69,4 % | 95,2 % |
| `nettoyage/noms.rs` | 35 | 68,6 % | 100 % |
| `nettoyage/numeros.rs` | 88 | 89,8 % | 98,9 % |
| `nettoyage/plantage.rs` | 45 | 100 % | 100 % |
| `nettoyage/reseau.rs` | 51 | 88,2 % | 96,1 % |
| `nettoyage.rs` | 15 | 93,3 % | 100 % |
| `texte.rs` | 100 | 96,0 % | 97,0 % |
| `texte/mal_lu.rs` | 159 | 82,4 % | 93,7 % |
| `rapport.rs` | 22 | 100 % | 100 % |
| `rapport/horaires.rs` | 280 | 88,2 % | 99,3 % |
| `forme.rs` | 66 | 92,4 % | 100 % |
| `repetitions.rs` | 42 | 97,6 % | 97,6 % |
| `tenue.rs` | 69 | 78,3 % | 100 % |
| `tenue/declaration.rs` | 25 | 96,0 % | 100 % |

Avant les essais, quatre fichiers étaient sous 80 % : `noms.rs`, `marques.rs`, `caches.rs` et
`tenue.rs`. Après, tous sont au-dessus de 93 %.

### Les mutations non vues (aucune entrée utile ne change le résultat)

Lignes de f336c78.

- **`texte.rs:93`, la garde `fin > i` de `remplacer` (2)** : aucune règle ne rend une fin à sa
  place de départ ou avant ; la garde est défensive (sans elle, une règle fautive bouclerait).
- **`texte.rs:183`, la garde qui appelle `mal_lu::suit` (1)** : en sa place, `true` ne change
  que la vitesse ; sans lettre mal lue où la lecture s'arrête, `mal_lu::suit` ne trouve rien de
  plus.
- **`texte/mal_lu.rs:17-18`, `ici` (5)** : un nom ne commence qu'à une lettre ou à une lettre
  mal lue ; ailleurs, `suit` ne trouve rien (même derrière `%25`, qui se lit `%`).
- **`texte/mal_lu.rs:32`, `<` en `<=` (1)** : la borne de douze signes par lettre est une borne
  de vitesse ; l'atteindre pile demande sept lettres écrites en quatorze signes, que la règle
  des chemins réseau prend avant.
- **`texte/mal_lu.rs:39`, `==` en `!=` (1)** : ne change que des cas d'école, un `�` ajouté
  sans remplacer de lettre. Pas équivalente : `Hél�ène` passait tel quel (corrigé depuis, voir
  plus bas).
- **`texte/mal_lu.rs:54`, `<` en `<=` (1)** : une place complète meurt à la lettre suivante, et
  les `�` qui suivent le nom sont déjà pris avec lui.
- **`texte/mal_lu.rs:109`, la garde `o >= 0xC2` (1)** : `en_utf8` refuse de toute façon un
  premier octet plus petit (retirée depuis, voir plus bas).
- **`texte/mal_lu.rs:139`, `+` en `*` (1)** : `hexa` refuse plus de six chiffres de toute façon.
- **`nettoyage/adresses.rs:90`, `:113`, `:187`, `:190` (4)** : à `fin == i` dans
  `fin_d_adresse`, la lettre d'avant est un `/` ou une lettre (même fin) ; un domaine vide ne
  donne rien dans `courriel` ; huit ou neuf groupes ne font jamais une forme connue dans
  `groupes` ; et un groupe n'y est jamais vide (voir plus bas).
- **`nettoyage/chemins.rs`, dans `fin` (5)** : le terme `du_lecteur` ne change jamais l'arrêt
  (voir plus bas).
- **`nettoyage/chemins.rs`, `>` en `>=` à la fin de `fin` (1)** : `fin` ne s'arrête jamais à son départ quand
  la lettre d'avant est un blanc.
- **`nettoyage/chemins.rs`, `>` en `<` dans `remplace` (1)** : `n > 0` entraîne déjà l'autre condition (voir
  plus bas).
- **`nettoyage/chemins.rs`, `>` en `>=` dans `variable` (1)** : à `fin == nom`, `%NOM%` serait remplacé
  par lui-même.
- **`nettoyage/marques.rs:49`, la longueur de la marque d'un nom (2)** : reconnue un ou deux
  signes trop courte, la marque laisse `c>` ou `>`, qu'aucune règle ne prend ; et la valeur
  d'un numéro ne commence jamais à `<`.
- **`nettoyage/marques.rs:65`, `2 + s` en `2 * s` (1)** : `s` vaut toujours 2.
- **`nettoyage/numeros.rs:85`, `+` en `*` (1)** : le blanc devant le morceau n'a pas de chiffre.
- **`nettoyage/reseau.rs:16` (1)** : un `\\?\UNC` sans séparateur derrière est déjà pris par
  la règle des appareils. **`:30` (1)** : le nom du serveur ne s'arrête que sur autre chose
  qu'une lettre.
- **`rapport/horaires.rs:282` (2)** : partir du `/` ou de la dernière lettre de la région donne
  la même fin.
- **`repetitions.rs:135`, `>` en `<` (1)** : voir plus bas (le code est retiré).

### Code redondant trouvé (retiré le 12 déc., `05b8223` et `d119499`)

Retiré à l'audit de suivi (A12b-30). La relance de `cargo mutants` sur les fonctions touchées
(`Repetitions::bilans`, `chemins::fin`, `chemins::remplace`, `adresses::groupes`,
`mal_lu::unite`, `mal_lu::suit` : 93 mutations, dont 1 qui ne compile pas, 5 trop lentes) n'en
laisse aucune non vue dans le code retiré. Restent non vues, toutes déjà dites plus haut ou
de même sorte : `adresses.rs:187` (huit ou neuf groupes), `chemins.rs` (`>` en `>=` dans `fin`),
`mal_lu.rs:38` et `:64` (`<` en `<=`, les bornes de vitesse d'avant, lignes 32 et 54), et
`mal_lu.rs:47` (`==` en `!=`) : elle échange la lettre illisible comptée et celle qui ne l'est
pas, et ne fait qu'admettre un `�` glissé de plus ; aucun essai ne fige un nom qui passe.

Ce qui a été retiré :


- `repetitions.rs:135` : le `s.fois > 0 ||` du `retain` de `bilans` ne sert à rien. Une erreur
  comptée et muette depuis 6 h a forcément passé son échéance, et vient d'être remise à zéro.
- `nettoyage/chemins.rs` : le terme `du_lecteur` de `fin`. Un lecteur exige un séparateur
  après son `:`, et ce séparateur suffit déjà à ne pas s'arrêter.
- `nettoyage/chemins.rs` : dans `remplace`, `n > 0 ||` est inutile. Une suite qui ne commence
  pas par un séparateur a forcément autre chose qu'un séparateur.
- `nettoyage/adresses.rs:190` : dans `groupes`, la garde `j == fin` ne sert à rien. La fonction
  n'est appelée que sur un chiffre hexadécimal, et ne continue que devant un autre.
- `texte/mal_lu.rs:109` : la garde `o >= 0xC2` ne change pas le résultat (`en_utf8` refuse de
  toute façon) ; elle évite seulement un appel.

### Vu en écrivant les essais (corrigé le 12 déc., `d119499`)

Corrigé à l'audit de suivi (A12b-27, A12b-28), avec un essai exact et une propriété chacun
(`docs/SECURITE.md`, les parades du journal) :

- `série : AB12,34 vu` devient `série : #numéro-…,34 vu` : une virgule coupe la valeur, et la
  fin d'un numéro écrit avec une virgule reste lisible.
- `Hél�ène Inventée` (un `�` en plus, sans lettre perdue) n'est pas caché.
- **Le sel change plus que les codes** (trouvé par la propriété
  `le_sel_ne_change_que_les_codes`, rejoué sur le code non muté) :
  `série#a1b2c3 \\?\vid_1b1c<adresse>` donne deux codes avec le sel des essais
  (`série#numéro-… #numéro-…<adresse>`), et un seul avec le sel `[0, 0, 0, 0, 0, 20, 0, …]`
  (`série#numéro-…<adresse>`). La forme du résultat dépend donc du sel ; et cette propriété, tirée
  au hasard, peut échouer un jour sur un code inchangé. Une empreinte déjà posée n'est plus
  prise pour un morceau du numéro : la forme ne dépend plus du sel
  (`le_sel_ne_change_pas_le_nombre_d_empreintes` ; la propriété passe 20 000 tirages).

### Relance du 12 décembre 2026 (deuxième audit de suivi)

Sur la correction des blancs (`8d57f8d`), avec la même façon de faire (copie propre, `TMP` hors du
dépôt, `CARGO_PROFILE_TEST_OPT_LEVEL=1`), en deux tranches de 9 et 11 minutes. Les fonctions
demandées par l'audit (`numeros::fin_du_numero`, `chiffre`, `serie`, `marques::empreinte`,
`texte::invisible`, `accent_a_part`), et tout ce que la correction a touché : `numeros::morceaux`,
`morceau_suivant`, `valeur`, `signe` ; `texte::blanc_de_ligne`, `tel_quel`, `modele_de_dossier`,
`modele_de_nom` ; `mal_lu::avancer` ; `adresses::paires` ; `chemins::dans_la_phrase`,
`separateurs`.

| | Premier passage | Après les essais (`1d641de`) |
|---|---|---|
| Mutations essayées | 204 | 204, et 7 de plus dans `numeros::ici` |
| Vues (une trop lente comptée vue) | 187 (91,7 %) | 209 (99,0 %) |
| Non vues | 17 | 2, équivalentes (ci-dessous) |

Les 15 autres sont vues par un essai neuf : une empreinte de nom imitée dans une valeur annoncée
de loin reste telle quelle, et ce qui ressemble à la fin d'une empreinte sans en être une ne
cache pas un chiffre (`marques.rs`, `empreinte`, 11 ; `numeros::le_sel_ne_change_pas_le_nombre_d_empreintes`,
`une_fausse_empreinte_ne_cache_pas_un_chiffre`, `un_numero_en_morceaux_ne_laisse_rien_lisible`) ;
le chiffre qui suit une empreinte est vu (`numeros.rs`, `chiffre`, `+=` en `*=`) ; un dossier du
profil écrit sans ses séparateurs n'est pas lui (`texte.rs`, la garde `separe` de `tel_quel` ;
`chemins::un_dossier_sans_ses_separateurs_n_est_pas_le_profil`) ; la lettre n'est demandée
qu'entre des blancs (`adresses.rs`, la garde `blanc` de `paires` ;
`adresses::une_adresse_materielle_aux_blancs_d_unicode_disparait`) ; le bras `'"'` de `serie`
est retiré (voir plus bas).

Équivalentes (lignes de `1d641de`) :

- **`marques.rs:80`, `fin + 1` en `fin * 1` (1)** : l'empreinte d'un nom passe pour un signe plus
  courte ; `chiffre` reprend alors sur son `>`, qui n'est jamais un chiffre, et `morceaux` ne
  regarde que si elle est là.
- **`numeros.rs:135`, `<` en `<=` dans `chiffre` (1)** : la lettre à `fin` n'est jamais un
  chiffre. `fin` est toujours la fin d'une valeur (`fin_du_numero`) : un blanc, un signe qui
  arrête (`"` `'` `` ` `` `)` `]` `,` `;` `<` `>` `|` `»` `«`), une fin de ligne ou la fin du
  texte.

Vu en écrivant les essais, corrigé dans `1d641de` : **entre guillemets, un morceau collé au
guillemet qui ferme restait lisible** (`série : "AB12"34`). Le bras `'"'` de `serie` (la valeur
entre guillemets ne prend pas de morceau) n'était vu par aucun essai ; le retirer cachait le
morceau, mais avalait le guillemet, et le nettoyage suivant prenait le reste de la ligne. Il est
retiré, et `numeros::ici` remet le guillemet après l'empreinte : `série : "#numéro-…" vu`.
(Remplacé depuis par le champ entier, ci-dessous : `série : "#numéro-…`.)

### Relance du 12 décembre 2026 : un mot annonceur cache tout son champ

Après la règle neuve des numéros annoncés (`72973e3`) : tout `nettoyage/numeros.rs` repassé, de
la même façon, en deux tranches de 4 et 6 minutes. Le code d'avant (`serie`, `morceaux`,
`morceau_suivant`, `fin_du_numero`, `chiffre`, `signe`, et `marques::empreinte`) est retiré : ses
mutations, et les deux équivalentes de la relance précédente, n'existent plus.

| | Passage |
|---|---|
| Mutations essayées | 89 |
| Vues (5 trop lentes comptées vues) | 88 (98,9 %) |
| Non vues | 1, équivalente (ci-dessous) |

Équivalente (lignes de `72973e3`) :

- **`numeros.rs:145`, `>` en `>=` dans `fin_du_champ` (1)** : la boucle qui recule derrière les
  blancs de la fin. Elle ne change le résultat que pour un champ vide (`fin` égale à `debut`), et
  le recul ne passe alors `debut` que d'une place : `annonce` ne retient pas plus un champ qui
  finit avant son début qu'un champ vide. (À `5d5e0e1`, elle est à la ligne 160.)

### Relance du 12 décembre 2026 : les mots ordinaires suivis d'un numéro

Après la règle de « clé », « key », « numéro », « number » suivis d'un blanc et d'un morceau qui
ressemble à un numéro (`5d5e0e1`) : `numeros::valeur_annoncee`, qu'elle change, et
`numeros::ressemble_a_un_numero`, neuve, repassées de la même façon (2 minutes). 24 mutations,
24 vues : rien de non vu. Le reste de `numeros.rs` n'a pas changé depuis la relance précédente.

### Relance du 12 décembre 2026 : après la relecture de sécurité du nettoyage

Après la table des annonceurs (`698b72e`) et la lecture des paires (`e6af95d`) : tout
`nettoyage/numeros.rs` repassé, et les fonctions des paires de `nettoyage/adresses.rs`
(`paires`, `depart_de_paires`, `suite_de_paires`, et ses essais), de la même façon, en cinq
tranches de 2 à 5 minutes. Puis, après les retraits et l'essai qu'elles ont amenés (`7e1595d`),
les fonctions touchées repassées (`numeros::valeur_annoncee`, `ligne_suivante`, `mot_ecrit`,
`guid` ; `adresses::depart_de_paires`, 4 minutes).

| | Premier passage | Après `7e1595d` (fonctions touchées) |
|---|---|---|
| Mutations essayées (sans celles qui ne compilent pas) | 230 (`numeros.rs` 172, paires 58) | 60 |
| Vues (trop lentes comptées vues : 6, puis 1) | 224 (97,4 %) | 60 (100 %) |
| Non vues | 6 | 0 |

Les six non vues du premier passage (lignes de `698b72e`) :

- **Trois conditions sans effet, retirées** (`7e1595d`) : `numeros.rs:187`, le filtre
  `ferme_le_mot > debut` (sans guillemet, `entre_deux` ne bouge pas `debut`, et c'est le même
  signe) ; `:221`, `ligne < c.len()` dans `ligne_suivante` (une ligne vide au bout du texte donne
  un champ vide, qu'`annonce` ne cache jamais) ; `:385`, la longueur du mot sans ses blancs dans
  `mot_ecrit` (sans blanc, c'est le même mot, déjà cherché).
- **`adresses.rs:187`, `paire < i` dans `depart_de_paires`**, retirée aussi : une paire collée
  derrière deux chiffres n'est pas en mot entier, et ne trouve rien en blancs ; elle ne relance
  plus de lecture.
- **`numeros.rs:399`, `n > 0` en `n < 0` dans `guid`** : le tiret entre les groupes d'un
  identifiant unique n'était vu par aucun essai. Vu par
  `numeros::un_identifiant_unique_a_ses_tirets`.
- **`numeros.rs:352`, `>` en `>=` dans `fin_du_champ`**, équivalente : la même que celle de la
  relance « un mot annonceur cache tout son champ », plus haut (le recul derrière les blancs de
  la fin).

### Relance du 12 décembre 2026 : le chiffre collé, les fermants (troisième audit de suivi)

Après le chiffre collé derrière une abréviation, les mots fermés par `”`, `»`, `)`, `]` et la
table lue par les essais (`audit/d-journal`) : tout `nettoyage/numeros.rs` repassé, de la même
façon, en quatre tranches de 3 à 5 minutes (`--file`, `--shard k/4`). Puis les lignes non vues
relancées (`--re`) avec l'essai ajouté.

| | Passage | Relance des non vues |
|---|---|---|
| Mutations essayées (sans les 8 qui ne compilent pas) | 181 | 5 (les deux lignes) |
| Vues (trop lentes comptées vues : 5) | 179 (98,9 %) | 4 |
| Non vues | 2 | 1, équivalente |

- **`numeros.rs`, `!` retiré dans `valeur_annoncee`** : la suite d'un annonceur qui annonce
  toujours (« série n° … ») n'était sautée par aucun essai où la suite, seule, n'annonce rien.
  Vu par `numeros::la_suite_d_un_annonceur_reste_avec_lui` (`série n° AB`).
- **`numeros.rs`, `>` en `>=` dans `fin_du_champ`**, équivalente : la même que celle des
  relances précédentes (le recul derrière les blancs de la fin).

### Relance du 12 décembre 2026 : le chiffre collé pesé partout, le point et le tiret (quatrième audit de suivi)

Après le chiffre collé pesé derrière tout annonceur (`cle_valable`, `apres_la_cle`, `suite`),
le point, le tiret et le souligné qui valent un blanc (`SEPARE_LA_VALEUR`, `valeur_annoncee`),
`annonce_toujours` qui ne pèse plus rien, et la marque passée en entier (`fin_du_champ`,
`marques::mot_d_une_marque`) : tout `nettoyage/numeros.rs` repassé, de la même façon, en quatre
tranches de 4 à 6 minutes (`--file`, `--shard k/4`). Puis les fonctions non vues relancées
(`--re`) avec l'essai ajouté, et `mot_d_une_marque` avec elles.

| | Passage | Relance (`annonce_toujours`, `mot_d_une_marque`) |
|---|---|---|
| Mutations essayées (sans les 8 qui ne compilent pas) | 186 | 12 |
| Vues (trop lentes comptées vues : 8) | 184 (98,9 %) | 12 (100 %) |
| Non vues | 2 | 0 |

- **`numeros.rs`, `&&` en `||` dans `annonce_toujours`** : aucun essai n'avait, parmi les
  morceaux pesés, un mot ordinaire de la table ou un annonceur suivi d'un chiffre collé. Vu par
  `numeros::trois_morceaux_sont_regardes` (`clé 12 numéro 34`, `clé 12 SN3 4`).
- **`numeros.rs`, `>` en `>=` dans `fin_du_champ`**, équivalente : la même que celle des
  relances précédentes (le recul derrière les blancs de la fin).

Après le cinquième audit de suivi (A12f-1 à A12f-3 : le point sans exception, l'ouverture collée,
ce qui est collé derrière un mot fermé, la lettre collée derrière un annonceur écrit avec un
signe) : les fonctions changées ou neuves de `nettoyage/numeros.rs` repassées
(`valeur_annoncee`, `cle_valable`, `annonce_derriere`, `annonce_toujours`, `apres_la_cle`,
`ecrit_avec_un_signe`), depuis une copie `git archive` hors du dépôt, en deux tranches
(`--file`, `--re` sur ces noms, `--shard k/2`), 1 et 2 minutes. Les journaux relus : aucune
mutation vue par une propriété seule.

| | Relance |
|---|---|
| Mutations essayées (sans les 6 qui ne compilent pas) | 38 |
| Vues | 38 (100 %) |
| Non vues | 0 |

Après le sixième audit de suivi (A12g-1 et A12g-2 : `>`, `\`, `{`, `<`, `„`, `‚` qui valent un
blanc, la balise qui ferme, le point final d'un mot de la table) : les fonctions changées ou
neuves de `nettoyage/numeros.rs` repassées (`cle_valable`, `finit_par_un_point`,
`annonce_toujours`, `fin_du_champ`), depuis une copie `git archive` hors du dépôt, en un seul
lancement (`--file`, `--re` sur ces noms, `--jobs 2`, `--timeout 60`), 5 minutes. Les journaux
relus : les mutations neuves (`cle_valable`, `finit_par_un_point`, la balise de `fin_du_champ`)
sont toutes vues par des essais exacts, aucune par une propriété seule.

| | Relance |
|---|---|
| Mutations essayées (sans les 2 qui ne compilent pas) | 36 |
| Vues (trop lentes comptées vues : 4) | 35 (97,2 %) |
| Non vues | 1 |

- **`numeros.rs`, `>` en `>=` dans `fin_du_champ`**, équivalente : la même que celle des
  relances précédentes (le recul derrière les blancs de la fin).

Après le septième audit de suivi (une marque à empreinte ressemble toujours à un numéro,
`DECISIONS.md` n° 28) : `morceau` (`nettoyage/numeros.rs`) et `a_empreinte` (`nettoyage/marques.rs`)
passées, depuis une copie `git archive` hors du dépôt, en un seul lancement (`--re` sur ces noms,
`--jobs 2`, `--timeout 60`), 2 minutes ; puis les mêmes relancées avec l'essai ajouté. Les journaux
relus : chacune est vue par un essai exact au moins, aucune par une propriété seule.

| | Passage | Relance, avec l'essai ajouté |
|---|---|---|
| Mutations essayées | 21 | 21 |
| Vues | 20 (95,2 %) | 21 (100 %) |
| Non vues | 1 | 0 |

- **`marques.rs`, `&&` en `||` dans `a_empreinte`** : aucun essai n'avait, derrière un annonceur,
  une marque sans empreinte (`<adresse>`, `<chemin>`), qui serait alors cachée comme un numéro. Vu
  par `numeros::trois_morceaux_sont_regardes` (`la clé <adresse> est lue`).

Après le recul des chemins réseau collés derrière un signe (même jour, `docs/audits/SUIVI.md`) :
`ici`, `peut_commencer` et `points_d_un_dossier` (`nettoyage/reseau.rs`), `finit_une_variable`
(`nettoyage/chemins.rs`), de la même façon, 5 minutes ; puis les lignes non vues relancées avec les
cas ajoutés. Aucune vue par une propriété seule.

| | Passage | Avec les cas ajoutés |
|---|---|---|
| Mutations essayées | 82 | 82 |
| Vues | 76 (92,7 %) | 80 (97,6 %) |
| Non vues | 5 | 2, équivalentes |
| À refaire (programme d'essai tenu par Windows à l'édition des liens) | 1 | 0 |

- **`reseau.rs`, `-` en `+` et en `/` dans `peut_commencer` (2)** : aucun essai n'avait les deux `?`
  du préfixe `\??\` devant un second séparateur, loin dans la ligne. **`chemins.rs`, `+` en `-` dans
  `finit_une_variable` (1)** : aucun n'avait un nom de variable aussi long que permis (64 signes).
  Tous vus par `chemins::un_signe_colle_ne_cache_pas_un_chemin_reseau`.
- **`chemins.rs`, `+` en `*` dans `finit_une_variable`**, équivalente : chercher le `%` plus loin
  que le plus long nom ne change rien, `entre_pourcents` refuse un nom plus long.
- **`reseau.rs`, `>` en `>=` dans `ici`**, équivalente : sans séparateur derrière le serveur, son nom
  ne s'est arrêté ni sur un séparateur ni sur une lettre, donc la lettre demandée ensuite n'y est pas.

Après le huitième audit de suivi (A12i : repérer sur le texte d'origine, puis remplacer en une
fois) : toutes les lignes changées de `journal/coeur/src` depuis 4a03311 (`--in-diff`), depuis une
copie `git archive` de 35becea hors du dépôt, en quatre tranches (`--shard k/4`, `--jobs 2`,
`--timeout 60`), 4 à 6 minutes chacune ; puis les fonctions aux mutations non vues relancées avec les
essais ajoutés, 4 minutes.

| | Passage | Avec les essais ajoutés |
|---|---|---|
| Mutations essayées (sans les 8 qui ne compilent pas) | 273 | 273 |
| Vues (trop lentes comptées vues : 4) | 260 (95,2 %) | 267 (97,8 %) |
| Non vues | 13 | 6, sans effet trouvé |

- Vues maintenant par `chemins::un_chemin_relatif_s_arrete_ou_il_faut` (`dernier_dossier`,
  `devant_un_prefixe`, `fin_du_serveur`) et par
  `un_mot_qui_annonce_dans_un_nom_laisse_lire_l_erreur` (`morceau_d_un_nom`).
- **`texte.rs`, `<` en `<=` et `>` en `>=` dans `reperer` (2)**, équivalentes : au bout du texte
  aucune règle ne trouve rien ; un morceau qui finit où le précédent finit est réuni avec lui.
- **`chemins.rs`, `>` en `>=` dans `variable`**, équivalente : un morceau vide ne change rien.
- **`nettoyage.rs`, dans `morceau_d_un_nom` (3)** : la condition « la règle a trouvé un mot qui
  annonce » (`>` en `>=`, `&&` en `||`) et « le nom va plus loin que ce mot » (`>` en `>=`). Aucune
  entrée trouvée qu'elles changent ; gardées, car sans elles un numéro qui dépasserait le nom
  pourrait être laissé.

### Comparer deux versions du nettoyage

À refaire dès qu'une règle change de place ou de bornes : les essais ne voient que les formes
auxquelles on a pensé. Dans un dossier jetable, sous `.local/essais/` : chaque version extraite par
`git archive <commit> journal/coeur`, son paquet renommé (`j0`, `j1`…, avec une version différente,
sans `[lints]` ni `[dev-dependencies]`), et un petit programme qui les prend tous et inclut la
liste par `#[path = "…/tests/essais/formes.rs"]`. Pour chaque ligne, compter les mots privés que
chaque version laisse lire (`restes`, empreintes retirées), et montrer celles où la neuve en laisse
plus. Deux sources : `formes()` avec des fins collées (` : lu`, `, vu`, un guillemet…), puis une à
trois données de la liste tirées au hasard et mises bout à bout.

Un tirage ne dit rien au-delà de ses lignes : toujours trois, de plusieurs millions de lignes
chacun, avec des graines jamais prises, sur un code qui ne bouge plus. Une règle changée après un
tirage, et les trois se refont. Chaque ligne moins bien cachée se classe : **une règle reconnaît la
donnée seule dans le texte d'origine**, c'est un défaut ; **aucune ne la reconnaît**, l'ancienne
version la cachait par hasard : la règle s'élargit si la forme peut arriver dans un vrai journal,
sinon `docs/SECURITE.md` la déclare.

Après le huitième audit de suivi (A12i, 15 décembre 2026), sur 35becea, graines 4711, 5822 et 6933
(chacune en quatre quarts), 24 810 810 lignes :

| Face à | Mieux cachées | Moins bien |
|---|---|---|
| 8a7287d (avant la refonte) | 11 970 256 | 2 |
| 95e7116 | 11 337 359 | 4 |
| 4a03311 | 11 243 703 | 4 |

Aucune ligne de la première sorte. Les autres, quatre lignes en tout, sont déjà déclarées : un nom collé à
un mot (`Nom Prénommot`, `bnom`), un serveur derrière un mot (`é//serveur/partage`). La donnée partait
avec un chemin voisin, pris autrefois plus large.

Les corrections d'avant, jugées sur un seul tirage, disaient trop : 08316cd annonçait « plus aucune
ligne » sur 3 270 270, et d80e67b en laissait 39 sur quatre tirages de 8 270 270.

Ce que le changement fait aux lignes ordinaires, face à d80e67b, sur deux fois 2 000 000 de lignes
assemblées de phrases de journal inventées : sans donnée privée, 6 changent (toutes
`S-1 et SN` suivi d'une autre ligne, cachée en plus) ; avec des données écrites normalement, 88 701
changent : 85 790 gardent plus de texte (`\\nas injoignable ; copie vers D:\x` garde « injoignable ;
copie vers » ; le plus souvent, seulement le ` : ` devant la marque d'un numéro), 1 891 en gardent
moins et 1 020 changent seulement de marque.

Après le neuvième audit de suivi (A12j, 15 décembre 2026), seule la lecture d'un nom mal écrit a
changé de calcul, et aucun résultat ne devait changer. Face à c07d7e1, **0 écart
sur 20 000 000 de lignes** : 11 000 000 de noms mal lus (chaque lettre remplacée au hasard par `?`, `??`,
`�`, `Ã?`, `%C3?`…, plusieurs de suite compris ; graines 3107, 4219, 5323, 6427, 55191 et 55192), et
9 000 000 faites des formes de la liste, de marques déjà posées et de lettres illisibles (graines 71511,
71512, 82631, 82632, 93771 et 93772).

Mutations des quatre fonctions changées (`suit`, `apres_un_debut_illisible`, `ajouter`, `en_utf8` de
`texte/mal_lu.rs`), sur 3783b96 : 57 essayées, 1 ne compile pas, 49 vues (dont 1 trop lente), 7 non vues.
L'une changeait un résultat (la plus longue suite illisible au début d'un nom) : son essai est ajouté,
`un_nom_accentue_mal_lu_est_cache`, et la voit. Quatre autres ne
changent que la vitesse (la limite de ce qui se lit d'un coup, deux fois ; la borne de douze signes ; une
place gardée en double). Les deux dernières sont déjà expliquées plus haut : une place complète meurt à
la lettre suivante ; et `suite % 2 != 1` admet un signe glissé de plus, donc cache davantage (aucun essai
ne fige un nom qui passe).

**Le temps dépend de la longueur de la ligne et du nombre de noms à cacher.** En millisecondes, sur
64 Kio, version optimisée, un seul PC : ce sont les rapports qui comptent.

| Ligne | 5 noms, c07d7e1 | 5 noms | 256 noms, c07d7e1 | 256 noms |
|---|---|---|---|---|
| `?` répété | 304 | 28 | 29 774 | 1 045 |
| `Ã?` répété | 210 | 34 | 12 091 | 748 |
| `????????????a` répété (la pire trouvée à 256 noms) | 178 | 55 | 22 094 | 6 806 |
| `%C3?` répété | 56 | 57 | 3 255 | 3 133 |
| `a?` répété | 36 | 32 | 1 888 | 1 988 |
| `é` répété (rien qui ressemble à un nom) | 13 | 9 | 13 | 9 |

Les 256 noms de cet essai commencent tous par le même mot, que la ligne imite : c'est voulu, c'est le
pire. Une ligne qui ne ressemble à aucun nom ne dépend pas de leur nombre. Avec peu de noms, la
pire ligne trouvée reste `hid\hid\…` par suites de 1 100 lettres : 315 ms (1,5 ms avant que chaque règle
lise le texte d'origine), proportionnel à la longueur.

Le temps croît aussi avec **la longueur des noms**, que rien ne borne. L'audit n° 10 l'a mesuré avec
256 noms longs qui se ressemblent tous et une ligne de 64 Kio faite exprès : 19 s pour des noms d'une
quarantaine de lettres (38 `?` puis `a`), 90 s pour une centaine (98 `?` puis `a`) ; c07d7e1 y est 3 à
10 fois plus lent. L'effet est un journal en retard ou troué, jamais une fenêtre figée : le nettoyage
tourne sur le fil du journal.

Après le seizième audit de suivi (chemins d'Unix, 27 décembre 2026), sur f4233b6 face à fe9b77c,
graines 6673, 3049 et 8821 (chacune en quatre quarts), 12 000 000 de lignes : 1 639 582 mieux cachées,
**155 moins bien**, aucune qui change au second nettoyage. Les 700 942 autres lignes changées ne laissent
lire ni plus ni moins de mots privés. Sur 3 000 000 de phrases ordinaires sans donnée privée, 131 074
s'écrivent autrement : dans les 144 regardées, c'est toujours `~/` seul, suivi d'un signe, qui devient
`<chemin>`.

Les 155 lignes viennent d'assemblages au hasard, et aucune cause n'est nouvelle : 36 ont un appareil
collé à un dossier d'Unix (`\\?\hid#…/dev/disk/by-label/x --key: secret`) ; les autres, une seconde donnée
derrière un premier secret, dans une forme que fe9b77c laissait déjà lire quand elle est seule (un secret
derrière un chemin à lecteur, un dossier d'Unix ou un « S/N » collé à une lettre). fe9b77c la cachait par
hasard, avec la valeur du premier secret. `docs/SECURITE.md` déclare ces formes.

Mutations des lignes changées depuis fe9b77c, sur f4233b6 : 273 essayées, 1 ne compile pas, 259 vues
(dont 1 trop lente), 13 non vues. Huit changeaient un résultat ; chacune a maintenant un essai, vu
échouer avec elle : un signe au milieu d'un nom (`nettoyage.rs:200`), le `$` d'un partage ou un profil
sans lecteur (`chemins.rs:158`), un lecteur derrière un mot (`chemins.rs:163`), la limite de 1 024 signes
(`chemins.rs:165`, quatre fois), « S/N » suivi d'un mot sans fin (`numeros.rs:363`). Les cinq autres ne
changent rien :

- **`chemins.rs:123`, `+` en `*` dans `fin_d_unix`** : la recherche repart du dernier `/` lui-même, qui
  n'est ni une lettre, ni un blanc, ni un signe de fin.
- **`chemins.rs:127`, `>` en `>=` dans `fin_d_unix`** : le chemin commence par un signe, jamais derrière
  un blanc à retirer.
- **`chemins.rs:162`, `<` en `<=` dans `d_unix`** : `i` est la première lettre d'un mot annonceur, et une
  lettre ne finit jamais un nom.
- **`chemins.rs:240`, `>` en `>=` dans `variable`** : le séparateur derrière `%NOM%` est toujours pris.
- **`chemins.rs:374`, `+` en `*` dans `derriere_une_variable`** : la recherche va plus loin, mais
  `entre_pourcents` refuse déjà un nom trop long.

Propriétés du journal, sur f4233b6 : 60 000 cas pour chacune, graines 15013, 70289 et 48611, toutes
vertes.

Après le dix-huitième audit de suivi (le secret d'une option et le numéro donné en groupe, 28 décembre 2026),
mutations de `groupes.rs` et des lignes changées depuis 852a269, sur 7971a67 : 259 essayées, 8 ne compilent pas,
233 vues (dont 6 trop lentes), 18 non vues. Neuf changeaient un résultat ; chacune a maintenant un essai, et les
lignes relancées avec lui les voient : une apostrophe derrière un mot qui finit par `f` (`groupes.rs:104`), un groupe
suivi d'une fin de ligne (`groupes.rs:135`), les 64 signes lus derrière un groupe (`groupes.rs:175`), le signe écrit
au-delà de la valeur et la limite de 1 024 signes (`numeros.rs:174` et `175`, trois fois), un annonceur au milieu de
la ligne suivante (`numeros.rs:622`, deux fois) ou collé au signe d'un autre (`numeros.rs:628`). Les neuf autres ne
changent rien :

- **`groupes.rs:58` et `numeros.rs:606`, `<` en `<=` dans `bout` et `bout_du_champ`** : le seul appel qui s'arrête
  avant la fin du texte demande seulement si la lecture atteint `max` ; un signe de plus n'y change rien.
- **`groupes.rs:150`, `<` en `<=` dans `referme`** : au bout du texte, il n'y a plus de signe à passer.
- **`groupes.rs:183`, `<` en `<=` dans `suivi_d_un_numero`** : un texte vide n'est pas un numéro.
- **`numeros.rs:174`, `+` en `*` dans `annonce_un_numero`** : il faudrait que la valeur finisse juste devant un `:`,
  `=`, `#` ou `→`, et aucun de ces signes ne la finit.
- **`numeros.rs:583` et `588` (trois fois) dans `fin_du_champ`** : seule une valeur vide change, et `champ` l'écarte
  dans les deux cas.

Après le vingtième audit de suivi (ce qui entoure un mot : `**Serial**`, `| Serial | … |`, `["SN:", "…"]`, `«»`,
28 décembre 2026), le nettoyage de 083e059 face à celui de a66359f, graines 9011 à 9014, 20 000 000 de lignes
d'essai : 218 744 mieux cachées, **144 moins bien**, aucune qui change au second nettoyage. Avec les formes des
essais, graines 21001 à 21004, 2 000 000 de lignes : 16 015 mieux, **2 moins bien**, aucune qui change au second
nettoyage. Les lignes moins bien cachées sont des assemblages au hasard ; leurs causes, rangées par nous et par
l'audit de suivi n° 21 (sa section 6) :

- a66359f ne cachait un mot privé que par chance, à un passage suivant : les chiffres de la marque posée à côté
  faisaient passer la suite d'un mot ordinaire pour un numéro (`n° zorglub --serial * 4C53`). C'est la cause la
  plus fréquente ;
- un mot annonceur neuf (il a sa paire de signes ou son `|`) coupe le champ d'un mot d'avant : ce qui se trouve
  entre les deux se lit, comme derrière un annonceur avec un signe ;
- un mot qui annonçait la ligne d'après est maintenant la valeur de la case (`serial|numéro`, puis une ligne
  `Mirabelle|zorglub`) ;
- la règle d'un chemin prenait la suite (`%NOM%/clé…`, `Numéro série|C:\Outils\a.txt|zorglub`) ;
- la virgule d'une liste dont le nom porte son signe compte maintenant, et un `|` ou un `;` finissait aussitôt le
  champ (`["SN:",|zorglub`, `["SN:",;zorglub`). Derrière `|`, corrigé en 301f3e6 pour un signe sans flèche ;
  derrière une flèche (`["SN->",|zorglub`), en b92bf2a ; derrière `;`, c'est une limite écrite
  (`docs/SECURITE.md`). Cela ne vaut que si rien, ou des signes ordinaires, sépare la virgule du `|` :
  `["SN:", Some(|zorglub`, `["SN:",>|zorglub` et `["SN:",\|zorglub` se lisent encore, un recul face à a66359f
  (audit de suivi n° 23, A23-2, ouvert) ;
- la case derrière la virgule d'une liste se cachait seule, même quand un groupe s'ouvrait devant elle : la suite du
  groupe se lisait (`"serial", (|zorglub| 4C530001234`, trouvé par l'audit de suivi n° 22). a66359f cachait tout le
  champ. Corrigé en b92bf2a, sauf derrière un nom que `}` ou `*` ferme (`"**serial**", (|zorglub| 4C530001234`) : b92bf2a
  y laisse lire toute la ligne, comme a66359f, quand cea7969 cachait la case (audit n° 23, A23-1, ouvert).

Sur 301f3e6, avec les mêmes graines : 218 747 mieux cachées, **143 moins bien** ; avec les formes des essais,
16 015 mieux, **2 moins bien** ; aucune ne change au second nettoyage.

Sur 1 000 000 de phrases ordinaires pleines de mots annonceurs, graines 22001 à 22004, environ 9,8 % s'écrivent
autrement : un excès de masquage voulu (`série* 2 - fini` se cache comme `série) 2 - fini`).

Mutations des lignes changées depuis a66359f, sur 083e059 : 121 essayées, 8 ne compilent pas, 105 vues (dont 6 trop
lentes), 8 non vues. Deux étaient dans une condition de `case_suivante` qui ne servait à rien, ôtée : sur
20 000 000 de lignes, graines 44001 à 44004, rien ne change sans elle. Cinq changeaient un résultat ; chacune a
maintenant un essai, et les lignes relancées avec lui les voient : un blanc entre le signe et le guillemet (`"SN: "`,
`liste_derriere_un_signe`), un guillemet qui ne ferme pas la valeur derrière une paire (`numeros.rs:285`), le `|` collé
dans une valeur commencée (`Derriere::case`, deux fois), une case vide (`valeur_d_une_case`). La dernière ne change
rien :

- **`derriere.rs:87`, `>` en `>=` dans `ferme_par_une_paire`** : sans paire, la réponse devient la fin des fermants
  ordinaires, celle que les appels prennent déjà quand il n'y en a pas.

Propriétés du journal, sur 083e059 : dix, 5 000 000 de cas chacune, toutes vertes.
Sur 301f3e6 : douze, 5 000 000 de cas chacune, toutes vertes. Les voici (R22-1) :

- `groupes::un_groupe_au_hasard_ne_survit_pas` ;
- `nettoyage::essais::options::une_option_ne_cache_jamais_moins_que_le_mot` ;
- `nettoyage::essais::tout_ce_qu_une_regle_reconnait_est_cache_au_hasard` ;
- `proprietes::nettoyer_deux_fois_ne_change_rien`, `un_champ_annonce_ne_survit_pas`,
  `un_mot_ordinaire_laisse_la_phrase`, `un_numero_de_serie_ne_survit_pas`,
  `un_numero_coupe_par_un_signe_ne_survit_pas`, `le_sel_ne_change_que_les_codes`, `un_chemin_ne_survit_pas`,
  `un_chemin_d_unix_aux_noms_libres_ne_survit_pas`, `un_nom_ne_survit_pas`.

Mutations des lignes changées depuis 7435980, sur 301f3e6 : 4 essayées, 1 ne compile pas, 3 vues. Les deux
conditions qu'aucun essai ne tenait (A21-5) ont chacune le leur, vu échouer sans elle ; de même la condition neuve
de `Derriere::case`.

Après le vingt-deuxième audit de suivi (A19-4, A21-5 et A22-2 : trois fois un morceau de condition que rien ne
tenait ; les mutations ne touchent pas aux signes écrits dans une chaîne, 28 décembre 2026), **retrait un par un**, sur
b92bf2a : chaque signe et chaque condition de `entourage.rs` et de `numeros/derriere.rs` ôté seul, puis toute la
suite de `journal-commun-coeur`. 76 morceaux : 74 vus, 2 non vus. Les essais ajoutés pour cela sont dans
`tests/essais/entourage.rs` ; les quatre lignes d'A22-2 (`;`, `<`, `\` et la fin de la ligne dans `case_suivante`)
sont dans `ce_qui_coupe_le_mot_de_la_case_ne_l_annonce_pas`. Les deux morceaux non vus sont dans
`ferme_par_une_paire`, et ne changent rien :

- **`paire &&`** : sans paire, la réponse devient la fin des fermants ordinaires, celle que les appels prennent déjà
  quand il n'y en a pas (la même raison que pour `>` en `>=`, plus haut). La condition reste : elle évite de chercher
  la case suivante derrière chaque mot ;
- **les fermants ordinaires ôtés du compte (`tant_que(…FERMANTS…)`)** : la même chose, un fermant ordinaire compte
  alors pour une paire, et la réponse est la même fin.

Deux autres morceaux, dans `derriere` et dans `Derriere::case`, ne servaient à rien : ils sont ôtés. Sans eux, rien ne
change sur 20 000 000 de lignes, graines 9011 à 9014, ni sur 2 000 000 de lignes avec les formes des essais, graines
21001 à 21004.

Le nettoyage de b92bf2a, avec les mêmes graines :

- face à a66359f : 218 996 mieux cachées, **143 moins bien** ; avec les formes des essais, 16 015 mieux, **2 moins
  bien** ;
- face à cea7969 : 249 mieux cachées, aucune moins bien ; avec les formes des essais, aucune ne change ;
- aucune ligne ne change au second nettoyage ;
- sur 199 920 listes et groupes (le mot, son signe, son guillemet, sa virgule, ce qui précède la valeur) : face à
  a66359f, 88 855 mieux cachés et 3 600 moins bien, tous derrière un `;` (la limite écrite) ; face à cea7969,
  26 700 mieux, aucun moins bien. **Ces chiffres ne valent que pour ces lignes-là** : aucun nom n'y est fermé par `}` ou
  `*`, et rien n'y est nommé devant un groupe. Sur 2 200 000 autres listes, groupes et tableaux, l'audit de suivi n° 23
  en trouve 1 322 moins bien qu'à cea7969 (A23-1, et l'option suivie d'un groupe vide) et 33 702 moins bien qu'à a66359f
  (`;`, et A23-2).

Mutations des lignes changées depuis cea7969, sur b92bf2a : 11 essayées, 2 ne compilent pas, 9 vues. Propriétés du
journal : les douze nommées plus haut, 5 000 000 de cas chacune, toutes vertes.

## `journal-commun` (le fil d'écriture, le disque, le vrai PC)

Premier passage : 12 décembre 2026 (nuit), sur f336c78, 490 mutations (dont 41 dans
`programme-d-essai`, le programme qui sert aux essais, hors du logiciel livré : non compté
ci-dessous). Puis les essais ajoutés, et les lignes non vues essayées de nouveau (121 mutations).

### Comment le relancer

Comme pour `journal-commun-coeur` (copie propre, `TMP` hors du dépôt,
`CARGO_PROFILE_TEST_OPT_LEVEL=1`), en 8 tranches de 5 à 15 minutes :

`cargo mutants -p journal-commun --shard k/8 --jobs 2 --timeout 60 --no-shuffle -o …`

Beaucoup de mutations du fil d'écriture bouclent ou attendent sans fin : elles finissent « trop
lentes » au bout de 60 secondes (comptées vues), d'où des tranches plus longues.

Un essai déjà là échouait parfois (`reprise::une_fin_abimee_tenue_ailleurs_ne_retient_pas_chaque_ligne`,
voir plus bas) ; il ne dépend plus du moment où le fil voit la perte (`8388ddd`).

### Le résultat

| | Premier passage | Après les essais |
|---|---|---|
| Mutations essayées (sans les 56 qui ne compilent pas) | 393 | 393 |
| Vues (une trop lente comptée vue) | 312 (79,4 %) | 356 (90,6 %) |
| Non vues | 81 | 37 : 20 équivalentes ou sans effet, 17 qui dépendent du PC (ci-dessous) |

Par fichier (vues, avant → après) :

| Fichier | Mutations | Avant | Après |
|---|---|---|---|
| `bord.rs` | 16 | 100 % | 100 % |
| `bord/appels.rs` | 53 | 60,4 % | 73,6 % |
| `bord/ce_pc.rs` | 22 | 36,4 % | 68,2 % |
| `disque/vrai.rs` | 75 | 81,3 % | 92,0 % |
| `ecrivain.rs` | 48 | 83,3 % | 93,8 % |
| `journal.rs` | 22 | 90,9 % | 100 % |
| `partage.rs` | 76 | 84,2 % | 96,1 % |
| `plantage.rs` | 12 | 91,7 % | 91,7 % |
| `plume.rs` | 27 | 96,3 % | 96,3 % |
| `reglages.rs` | 17 | 88,2 % | 100 % |
| `relecture.rs` | 11 | 90,9 % | 90,9 % |
| `sel.rs` | 12 | 58,3 % | 91,7 % |
| `fil.rs`, `noms.rs` | 2 | 100 % | 100 % |

Les deux fichiers sous 80 % sont ceux qui posent les questions à Windows : ce qui reste n'y
change que des réponses que le PC des essais ne donne pas (voir plus bas).

### Les mutations non vues

Lignes de f336c78.

Équivalentes ou sans effet (20) :

- **`sel.rs:33`, `|` en `^` (1)** : `a << 64` n'a aucun bit en commun avec un nombre de 64 bits.
- **`disque/vrai.rs:31` (2) et `:34`, `|` en `^` (1)** : les drapeaux de partage n'ont aucun bit
  en commun.
- **`disque/vrai.rs:281`, `n + 1` en `n * 1` (1)** : couper avant ou après le dernier saut de
  ligne donne le même texte.
- **`disque/vrai.rs:210` (1)** : un journal dit mal fini est jugé de nouveau par `reprendre`, qui
  n'y change rien s'il est bien fini.
- **`disque/vrai.rs:222` (1)** : un dossier qui ne se lit pas pour une autre raison qu'absent
  refuse ensuite sa création ou son ouverture : même refus.
- **`plume.rs:152` (1)** : une autre erreur à l'ouverture se retrouve à `commencer`, qui refuse
  pour la même raison.
- **`ecrivain.rs:177` (2) et `:266` (1)** : une tentative de plus, à la minute suivante, d'effacer
  un journal détaillé déjà effacé.
- **`partage.rs:220` et `:221` (2)** : sans `eteindre`, l'heure d'allumage passée suffit déjà à le
  dire éteint (l'heure ne recule pas).
- **`partage.rs:239`, `>` en `>=` (1)** : l'arrêt attend alors toujours ses 200 ms, ce qui tient
  sa promesse (« 200 ms au plus »).
- **`relecture.rs:15`, `<` en `<=` (1)** : avec exactement 1 000 lignes, la copie est lue pour
  rien, et les mêmes 1 000 lignes restent.
- **`bord/ce_pc.rs:97`, `vec![]` (1)** : c'est déjà ce qu'elle rend.
- **`bord/appels.rs:64` (1)** : `RtlGetVersion` répond sans la taille de la structure.
- **`plantage.rs:49` (1)** : le crochet n'est posé que par `Journal::ouvrir`, sur le vrai disque,
  où aucune écriture ne peut planter exprès ; les essais du plantage passent par le disque imité,
  sans crochet. Vue depuis `8388ddd` : `le_fil_journal_se_fait_connaitre_du_crochet` vérifie
  que le fil « journal » s'est fait connaître (relance du 12 déc. sur `plantage.rs`).
- **`bord/appels.rs:152`, la taille du tampon (2)** : seul un nom de plus de 128 signes dans le
  registre changerait.

Qui dépendent du PC qui lance les essais (17) : ni le domaine (`appels.rs:126`, 3), ni les noms de
l'écran de connexion (`:140`, 3), ni le compte (`:222`, `:226`, `:235`, 5), ni la version de
Windows (`ce_pc.rs:107-108`, 6) ne sont les mêmes d'un PC à l'autre (un PC hors domaine, un
serveur d'intégration lancé en service ou en administrateur, Windows 10 ou 11). Un essai qui les
fige ne passerait que sur un PC.

### Vu en écrivant les essais

- **Corrigé le 12 déc. (`8388ddd`)** : le temps du PC imité est arrêté, et l'essai attend que
  la perte soit écrite avant le message suivant.
- **Vu à la relance du 12 déc., corrigé au deuxième audit de suivi (`9a09b58`)** :
  `plantage.rs`, `==` en `!=` dans `poser` (le crochet croit que le fil qui plante est le fil « journal »,
  et inversement) n'était vue par aucun essai : seuls les essais du programme d'essai posent le
  vrai crochet, et aucun ne fait planter un fil pendant que le fil « journal » écrit. Le choix
  passe dans `plantage::a_noter`, un `match` sur les trois fils, figé par
  `plantage::le_crochet_sait_qui_plante`. Relancé le 12 déc. sur `45b5cfd` (`a_noter`, et ce que
  la correction du sel a touché : `Ecrivain::sel`, `sel_lu`, `VraiDisque::creer_sel`) : 10
  mutations, 7 vues, 2 qui ne compilent pas, une non vue hors de ces fonctions, prise par le
  filtre (`bord/appels.rs`, `construction`, déjà dite plus haut).
- Avant la correction : **`reprise::une_fin_abimee_tenue_ailleurs_ne_retient_pas_chaque_ligne` échouait parfois** sur le
  code non muté, quand le PC est chargé : `[ATTENTION] journal : 1 ligne perdue` arrive avant
  `[INFO] essai : neuf`, et non après (3 fois sur 4 au premier lancement de la vérification ;
  jamais en 15 lancements seuls). L'ordre de ces deux lignes dépend du moment où le fil voit la
  perte.
