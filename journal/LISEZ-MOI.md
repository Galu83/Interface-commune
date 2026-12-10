# Le journal commun

Le fichier où chaque logiciel note ce qui lui arrive, tenu pour tous de la même façon : taille
bornée, rien de privé dedans, jamais de ralentissement ; et le texte de « Signaler un problème ».
La conception : [`docs/ORGANIGRAMME-JOURNAL.md`](../docs/ORGANIGRAMME-JOURNAL.md).

## Où on en est

| Paquet | Ce que c'est | État |
|---|---|---|
| `journal/coeur` (`journal-commun-coeur`) | ce qui décide : nettoyage, forme, répétitions, tenue, rapport ; ni disque, ni horloge, ni Windows, aucune dépendance | fait |
| `journal` (`journal-commun`) | ce qui écrit : l'écrivain et son fil, le bord Windows | à faire |
| `src/signaler.rs` de l'interface commune | la fenêtre « Signaler un problème » | à faire |

## Comment un projet le prendra

Par Git, figé sur un commit, comme l'interface commune (`README.md`). **Attendre le paquet
`journal`** : c'est lui, avec sa façade, que les projets prendront ; le cœur seul n'écrit rien.

## Le cœur en deux mots

- `nettoyer` rend un `Nettoye`, que lui seul sait fabriquer, et `composer` n'accepte que lui : une
  ligne pas nettoyée ne se compile pas.
- L'appelant coupe un texte trop long (`borner`) avant de le déposer ; le nettoyage, lui, coupe
  toujours **après** avoir remplacé.
- `Caches` : les dossiers et les noms à cacher. Un nom en plusieurs mots est cherché entier : qui
  veut cacher aussi chaque mot les donne un par un.
- Un nom refusé (`NomRefuse` : trop court, trop courant) n'est pas une panne ; `TropNombreux`
  (plus de 256) doit se voir.
- Le temps et l'heure sont toujours donnés, jamais lus.

## Vérifier

`cargo test -p journal-commun-coeur` ; `cargo clippy -p journal-commun-coeur --all-targets -- -D
warnings`.

Une règle de nettoyage de plus : son fichier dans `coeur/src/nettoyage/`, son tableau dans
`coeur/tests/essais/`, et toujours l'essai de ce qu'elle ne doit **pas** prendre (`intact.rs`).
