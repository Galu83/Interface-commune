# Les tests de mutation d'`ic-coeur`

Dernier passage : nuit du 12 décembre 2026, sur `refonte` (9fb1518), puis les essais ajoutés
(cbb55fe et 5e41a46). Règle : 80 % au moins de mutations vues dans les modules
critiques (méthode, note 5b).

## Comment le relancer

`cargo mutants -p ic-coeur --shard k/8 --jobs 2 --timeout 60 --no-shuffle`, la nuit, chaque
tranche par `chacun-son-tour --fond` (environ 4 minutes chacune). **`TMP`, `TEMP` et `TMPDIR`
hors du dossier du dépôt** (`.Commun\.local\essais\…`) : sous le dépôt, la copie de
cargo-mutants hérite du `.cargo/config.toml` local, toutes les mutations se construisent dans
un seul dossier et les résultats sont faux (perdu une fois, le 12 déc.). Jamais
`CARGO_TARGET_DIR` sur cet appel.

## Le résultat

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

## Les mutations équivalentes (aucune entrée ne change le résultat)

Après le retrait du code redondant (audit A12-28, ci-dessous), relancé le 12 déc. sur
`placement.rs`, `placement/pixels.rs` et `textes/raccourcis.rs` : `placement.rs` 302 vues sur
306 (98,7 %), `pixels.rs` 3 sur 3, `textes/raccourcis.rs` 45 sur 45 (100 %). Il ne reste que
quatre mutations équivalentes dans ces fichiers (au lieu de 39).

- **`placement.rs`, 2 mutations du repli de `vers_i32`** (`<` en `<=` ou `==`) : toutes les
  places sont bornées par le bas, le repli ne voit jamais de valeur négative trop grande. Il y en
  avait 16 : `vers_i32` était recopiée dans sept fonctions, c'est maintenant une seule fonction.
- **`placement.rs`, les `> 0` de `ecran_de`** (2) : un côté nul donne une aire nulle.
- **`theme/couleurs.rs:41`, `>` en `>=` dans `contraste`** : à luminances égales, même paire.

Disparues avec le code retiré : les 16 mutations de la garde des zones vides et des places de
départ de `placer`, `placer_au_point` et `placer_contre_l_icone` (le calcul commun `Pose` porte une seule garde,
nécessaire), le `!` de `loin_de`, et les 4 de `textes/raccourcis.rs`. Retirer le `!couvre` de
`loin_de` a montré quatre mutations de `couvre` que plus aucun essai ne voyait (le point à droite
de la place centrée) : l'essai `loin_de_juste_a_cote_du_centre` les voit.
- **`gestes/temps.rs:23`, 2 mutations de `<impl Horodatage for Instant>::depuis`** : pas
  équivalentes, mais impossibles à essayer dans le cœur (un `Instant` ne se crée que par
  `Instant::now`, interdit au cœur par `tests/etages.rs`) ; la logique pure passe par la fausse
  horloge.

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
