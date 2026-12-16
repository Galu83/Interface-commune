# Interface commune — contrôle court après le suivi n° 12, au commit 4ea380e (branche `main`)

Contrôle en lecture seule, limité à A12m-1 et au diff `9a349be..4ea380e` (2 commits, 7 fichiers, +314 −9), par la
session de l'audit n° 12. Le rapport n° 12, ajouté au dépôt tel quel, n'est pas rejugé. Chaque `fichier:ligne`
est pris à 4ea380e. « Exécuté » : je l'ai fait tourner ; « lu » : je l'ai seulement lu.

**Verdict : À LA HAUTEUR, sous réserve** de deux passages GitHub encore en cours à la fin de ma lecture :
« Vérifications » 49693279272 et « Sobriété » 49693279422. Si l'un des deux échoue, ce verdict ne vaut plus.

## 1. A12m-1 : corrigé

| Endroit | Exact ? | Preuve |
|---|---|---|
| `docs/SECURITE.md:123` | oui | Les quatre chemins tenus sont nommés, et le seul qui ne l'est pas aussi. Navigation : `src/dessin/parametres/navigation.rs:178` ; `aller_a` : `src/dessin/parametres.rs:130` ; `aller_a_par_recherche` passe par `aller_a` ; page disparue : `:210`. Les essais cités existent. |
| le champ `page`, `src/dessin/parametres.rs:46-48` | oui | Il dit de passer par `aller_a`, et que l'écrire laisse ouvertes la sous-page et les questions. |
| `montrer_la_page`, `src/dessin/parametres.rs:134-137` | oui | « Le seul endroit **de la bibliothèque** », et le champ public est rappelé. |
| `docs/ORGANIGRAMME.md:911` | oui | Même précision. |
| `docs/audits/SUIVI.md:350`, `:367-370` | oui | Le défaut, sa classe et la raison de garder le champ public sont justes. |

Exécuté, par un essai jetable : `aller_a_par_recherche` referme les deux questions ; `page` écrit directement
laisse ouvertes la sous-page et la question, comme le disent maintenant les documents.

## 2. L'essai neuf

`une_page_disparue_referme_les_questions` (`tests/sans_fenetre_parametres/navigation.rs:247`), sur une copie :

| Faute posée dans `suivre` (`src/dessin/parametres.rs:209-210`) | Échoue ? |
|---|---|
| celle de la remarque R-2 : page disparue, `self.page = i` | oui (exécuté) |
| page disparue : seule la sous-page est refermée | oui, « effacer ? » encore ouverte (exécuté) |
| page gardée à un autre rang : tout est refermé | oui (exécuté) |

Sans faute, il passe. Il tient les deux sens : ce qui doit se refermer, et ce qui ne doit pas l'être.

## 3. Défaut nouveau dans ce diff

**Aucun.** La remarque R-1 est traitée (`tests/boutons_rouges.rs`, au-dessus de `PERMISES`), et R-2 aussi. R-3 et
R-4 restent de simples remarques ; la raison donnée pour chacune est juste.

## 4. Les notes et le verdict mécanique

| Note | n° 12 | ici |
|---|---|---|
| racine, critère 6 | 9,5 | **10** (A12m-1 fermé) |
| racine, les autres critères | 10 | 10 |
| projet | 9,5 | **10** |

| Condition | État |
|---|---|
| E1 | **déclarée** par l'Atelier du projet (`verifier-branche` : LIVRABLE) ; je ne l'ai pas relancée, ce n'est pas ma preuve |
| E2, E3, E5, E6 | passées (lu) : aucun défaut ouvert, garanties exactes, ni format ni cœur touchés |
| E4 | **sous réserve** : 49693279422 en cours. Dans `src/`, seuls des commentaires changent depuis 9a349be, où les 17 budgets étaient tenus : rien ne laisse attendre un écart |
| CI | **sous réserve** : 49693279272 en cours ; trois travaux sur quatre finis avec succès, il reste « Mise en forme, contrôle et tests » |
| Défaut bloquant | aucun |
| Chaque note au plancher, aucune baisse | oui |

## 5. Ce qui n'est pas vérifié

- Les deux passages GitHub, à lire jusqu'au bout.
- Le banc n'a pas de passage sur 4ea380e ; le dernier, sur 9a349be (49685302663), a réussi avec 0 écart, et le code
  livré n'a pas changé depuis.
- Le reste de la suite : seuls les essais de navigation des Paramètres ont été lancés ici.
