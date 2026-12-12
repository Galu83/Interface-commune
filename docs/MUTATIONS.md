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

Lignes de `placement.rs` après cbb55fe.

- **`placement.rs`, 16 mutations du repli de `vers_i32`** (`<` en `<=`, `==` ou `>`), dans
  `placer`, `placer_au_point`, `placer_contre_l_icone`, `garder_visible`,
  `place_au_changement_d_echelle`, `centrer`, `loin_de` : toutes les places sont bornées par le
  bas, le repli ne voit jamais de valeur négative trop grande (dans `garder_visible` et
  `loin_de`, aucune valeur hors des 32 bits).
- **`placement.rs`, 18 mutations de places qu'un `clamp` ramène de toute façon** : la garde
  `z[2].max(zg + 1)` / `z[3].max(zh + 1)` de `placer` (4) et de `placer_au_point` (2), celle de
  `zb` dans `placer_contre_l_icone` (2), les places de départ des côtés de la barre dans
  `placer` (8 : lignes 71 à 74), et les `> 0` de `ecran_de` (2 : un côté nul donne une aire nulle).
- **`placement.rs:426`, le `!` de `find(… && !couvre(…))` dans `loin_de`** : une place candidate
  ne couvre jamais le point.
- **`theme/couleurs.rs:41`, `>` en `>=` dans `contraste`** : à luminances égales, même paire.
- **`textes/raccourcis.rs`, 4 mutations** (lignes 98, 99, 113, 114) : la branche
  `touche_de_fonction` et la branche `(Some(un), None)` de `touche` rendent la même chose que la
  branche générale.
- **`gestes/temps.rs:23`, 2 mutations de `<impl Horodatage for Instant>::depuis`** : pas
  équivalentes, mais impossibles à essayer dans le cœur (un `Instant` ne se crée que par
  `Instant::now`, interdit au cœur par `tests/etages.rs`) ; la logique pure passe par la fausse
  horloge.

## Code redondant trouvé (non corrigé, à décider à l'audit)

- `placer` : la garde `z[2].max(zg + 1)` / `z[3].max(zh + 1)` ne sert à rien (les bornes
  `.max(1)` et `.max(zg + m)` qui suivent suffisent) ; dans `placer_au_point` et
  `garder_visible`, elle est nécessaire (sans elle, `clamp` plante sur une zone inversée).
- `placer` : les places de départ des côtés Bas, Haut, Gauche et Droite sont en partie inutiles,
  le `clamp` final les ramène à la borne.
- `loin_de` : le test `!couvre` du premier `find` ne change jamais rien.
- `textes/raccourcis.rs` : `touche_de_fonction` et sa garde, et la branche `(Some(un), None)` de
  `touche`, pourraient partir sans rien changer.
