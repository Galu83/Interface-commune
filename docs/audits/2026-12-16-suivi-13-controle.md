# Interface commune — contrôle court après le suivi n° 13, au commit 9c259c4 (branche `main`)

Contrôle en lecture seule du diff `539feb9..9c259c4` (4 commits, 23 fichiers), par la session de l'audit n° 13 :
A12n-1 à A12n-5, R-1, R-2, et ce que la correction a pu casser. Chaque `fichier:ligne` est pris à 9c259c4.
« Exécuté » : je l'ai fait tourner, sur une copie, sans fenêtre ; « lu » : je l'ai seulement lu.

**Verdict : À LA HAUTEUR.** Les sept points sont corrigés. Deux défauts nouveaux, mineurs, non bloquants : A13c-1
(le focus perdu après « Non ») et A13c-2 (une ligne du délai qu'aucun essai ne protège).

## 1. Les sept points

| Point | Corrigé ? | Preuve |
|---|---|---|
| A12n-1, seconde demande de focus ignorée d'egui | **oui** | Exécuté : après une vraie pose, une demande vers un numéro inconnu, vers un texte ou avec une donnée jointe n'efface plus le délai. Le greffon suit le focus qu'egui a réellement, plus la demande (`src/dessin/controles/sensible/focus.rs`). Les mêmes essais échouent à 539feb9. |
| A12n-2, contrôle devenu sensible sous le focus | **oui** | Exécuté : greffon branché à 0, 1 ou 10 images ; contrôle qui devient sensible, même à la seconde passe d'une image ; « Effacer » puis « Oui » ; « Confirmer » d'une fenêtre simple ; accent qui paraît ; « Rechercher » devenu « Installer ». Aucun clic ne part. Les commentaires faux sont corrigés (lu). |
| A12n-3, touche tenue depuis une autre fenêtre | **oui** | Exécuté : retour de la fenêtre et répétition, dans les deux ordres, et fenêtre rouverte : rien ne part. Le reste est une limite écrite (point 4). |
| A12n-4, interrupteur oublié sans `sensible` | **oui** | Exécuté : trois oublis posés, tous vus par `aucun_interrupteur_oublie`, même avec la fonction rangée sous un autre nom. Changement type n° 5 au §15 ; ce que l'essai ne voit pas (un menu, un bouton, les pages d'un logiciel) est écrit. |
| A12n-5, fautes F2 à F5 non vues | **oui** | Exécuté : les quatre, reposées dans le nouveau code, font chacune échouer au moins un essai (point 3). |
| R-1, Entrée tenue ouvre et confirme | **oui** | Exécuté : une touche tenue ne confirme jamais, en fenêtre simple comme dans les Paramètres. |
| R-2, mot de recherche oublié | **oui** | Exécuté : deux mots retirés de `crates/ic-coeur/src/parametres/pages.rs` et un titre sans mot, tous vus par `chaque_carte_a_son_mot_de_recherche`. Le §15 cite le fichier (n° 4 et 5). |

**`tests/commun/code_lu.rs` et `tests/boutons_rouges.rs`** (lu) : `code_seul`, `mot_seul` et `dans_sensible` sont les
mêmes fonctions qu'avant, déplacées et rendues publiques. `PERMISES` garde ses 8 lignes ; deux suivent la nouvelle
écriture de leur ligne de code. Rien n'a été assoupli.

## 2. Nouveaux contournements essayés (exécuté)

28 essais à moi, tous réussis à 9c259c4 (certains mesurent une limite au lieu de juger). La première série, lancée aussi à 539feb9, y échouait 14 fois, dont une par
une attente fausse de ma part, corrigée depuis : les attaques mordent bien.

- **Ordre dans une image** : touche avant ou après la pose, deux poses, deux passes ; aucun événement perdu ni doublé
  quand le focus est ailleurs.
- **Plusieurs fenêtres** : fenêtre rouverte touche tenue, fenêtre enfant dessinée dans l'image de sa mère.
- **Contrôle caché puis remontré** : 1, 2 et 5 images, avec ou sans nouvelle pose.
- **Numéros** : alternance sensible et ordinaire à chaque image, page changée sous le focus, appareil du volet retiré.
- **Champ de texte** sensible validé par Entrée ; accent inactif ou absent, puis revenu ; apparence réappliquée
  pendant le délai.

## 3. Fautes posées (exécuté)

36 fautes, sur `boutons_sensibles`, `boutons_rouges`, `oublis_des_parametres` et les essais de `toutes_faites` seulement :
**33 vues, 3 non vues**.

| Fautes | Résultat |
|---|---|
| F2 (première demande gardée), F3 (le délai revient), F4 (une seule mémoire pour toutes les fenêtres), F5 (Entrée de loin ignorée) | vues |
| 9 dans `focus.rs` et 3 dans `sensible.rs` : retour perdu, liste des sensibles jamais vidée, retour oublié s'il y a une attente, minimum au lieu du maximum, première image, « devient sensible » sans délai ou sans retenue, répétition acceptée, âge de l'accent ignoré, numéro propre retiré, touches rendues en désordre, focus venu pendant le dessin | vues |
| branchement retiré d'`appliquer`, pages sans numéro, « Non » (focus gardé d'une page à l'autre, pris à la souris, jamais pris, sans numéro propre) | vues |
| fenêtre simple : accent gardé à la réouverture, clé ignorée, numéro sans la clé ou sans l'attente | vues |
| interrupteur des recherches et « Installer » sortis de `sensible`, interrupteur nouveau (deux écritures), trois oublis de recherche | vues |
| « Non » mis dans un simple `scope` | non vue, **équivalente** : il garde un numéro à lui. La vraie faute, sans numéro propre, est vue |
| titre d'une carte passé par une variable | non vue : remarque R-4 |
| `src/dessin/toutes_faites/simple.rs:214` retirée | **non vue : A13c-2** |

## 4. Les deux limites déclarées

| Limite | Mesurée | Bien dite ? | Pont coupé | Pont activé |
|---|---|---|---|---|
| Touche tenue depuis une autre fenêtre, première répétition après 500 ms | 1 clic (20 à 539feb9) | oui ; « très long » est un peu fort (R-1) | acceptable | acceptable : il faut l'appui juste avant le retour, un délai de répétition long, et le focus déjà sur le bouton |
| Deux contrôles sensibles dessinés tour à tour à la même place | 1 clic sur le second ; 0 avec `push_id` | oui, dans `docs/SECURITE.md`, `docs/MIGRATION.md` et au-dessus de `sensible` ; le cas d'une liste manque (R-2) | acceptable : seul le focus de l'utilisateur est en jeu | acceptable, **à condition** que chaque logiciel relise ses boutons avant l'activation ; le danger est de la même classe que la limite déjà écrite « après 500 ms, un appui fait partir le bouton » |

## 5. Défauts nouveaux

- **A13c-1, mineur, critère 5a, racine** — `src/dessin/parametres/general.rs:17-29`. Aux Paramètres, page Général, au
  clavier : Entrée sur « Rétablir… », la question s'ouvre, le focus est sur « Non » ; Entrée : la question se ferme
  et **le focus est perdu**. Le Tab suivant repart du champ de recherche, en haut. À 539feb9, le focus revenait à « Rétablir… » :
  c'est le prix du numéro propre de « Non ». « Effacer le journal » fait de même. Rien de dangereux, mais écrit nulle
  part. Correction : rendre le focus au bouton de la question quand « Non » a été choisi au clavier, sans qu'une touche
  tenue rouvre la question ; ou l'écrire. Exécuté, avant et après.
- **A13c-2, mineur, critère 5b, racine** — `src/dessin/toutes_faites/simple.rs:214`. Sans cette ligne, un accent sensible
  qui disparaît ou devient inactif, puis revient avec la même clé, garde son ancienne heure : Entrée le valide à
  l'instant où il revient. Le code est juste, mais aucun essai ne tient la ligne. Un essai à moi (absent 1 ou 5 images,
  retiré ou inactif) passe sans la faute et échoue avec. Correction : ajouter cet essai.

## 6. Remarques, non notées

- **R-1** : « un délai de répétition très long » (`docs/SECURITE.md:268-270`). De mémoire, Windows propose quatre
  réglages, d'environ 250 ms à 1 s : les deux plus longs dépasseraient 500 ms. « Plus long que celui d'origine » serait plus
  juste. Non mesuré.
- **R-2** : la seconde limite vaut aussi pour une **liste** : une ligne disparaît, la suivante prend sa place et son
  focus (exécuté : 1 clic sur la seconde). Et, dans une fenêtre simple, pour **la même clé avec un autre objet** : le titre
  passe du premier au second, Entrée valide dans la même image (exécuté). À dire dans `docs/MIGRATION.md` : un numéro par
  ligne, une clé par objet.
- **R-3** : un logiciel qui pose **lui-même** le focus (`request_focus`) sur un bouton sensible n'a pas de délai
  (exécuté : 1 clic). La bibliothèque ne le fait jamais (lu). `docs/MIGRATION.md` conseille le choix sûr ; il pourrait
  l'interdire sur un bouton sensible.
- **R-4** : `chaque_carte_a_son_mot_de_recherche` ne lit que les titres écrits `t.nom` juste après l'icône. Un titre passé
  par une variable lui échappe, sans bruit. Aucune carte ne le fait aujourd'hui, et le §15 renvoie à une carte écrite `t.nom` : je ne
  le compte pas comme un oubli silencieux. Mais le §15 dit « pour toute carte » : l'écrire plus juste suffirait.

## 7. Les notes et le verdict mécanique

| Critère, racine | contrôle du n° 12 | n° 13 | ici | Raison |
|---|---|---|---|---|
| 4. facilité à modifier | 10 | 8,5 | **10** | A12n-4 fermé |
| 5a. solidité | 10 | 8,5 | **9,5** | A12n-1 et A12n-2 fermés ; A13c-1 (−0,25 : 9,75, arrondi à 9,5) |
| 5b. tests | 10 | 9,5 | **9,5** | A12n-5 fermé ; A13c-2 (−0,25 : 9,75, arrondi à 9,5) |
| 6. fidélité au plan | 10 | 9,5 | **10** | A12n-3 fermé |

Critères 1 à 3 de la racine : non rejugés, rien dans le diff ne les baisse. Note du projet : **9,5**, contre 8,5 au n° 13.

| Condition | État |
|---|---|
| Défaut bloquant | aucun : plus de majeur en 5a ni 5b, aucun point « en partie » ou « non » |
| Planchers | tenus |
| Baisse d'un demi-point depuis l'audit précédent (n° 13) | aucune |
| E1 | non vérifiée ici : `verifier-branche` n'a pas été relancé |
| E2, E3, E5, E6 | passées (lu) |
| E4 et les trois passages GitHub | **déclarés** réussis par la session qui a demandé ce contrôle (49721244130, 49721244737, 49721248034) ; je ne les ai pas relus |

**À dire franchement** : face au contrôle du n° 12, 5a et 5b restent un demi-point plus bas. J'applique la règle telle
qu'écrite, « entre deux audits », donc depuis le n° 13. Si la référence devait être la meilleure note passée, A13c-1 et
A13c-2 seraient bloquants par la baisse : ce choix revient à l'Atelier Master. Les deux corrections sont petites.

## 8. Ce qui n'est pas vérifié

- Le vrai chemin, d'UI Automation à egui, un vrai lecteur d'écran et une vraie fenêtre : le pont n'a pas été activé.
- Le délai de répétition réel de Windows, et l'ordre réel de ses messages au retour d'une fenêtre.
- La suite entière : seuls les essais nommés au point 3 ont été lancés, plus les miens.
- Les 29 fautes de l'Atelier, non refaites ; les passages GitHub, non relus.
