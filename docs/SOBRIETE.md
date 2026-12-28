# Sobriété

La règle : **les budgets de sobriété sont mesurés et tenus ; la refonte n'est pas pire que
l'ancienne version** (`main` avant la bascule), pour la mémoire, les images dessinées au repos et
le temps d'ouverture. Ce document en garde la méthode, les chiffres côte à côte et les budgets
(défaut A12-3 de l'audit du 12 déc., `docs/audits/2026-12-12.md`, E4).

## Ce qui est mesuré

Chaque essai lance le fil des fenêtres comme le fait `Horloge`
(`horloge::lancer_le_fil_des_fenetres`, thème de Windows suivi), avec un logiciel inventé, puis :

| relevé | ce que c'est |
|---|---|
| `preparation_ms` | du lancement du fil des fenêtres à la fenêtre du volet prête (`Liens::surface_prete`) : polices, fenêtre, OpenGL, images de mise en place |
| `memoire_prete_mo` | mémoire privée, 2 s après la préparation, rien d'ouvert |
| `volet_froid_montre_ms`, `volet_froid_fini_ms` | première ouverture du volet : du clic (la demande) à la première image montrée (le voile levé), puis à la dernière image. Les effets d'animation de Windows sont coupés sur le serveur : ce temps ne mesure **aucun fondu** (voir « Le rythme d'un fondu ») |
| `images_volet_ouvert_par_s` | images complètes par seconde, volet ouvert et à sa place, sans rien toucher (10 s, à partir d'1 s après la fin de l'animation) |
| `volet_reste_ouvert` | 1 si le volet est resté ouvert pendant ce comptage (sinon le chiffre d'avant ne vaut rien) |
| `memoire_volet_ouvert_mo` | mémoire privée, volet ouvert |
| `menu_froid_montre_ms`, `menu_froid_fini_ms` | première ouverture du petit menu, comme pour le volet |
| `volet_chaud_*`, `menu_chaud_*` | les ouvertures suivantes (trois de chaque, volet et petit menu tour à tour) : leur médiane |
| `memoire_parametres_mo` | mémoire privée, Paramètres ouverts depuis 3 s (créés et dessinés, jamais montrés) |
| `images_repos_par_s`, `reveils_repos_par_s` | tout fermé, 3 s après : images complètes et réveils de la logique du volet par seconde (10 s) |
| `memoire_repos_mo` | mémoire privée à la fin de ce repos, après toutes les ouvertures |
| `memoire_pointe_mo` | la plus haute mémoire privée de tout l'essai |

Les mesures prises :
- **mémoire** : la mémoire privée du processus (`systeme::ressources().memoire_privee`, celle du
  Gestionnaire des tâches), en Mo ; la pointe est relevée toutes les 5 ms par un fil à part (une
  pointe plus brève peut lui échapper) ;
- **images** : `volet::images_dessinees` (une image complète : dessin egui, OpenGL, échange des
  tampons) ; **réveils** : `volet::reveils_de_la_logique` ;
- **ouverture** : les images vues par `volet::observer` (`ImageVue::depuis_clic`).

## La méthode

- **Le même programme dans les deux versions** : `examples/mesure_sobriete.rs`. L'ancienne version
  est la branche `mesure/sobriete-main` : `main` (262ae1f) plus ce seul fichier, à l'identique.
- **Le même serveur, dans le même passage** : le workflow `.github/workflows/sobriete.yml` compile
  les deux programmes (optimisés, `--release`), puis lance les essais en alternant les versions
  (l'ordre tourne à chaque tour). Chaque essai est un processus neuf (winit n'accepte qu'une boucle
  de fenêtres par programme, et une ouverture à froid ne se refait qu'ainsi). Un tour
  d'échauffement n'est pas compté ; puis 7 essais par version ; on garde la **médiane**, avec le
  plus petit et le plus grand relevé.
- **De vraies fenêtres, jamais sur le PC de développement** : le volet et le petit menu sont
  dessinés pour de vrai mais voilés (`volet::observer`), les Paramètres créés et dessinés mais
  jamais montrés (`autres_fenetres::garder_cachees`). Le programme ne fait rien sans
  `ESSAI_SOBRIETE=oui`, posée seulement par le workflow. Une mesure sans fenêtre ne mesurerait pas
  la même chose : un rendu sans fenêtre (les captures) ne passe ni par la boucle de winit, ni par
  OpenGL, ni par la préparation de la fenêtre, là où vivent la mémoire du pilote, les images
  demandées au repos et le temps d'ouverture.

## La machine

Le serveur de la CI : GitHub, `windows-latest` (machine virtuelle ordinaire, sans carte
graphique) ; son processeur, sa mémoire et son système sont écrits par l'étape « Le serveur » de
chaque passage. OpenGL y est fait par Mesa (llvmpipe), qui dessine par le processeur : les temps et
la mémoire y sont plus grands qu'avec une carte graphique. La comparaison vaut parce que les deux
versions passent sur le même serveur, dans le même passage ; un chiffre seul ne dit rien d'un PC.

## Les chiffres

**Dernière mesure** (28 déc. 2026) : passage n° 52197725214 du workflow « Sobriété », sur 3a4870d (`main`), le
commit jugé par le suivi n° 17 : **les 17 budgets tenus**. L'ancienne version est toujours c33849c. Le tableau
ci-dessous est celui de ce passage.

**Mesurés avant**, les 17 budgets tenus à chaque fois. GitHub ne donne pas toujours le même processeur : les
temps changent alors pour les **deux** versions à la fois. Seul l'écart entre les deux se lit.

| Passage | Commit | Processeur (AMD EPYC) | Volet à froid, montré : refonte, ancienne |
|---|---|---|---|
| 52197725214 (28 déc.) | 3a4870d | 9V74 | 3,3 ms ; 3,3 ms |
| 52156752961 (27 déc.) | 437d348 | 9V74 | 4,0 ms ; 4,0 ms |
| 51277896150 (23 déc.) | 61c50d4 | 7763 | 4,3 ms ; 4,1 ms |
| 49741526287 (16 déc.) | 949303c | 7763 | 4,2 ms ; 4,1 ms |
| 49693279422 (16 déc.) | 4ea380e | 7763 | 4,4 ms ; 4,3 ms |
| 49685298810 (16 déc.) | 9a349be | 9V45 | 3,4 ms ; 3,3 ms |
| 49672056885 (16 déc.) | fe61251 | 9V74 | 4,0 ms ; 3,8 ms |
| 49542551459 (15 déc.) | 0838746 | 9V45 | 3,2 ms ; 3,2 ms |

**Mesuré avant, le 12 décembre 2026** : passage n° 49001611234 du workflow « Sobriété ». La refonte est
à ec7b119 (`mesure/sobriete-refonte`) ; depuis, ni `src/`, ni `crates/`, ni les exemples, ni les
dépendances n'ont changé. L'ancienne version est c33849c (`main` 262ae1f, avec le même programme de
mesure). **Tous les budgets sont tenus** : la refonte n'est pas plus lourde que l'ancienne.
Le premier passage (n° 48918312870, sur f754e62) donnait le même verdict.

Serveur : AMD EPYC 9V74, 4 processeurs logiques, 16 Go de mémoire, Windows Server 2025 Datacenter.

| mesure | refonte | ancienne | budget |
|---|---|---|---|
| `preparation_ms` | 214.9 (203.9–306.3) | 211.0 (205.2–239.4) | tenu (≤ 245.2) |
| `memoire_prete_mo` | 58.1 (55.9–59.4) | 57.2 (55.5–59.3) | tenu (≤ 61.0) |
| `volet_froid_montre_ms` | 3.3 (3.2–3.5) | 3.3 (3.1–3.4) | tenu (≤ 5.3) |
| `volet_froid_fini_ms` | 4.3 (4.2–4.6) | 4.2 (4.1–4.6) | tenu (≤ 6.2) |
| `images_volet_ouvert_par_s` | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | tenu (≤ 0.2) |
| `volet_reste_ouvert` | 1.0 (1.0–1.0) | 1.0 (1.0–1.0) | — |
| `memoire_volet_ouvert_mo` | 58.1 (55.9–59.4) | 57.2 (55.5–59.3) | tenu (≤ 61.0) |
| `menu_froid_montre_ms` | 12.3 (11.8–12.9) | 12.4 (11.9–12.5) | tenu (≤ 14.4) |
| `menu_froid_fini_ms` | 12.9 (12.5–13.7) | 13.0 (12.4–13.2) | tenu (≤ 15.0) |
| `volet_chaud_montre_ms` | 2.0 (1.9–2.2) | 2.0 (1.9–2.1) | tenu (≤ 4.0) |
| `volet_chaud_fini_ms` | 2.8 (2.7–3.2) | 2.9 (2.8–3.0) | tenu (≤ 4.9) |
| `menu_chaud_montre_ms` | 2.1 (2.1–2.3) | 2.1 (2.0–2.2) | tenu (≤ 4.1) |
| `menu_chaud_fini_ms` | 3.0 (3.0–3.3) | 3.0 (2.9–3.1) | tenu (≤ 5.0) |
| `memoire_parametres_mo` | 66.0 (63.4–66.9) | 64.6 (63.3–66.0) | tenu (≤ 67.8) |
| `images_repos_par_s` | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | tenu (≤ 0.0) |
| `reveils_repos_par_s` | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | tenu (≤ 0.0) |
| `memoire_repos_mo` | 66.0 (63.3–66.8) | 64.5 (63.3–65.9) | tenu (≤ 67.7) |
| `memoire_pointe_mo` | 66.2 (64.3–66.9) | 65.9 (64.0–68.0) | tenu (≤ 70.0) |

Chaque case : médiane (plus petit–plus grand), sur 7 essais.

## Le rythme d'un fondu

Les relevés `_fini_ms` ci-dessus ne disent rien du fondu : sur le serveur de GitHub, les effets
d'animation de Windows sont coupés, et la fenêtre se montre d'un coup. Mesuré à part le 15 décembre 2026
(passage n° 49626509115, branche `mesure/fondu`, partie de c07d7e1), effets remis pour l'essai, 5 essais
par réglage ; « livré » ne synchronise pas l'échange d'images avec l'écran, « synchronisé » le fait :

| relevé | livré | synchronisé |
|---|---|---|
| ouverture du volet, durée (83 ms voulues) | 86,5 ms | 113,2 ms |
| ouverture, écart entre deux images : médian, pire | 16,4 ms ; 17,0 ms | 16,6 ms ; 41,3 ms |
| fermeture du volet, durée | 86,7 ms | 95,9 ms |
| fermeture, écart entre deux images : médian, pire | 16,6 ms ; 20,3 ms | 16,6 ms ; 40,3 ms |
| l'échange d'images le plus long (ouverture) | 0,7 ms | 39,7 ms |

Le petit menu donne les mêmes ordres de grandeur. Une image toutes les 16 ms suffit donc, et l'échange
non synchronisé ne fait jamais attendre. Ce n'est pas un budget : le serveur n'a pas de vrai écran, et le
blocage qui suit un écran retiré ne peut pas y être reproduit.

## Les budgets retenus

- **Pas pire que l'ancienne, à la marge de mesure près** : pour chaque temps, chaque mémoire et
  les images volet ouvert, la médiane de la refonte reste sous la médiane de l'ancienne **plus la
  marge**. La marge est la plus grande de : la dispersion de l'ancienne (plus grand moins plus
  petit relevé), 5 % de sa médiane, et un plancher (2 ms, 1 Mo, 0,2 image par seconde).
- **Tout fermé, zéro** : `images_repos_par_s` et `reveils_repos_par_s` valent 0, sans marge, quoi
  que fasse l'ancienne (C-125 : au repos, aucune image ; C-128 : rien ne réveille la logique).
- `volet_reste_ouvert` doit valoir 1 dans les deux versions : sinon, le comptage volet ouvert est à
  refaire.

Le programme écrit ce verdict dans la dernière colonne (« tenu » ou « DÉPASSÉ », avec la limite).
Un budget dépassé est un défaut : il se signale avec ses chiffres.

## Refaire la mesure

1. La branche de l'ancienne version, `mesure/sobriete-main`, doit être sur GitHub (une fois).
2. Envoyer la version à mesurer sur une branche `mesure/…` (par exemple
   `git push origin <branche>:mesure/sobriete-refonte`) : le workflow « Sobriété » part seul. Une
   fois ce workflow sur la branche par défaut, il se lance aussi à la main (onglet Actions, « Run
   workflow » : l'ancienne branche et le nombre d'essais se choisissent).
3. Lire dans le journal du passage l'étape « Le serveur » (la machine) et la fin de l'étape
   « Mesure » : chaque essai, puis le tableau des médianes avec le budget ; le recopier ci-dessus
   avec le lien du passage.

Après la bascule, l'ancienne version de référence devient la dernière version livrée : elle doit
porter le même programme de mesure (une branche `mesure/…` de plus, à donner au workflow).

Pas mesuré : le temps d'ouverture des Paramètres (le programme ne voit pas leur première image),
les images d'une fenêtre ouverte autre que le volet, et le temps de processeur au repos.
