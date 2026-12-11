# Le report de `main` dans la refonte

Ce que `main` a reçu depuis que les deux branches se sont séparées (d9d56da), et ce qu'il en
reste à faire entrer dans `refonte` avant la bascule. Décision de l'Atelier Master : tout est
reporté, par lots de comportements, avec leurs essais et leurs images de référence identiques.
Relevé fait sur `main` à **ba8187d** et `refonte` à **d8d2095**.

Les règles du report :

- le code repris **entre dans la structure de la refonte** (`ORGANIGRAMME.md`) : la décision au
  cœur, Windows dans les bords, le dessin sans Windows ; chaque état global est commenté
  `// ÉTAT GLOBAL : <pourquoi>` et ajouté à la liste de `ORGANIGRAMME.md` §7. Pas de fichier
  recopié au plus court ;
- seul le **journal commun** (`journal/`, `journal/coeur/`) est repris tel quel ;
- un **chemin public** de `main` garde le même chemin dans `refonte` (une façade dans `src/`), et
  chaque nom nouveau reçoit sa ligne dans `tests/compatibilite.rs` ;
- les **images de référence** neuves sont copiées de `main` au bit près. Celles que la refonte a
  refaites (bloc Transversal) ne sont jamais remplacées par celles de `main` ;
- les seuils tiennent : fonction de 80 lignes au plus, fichier de 600 visés (800 au plus).

## 1. Le compte

| | Commits |
|---|---|
| Déjà reportés | **6** |
| À reporter | **54** |
| Sans objet | **10** |
| **Total de `d9d56da..main`** | **70** |

Sur les 54 à reporter, 24 sont ceux du journal commun, repris d'un coup (lot 0).

**Où on en est** (compte du relevé, ci-dessus, mis à part) : **complet**. Les lots 0 à 8 sont
reportés (11 déc.), jusqu'à d59c147 (74 commits) ; ce que `main` reçoit ensuite s'ajoute à la fin
du § 2.

## 2. Chaque commit de `main`

Dans l'ordre de `main`. « Lot n » renvoie au § 3. Chaque « reporté » a été vérifié dans le code
de `refonte`, pas seulement dans son historique.

| N° | Commit | Ce qu'il fait | Comportements | État dans `refonte` |
|---|---|---|---|---|
| 1 | 6a05672 | `Cargo.lock` : pin-project-lite 0.2.19, versions retirées remplacées | — | reporté par e78c036 |
| 2 | 169bb31 | Volet d'un PC qui ne voit pas ses écrans | C-118 à C-124 | reporté (lots 1 et 3) ; la fin de C-124 : reportée (lot 4) |
| 3 | 4c654e7 | `.gitignore` : le dossier `.local/` n'est jamais suivi | — | reporté (lot 0) |
| 4 | 040f4e8 | Au repos, la fenêtre cachée ne dessine plus | C-125 | reporté par d6e7385 (son essai : 8b8b61a) |
| 5 | 4ff5e52 | Documents de C-125 : migration et état | C-125 | reporté par 703ee2b |
| 6 | a54606e | Compteur des images au repos, noté par cause | C-125 | reporté par d6e7385 |
| 7 | 1942c8d | README : le plancher 4ff5e52 pour les logiciels | — | reporté (lot 0) |
| 8 | acc0646 | Le compteur du repos ne compte plus les transitions | C-125 | reporté par 5b454f0 |
| 9 | 840d398 | `volet::memoire_egui` : la mémoire tenue par egui | C-125 | reporté par 6fe2ba3 |
| 10 | ed3544f | Plus aucun réveil de la logique au repos | C-126, C-127, C-128 | reporté (lot 2) |
| 11 | d0b2642 | Documents de C-126 à C-128, C-90 reformulé | C-90, C-126 à C-128 | reporté (lot 2) |
| 12 | a11419a | Les fonctions d'essai le disent ; compteur global justifié | C-128 | reporté (lot 2) |
| 13 | b329ebe | La fenêtre préparée est aussitôt cachée pour Windows | C-129 | reporté (lot 3) |
| 14 | 8040ebf | État de `main` ; anciennes entrées passées dans `HISTORIQUE.md` | — | sans objet, parce que `refonte` tient son propre état |
| 15 | ceda741 | État de `main` : fenêtre vue par PowerPeek, piste abandonnée | — | sans objet, parce qu'aucun code n'en est sorti |
| 16 | 8ceed3b | Une demande d'ouverture perdue laisse une trace | C-130 | reporté (lot 3) ; la part de la sonde : reportée (lot 2) |
| 17 | 8f529c3 | État de `main` : C-130 et la remarque du Master | C-130 | sans objet, parce que la remarque est au § 4 |
| 18 | 3d61373 | La fenêtre fermée est gardée cachée, puis reprise | C-131 | reporté (lot 4) |
| 19 | e157648 | Documents de C-131 : comportements, migration | C-131 | reporté (lot 4) |
| 20 | 3528e59 | État de `main` : C-131 intégré | — | sans objet, parce que `refonte` tient son propre état |
| 21 | 21e42b2 | Point ouvert : lecteur d'écran, après la bascule | — | reporté (lot 8 : le point ouvert, dans `ETAT.md`) |
| 22 | 9b13dd4 | Une fenêtre ouverte n'est plus redessinée par la sonde | C-132 | reporté (lot 2) |
| 23 | 46ed806 | État de `main` : C-132 intégré | — | sans objet, parce que `refonte` tient son propre état |
| 24 | df96578 | Autres fenêtres : plus d'interblocage pendant un dessin | C-133 | reporté (lot 4) |
| 25 | b7a1473 | Points de la relecture de C-133, sonde comprise | C-133 | reporté (lot 4) ; la part de la sonde : reportée (lot 2) |
| 26 | 1c1dee2 | État de `main` : C-133 intégré | — | sans objet, parce que `refonte` tient son propre état |
| 27 | 0e23ac2 | Une fenêtre rouverte pendant sa fermeture n'est plus perdue | C-134 | reporté (lot 5) |
| 28 | fd82a84 | Boucle relancée : les fenêtres ouvertes sont remontrées | C-135 | reporté (lot 5) |
| 29 | 82706c8 | Deux remplacements de suite gardent la fenêtre de Windows | C-134 | reporté (lot 5) |
| 30 | 9c870ba | La sonde n'écrit plus d'heure au journal | C-107 | reporté (lot 2) |
| 31 | 4fb4aa7 | État de `main` : C-134, C-135, remarque du Master | C-135 | sans objet, parce que la remarque est au § 4 |
| 32 | cd6c22b | Une fenêtre qui s'ouvre a toujours sa poignée | C-134 | reporté (lot 5) |
| 33 | 1042ff2 | Un contenu refusé est lâché hors du registre | C-134 | reporté (lot 5) |
| 34 | 6fbe470 | État de `main` : C-134 complété, journal, coller | — | sans objet, parce que `refonte` tient son propre état |
| 35 | 3995ba6 | Fenêtres toutes faites : depuis quand elles sont montrées | C-141 | reporté (lot 5) |
| 36 | 7e120ee | Seconde limite de C-141, écrite (document et commentaire) | C-141 | reporté (lot 5) |
| 37 | bf4e6dd | Journal commun : organigramme, version 1 | — | reporté (lot 0) |
| 38 | eb836ed | Journal commun : organigramme, version 2 | — | reporté (lot 0) |
| 39 | b8cc952 | Journal commun : organigramme, version 3 | — | reporté (lot 0) |
| 40 | af5008e | Journal : le cœur pur et ses essais | — | reporté (lot 0) |
| 41 | 2eee978 | Journal : organigramme version 4, carte, présentation | — | reporté (lot 0) |
| 42 | 0c2d0f3 | Journal : l'écrivain et le bord Windows, essais compris | — | reporté (lot 0) |
| 43 | fbf2357 | Journal : organigramme version 5, prise par un projet | — | reporté (lot 0) |
| 44 | 3e9e5e2 | La fenêtre « Signaler un problème » | C-136 à C-140 | reporté (lot 6) |
| 45 | 4d06840 | Huit images de référence de « Signaler un problème » | C-136, C-140 | reporté (lot 6) |
| 46 | b95360e | Documents et exemple de « Signaler un problème » | C-136 à C-140 | reporté (lot 6) |
| 47 | b725a73 | Journal : le cœur après la relecture de sécurité | — | reporté (lot 0) |
| 48 | 4cccd1c | Journal : écrivain et bord après la relecture | — | reporté (lot 0) |
| 49 | 8d542a2 | « Enregistrer… » propose d'abord les Téléchargements | C-138 | reporté (lot 6) |
| 50 | ff6bec5 | Journal : organigramme, version 6 | — | reporté (lot 0) |
| 51 | 90ea673 | Journal : deux essais (noms, rapport qui attend) | — | reporté (lot 0) |
| 52 | bd1f0d1 | Journal : une longue suite illisible ne ralentit plus | — | reporté (lot 0) |
| 53 | b7ed84c | Journal : les erreurs sur plusieurs lignes restent entières | — | reporté (lot 0) |
| 54 | 9255734 | Journal : le rapport masque les dates qui restaient | — | reporté (lot 0) |
| 55 | b349680 | Journal : sans les noms à cacher, il obéit | — | reporté (lot 0) |
| 56 | 0128ca8 | Journal : organigramme, version 7 | — | reporté (lot 0) |
| 57 | e602673 | Journal : les essais des dates en deux morceaux | — | reporté (lot 0) |
| 58 | 21ae02b | Journal : limites et conditions d'adoption, écrites | — | reporté (lot 0) |
| 59 | 15f8b6b | Mémoire d'egui dès la 2e image ; essais tous lancés | C-125 | reporté (lots 0 et 2) |
| 60 | 0d3933e | Essais du journal : des chemins que `mklink` comprend | — | reporté (lot 0) |
| 61 | bcca7f7 | Copier, couper, coller avec les autres logiciels | C-142 | reporté (lot 7) |
| 62 | 501dee2 | Essai des vraies fenêtres : copier, coller au clavier | C-142 | reporté (lot 7) |
| 63 | eb6170b | Documents de C-142 : sa limite, l'essai demandé | C-142 | reporté (lot 7) |
| 64 | e4c8818 | Journal : un plantage rattrapé ne perd rien | — | reporté (lot 0) |
| 65 | 3bbd026 | Journal : un plantage ne double pas un ordre | — | reporté (lot 0) |
| 66 | a31b680 | Journal : nom caché pendant un plantage, partout | — | reporté (lot 0) |
| 67 | e205d5d | Journal : un nom de six chiffres se cache | — | reporté (lot 0) |
| 68 | 4b65399 | État de `main` : plantage rattrapé intégré | — | sans objet, parce que `refonte` tient son propre état |
| 69 | d863555 | Journal : un numéro de série de six signes masqué | — | reporté (lot 0) |
| 70 | ba8187d | État de `main` : marque d'un numéro intégrée | — | sans objet, parce que `refonte` tient son propre état |

**Ce que `main` reçoit ensuite** s'ajoute ici et se reporte aussitôt, sans attendre la clôture
(décision de l'Atelier Master, 11 déc.). Pour le vérifier : `git log --reverse --oneline
ba8187d..main`.

| N° | Commit | Ce qu'il fait | Comportements | État dans `refonte` |
|---|---|---|---|---|
| 71 | 9c8a656 | Les 106 refus : raisons, `SAFETY`, états globaux, plafonds | — | sans objet, parce que `refonte` n'en a aucun ; un plafond de `main` n'y passe pas |
| 72 | 7a1c773 | État de `main` : les 106 refus réglés | — | sans objet, parce que `refonte` tient son propre état |
| 73 | 0271f2f | Journal commun : une attente ne s'arrête plus trop tôt après un plantage | — | reporté (lot 8) |
| 74 | d59c147 | État de `main` : cette attente | — | sans objet, parce que `refonte` tient son propre état |
| 75 | e44bc5c | Plantage : jamais un texte de l'utilisateur dans le journal | C-144 | reporté ; ici, aussi pour une fenêtre fautive qui se ferme (C-143) |
| 76 | 262ae1f | Journal : plus aucune DLL du réseau (le nom à cacher vient du registre du PC) | — | reporté tel quel |

## 3. Les lots, dans l'ordre

| Tour | Lots | Ce que chacun attend |
|---|---|---|
| 1 | 0, seul | rien |
| 2 | 1 et 2 ensemble | le lot 0 |
| 3 | 3, 4 et 6 ensemble | 3 et 4 : les lots 1 et 2 ; 6 : le lot 1 |
| 4 | 5 et 7 ensemble | 5 : le lot 4 ; 7 : les lots 3 et 6 |
| 5 | 8, seul | tous |

Un lot = une branche d'un sous-agent, partie de `refonte` ; trois à la fois au plus.

| Lot | Comportements | Taille estimée (lignes) |
|---|---|---|
| 0. Le socle et le journal | — | ≈ 9 900 copiées, ≈ 100 écrites |
| 1. Les écrans pas vus, le dessin | C-118 à C-122, C-124 (calcul) | ≈ 1 700 et 6 images |
| 2. La sonde et le thème au repos | C-90, C-107, C-126, C-127, C-128, C-132 | ≈ 1 700 |
| 3. Le volet : demandes et ouverture | C-123, C-125 (mesure), C-129, C-130 | ≈ 1 300 |
| 4. Les autres fenêtres, I | C-124 (branché), C-131, C-133 | ≈ 1 900 |
| 5. Les autres fenêtres, II | C-134, C-135, C-141 | ≈ 1 600 |
| 6. « Signaler un problème » | C-136 à C-140 | ≈ 2 000 et 8 images |
| 7. Le presse-papiers | C-142 | ≈ 1 500 |
| 8. La clôture | — | documents, `tests/compatibilite.rs` |

**Les fichiers que plusieurs lots touchent**, pour que les lots parallèles se fusionnent sans
peine : `src/lib.rs`, `src/bords.rs`, `src/bords/systeme.rs`, `src/dessin.rs` (une ligne de
module, à sa place alphabétique), `docs/COMPORTEMENTS.md` (chaque lot ajoute ses seules lignes)
et `tests/compatibilite.rs` (chaque lot ajoute un bloc à lui, sous un commentaire à son numéro).
`docs/ETAT.md`, `docs/MIGRATION.md`, `docs/CARTE.md`, `docs/ORGANIGRAMME.md` et le bilan de
`COMPORTEMENTS.md` ne sont écrits qu'au lot 8 (chaque lot rend la liste de ses états globaux) ;
`Cargo.toml` et `Cargo.lock`, qu'au lot 0, sauf le bloc d'essai du lot 7.

### Lot 0 — Le socle et le journal (seul, d'abord)

- **De `main`** : `journal/` (avec `journal/coeur/`, `journal/programme-d-essai/`, les essais et
  `LISEZ-MOI.md`) et `docs/ORGANIGRAMME-JOURNAL.md`, copiés tels quels, aux mêmes places.
  `interface-commune` ne dépend pas du journal, et le journal ne dépend pas d'elle.
- **`Cargo.toml`** : garder `members` de la refonte, `ic-coeur` et `resolver = "3"` ; ajouter
  `journal` et `journal/coeur`, `default-members`, `exclude = [".claude", ".local"]`,
  `[workspace.lints]`. Ajouter **d'un coup** les fonctions de la crate `windows` dont les lots 4,
  6 et 7 auront besoin : `Win32_System_Memory`, `Win32_System_ProcessStatus` (la refonte ne l'a
  que pour les essais), `Win32_UI_Shell_Common` ; pour les essais,
  `Win32_System_StationsAndDesktops`. Le bloc `[[test]] presse_papiers_station` attend le lot 7,
  avec son fichier : sans lui, Cargo refuse le manifeste.
- **`clippy.toml`** : `allow-indexing-slicing-in-tests` et `too-many-lines-threshold = 80`.
- **`.gitignore`** : `.local/`. **`README.md`** : le plancher 4ff5e52, le journal.
- **GitHub** : garder de la refonte `--workspace`, la tâche « cœur sous Linux » et
  `branches: [main, refonte]` ; ajouter `--no-fail-fast` (15f8b6b).
- **Pièges** : les règles `[workspace.lints]` de `main` ne s'appliquent qu'aux paquets du journal
  (`lints.workspace = true`) : ne pas les étendre ici à la bibliothèque (fait depuis, à l'étape du
  socle, 11 déc.). `--workspace` fait
  désormais passer le journal dans chaque vérification ; la tâche Linux reste sur `ic-coeur`.
- **Fini quand** : tous les essais passent, et
  `git diff main -- journal docs/ORGANIGRAMME-JOURNAL.md` est vide.

### Lot 1 — Les écrans pas vus, le dessin (avec 2)

| De `main` (169bb31) | Place dans `refonte` |
|---|---|
| `src/bandeau.rs`, `src/alerte.rs` et leurs essais | `src/dessin/bandeau.rs`, `src/dessin/alerte.rs` ; façades au même chemin |
| `src/theme.rs` (`Ton`, ses couleurs, son glyphe) | `ic_coeur::theme` (`theme/`) ; rien d'egui |
| `src/place.rs` (`loin_de`) | `ic_coeur::placement` |
| `haut_des_boutons` et les délais de l'alerte | cœur : calculs purs, l'instant par `Horodatage` |
| `src/pastilles.rs`, `pastilles/cases.rs` | `src/dessin/pastilles.rs`, `dessin/pastilles/cases.rs` (neuf) |
| `src/briques.rs`, `surface.rs`, `volet.rs` | `src/dessin/briques.rs`, `surface.rs`, `volet.rs` |
| `src/capture.rs` (`volet_alerte`) | `src/dessin/capture.rs` |
| `horloge::Logiciel::bandeau` | `src/dessin/traits.rs` |
| `icones::DEBRANCHE` | `ic_coeur::theme` (`theme/icones.rs` ; `TOUTES` passe à 26) |

- **Essais** : ceux de `bandeau`, d'`alerte` et des cases, `place::loin_de*`, `tests/couleurs.rs`,
  `tests/sans_fenetre.rs`. Dans `place/tests.rs`, `briques/essais.rs` et `pastilles/essais.rs` de
  `main`, presque tout est un déplacement : ne reprendre que les essais neufs.
- **Images** (6) : `bandeaux-{clair,sombre}`, `volet-alerte-{clair,sombre}`,
  `volet-ecrans-pas-vus-{clair,sombre}`. `tests/references/logiciel.rs` a changé des deux côtés :
  à fusionner à la main. Exemples `volet_pastilles`, `demo`, `couleurs`.
- **Pièges** : `dessin/pastilles.rs` a 703 lignes : les cases vont dans leur fichier. Le cœur a
  déjà un `theme::EtatCase { Allume, Veille, Debranche }` (interne au dessin) : **même nom** que le
  `pastilles::EtatCase { Normal, Debranche, PasVue }` public de `main` ; renommer celui du cœur.
  Échap et `prendre_alerte` sont dans `bords/fenetres/volet/` : **laissés au lot 3**.
- **API à garder** : `bandeau::{Bandeau, couleur_glyphe, dessiner}`, `Logiciel::bandeau`,
  `alerte::{Confirmation, DELAI_BOUTONS, MARGE_SOURIS, montrer, retirer, haut_des_boutons}`,
  `pastilles::{Badge, EtatCase}`, `Case::{etat, etat_montre}`, `Pastille::badge`,
  `Brique::ChoixIllustre { ton_sous_ligne, confirmer }`, `theme::Ton` (repris par
  `toutes_faites::Ton` et `briques::Ton`), `icones::DEBRANCHE`, `place::loin_de`,
  `capture::volet_alerte`.
- **Choix faits** : § 6, points 1 et 2.

### Lot 2 — La sonde et le thème au repos (avec 1)

| De `main` | Place dans `refonte` |
|---|---|
| `sonde.rs` : au repos, attendu, dit bloqué ou non (ed3544f, 8ceed3b, 9b13dd4) | la décision : `ic_coeur::gestes::sonde` ; les compteurs : `src/bords/sonde.rs`, `sonde/chien.rs` |
| `sonde.rs` : `attendre_le_fil`, `etat_du_fil_nomme`, `fil_attendu`, `signe_de_vie`, `traitement` | `src/bords/sonde.rs` |
| sonde sans heure (9c870ba) : `heure_du_jour`, `debut_utc`, `secondes_utc` disparaissent | `ic_coeur::gestes::sonde` et ses essais ; `bords/sonde.rs`, `sonde/chien.rs` |
| `src/signe.rs` (le message vide) | `src/bords/signe.rs` |
| `fenetres::inscrire_le_fil_des_fenetres`, `FIL_DES_FENETRES` | `src/bords/fenetres/`, appelé par `icone/fil.rs` à la place de son `inscrire` |
| `horloge.rs` : `au_repos` avant `GetMessageW` | `src/bords/icone/horloge.rs::boucle` |
| `apparence.rs` : l'écoute de Windows | `src/bords/systeme/apparence.rs` ; `est_un_message_du_theme` pur → `ic_coeur::theme` |
| `volet.rs` : `reveils_de_la_logique`, repos dit à la sonde | `src/bords/fenetres/volet/` |

- **Essais** : `tests/repos_sans_reveil.rs`, `tests/theme_sur_message.rs`,
  `tests/fenetre_ouverte_sans_image.rs`, `tests/comportements.rs` (C-90, 6 lignes), les essais de
  la sonde (leur décision, au cœur, à fausse horloge).
- **Pièges** : dans `main`, l'écoute du thème et `traitement()` sont posées **deux fois** (icône
  seule, zone) ; dans la refonte, l'icône seule est une zone : **une seule fois**, dans
  `icone/zone.rs::procedure`, sinon chaque message compte double. `apparence.rs` a été éclaté :
  l'écoute va dans les bords, jamais dans `dessin/apparence.rs`. `Apparence` reste sans `Drop`
  (des logiciels en copient les champs). L'inscription du fil reste lâchée à sa sortie, panique
  comprise (`_surveille`, dans `icone/fil.rs`) : le § 4 en dépend. `volet/app.rs::ui` est à 79
  lignes : le battement en tête passe par une fonction. La fiche de C-107 change (plus d'heure).
- **États globaux neufs à justifier** : `ECOUTES`, `CHANGEMENTS`, `DERNIER_LU`, `A_REVEILLER`,
  `PROCHAIN_ABONNEMENT`, `REVEILS_DE_LA_LOGIQUE`. Manquent déjà à la liste du §7 :
  `IMAGES_DESSINEES`, `AU_REPOS`, le compteur de la mémoire d'egui.
- **API à garder** : `sonde::{au_repos, fil_au_repos}`,
  `apparence::{ecouter_windows, EcouteDeWindows, message_de_windows, windows_ecoute}`,
  `apparence::est_un_message_du_theme`, `fenetres::inscrire_le_fil_des_fenetres`,
  `volet::reveils_de_la_logique`.

### Lot 3 — Le volet : les demandes et l'ouverture (après 1 et 2 ; avec 4 et 6)

- **D'abord, un commit de découpage seul** : `src/bords/fenetres/volet/fenetre.rs` (685 lignes)
  sous 600, par exemple en sortant `volet/repos.rs` et `volet/demandes.rs` ; et la fonction de 150
  lignes de `tests/repos_sans_dessin.rs` sous 80. C'est la condition du Master (`ETAT.md`, points
  ouverts), et c'est ce lot qui les allongerait.

| De `main` | Place dans `refonte` |
|---|---|
| C-123 : `Commande` et `Poste::ouvrir_volet` | `src/bords/poste.rs`, `icone/horloge.rs` |
| C-123 : `ouvrir_le_volet`, `Liens::{alerte_voulue, poser_alerte, prendre_alerte}` | `src/bords/fenetres/liens.rs` ; l'alerte montrée, retirée, et Échap : `volet/fenetre.rs` |
| C-129 : cachée pour Windows dès la préparation | `src/bords/fenetres/volet/` |
| C-130 : `NonLues`, `DejaMontree`, `deja_montree`, `phrase_*`, `DEMANDE_OUBLIEE` | `ic_coeur::gestes` (`demandes.rs`, neuf), l'instant par `Horodatage` ; façades dans `fenetres` |
| C-130 : `Demandes::send`, `Reception::attente` | `src/bords/fenetres/canal.rs` |

- **Essais** : `tests/volet_cache_au_repos.rs`, `tests/demande_pas_lue.rs`,
  `tests/volet_apres_parametres.rs`,
  `horloge::volet_ouvert_par_le_logiciel`, `fenetres::ouvrir_le_volet_par_le_logiciel`.
- **Pièges** : `tests/repos_sans_dessin.rs` de la refonte est plus complet que celui de `main` :
  on garde **celui de la refonte**. `NonLues` et `DejaMontree` lisent l'heure dans `main` : au
  cœur, l'instant est un paramètre. **Remarque du Master sur C-130 : § 4.**
- **API à garder** : `Poste::ouvrir_volet`, `Liens::{alerte_voulue, poser_alerte, prendre_alerte}`,
  `Reception::attente`, les `phrase_*`, et de `fenetres` : `ouvrir_le_volet`, `DEMANDE_OUBLIEE`,
  `NonLues`, `DejaMontree`, `deja_montree`, `nom_de`.

### Lot 4 — Les autres fenêtres, I (après 1 et 2 ; avec 3 et 6)

- **D'abord, un commit de découpage seul** : `src/bords/fenetres/autres.rs` (634 lignes) en
  `autres/fenetre.rs`, `autres/registre.rs` (`Marques`, `Ouverte`, `Registre`) et
  `autres/garage.rs` (`garer`, `reprendre`, `garder`, `montrer_vide`).

| De `main` | Place dans `refonte` |
|---|---|
| C-131, C-133 : `autres_fenetres.rs` (2 575 lignes, essais compris) | `src/bords/fenetres/autres/`, les essais en un fichier par sujet |
| C-124 : `Ouverture::loin_de` | `src/bords/fenetres/autres/ouverture.rs`, sur le calcul du lot 1 |
| C-131 : quoi garder, quoi reprendre (même clé, même forme, 4 au plus) | la décision au cœur, si elle se sépare sans peine ; sinon `autres/garage.rs` |
| `systeme::{Ressources, ressources}` | `src/bords/systeme/` (fichier neuf) |

- **Essais** : `tests/fuite/mod.rs`, `tests/fuite_autres_fenetres.rs`,
  `tests/fuite_autres_fenetres_endurance.rs` (ignoré par défaut : 1 min 30), essais d'`autres`.
- **Pièges** : dans `main`, `montrer` et `Fenetre::image` dépassent 80 lignes : à couper.
  `reveiller` copie le contexte egui **avant** de l'appeler (sinon l'interblocage de C-133
  revient), puis appelle `attendre_le_fil`. Tout verrou passe par `bords::verrou`. Un commentaire
  faux de `main`, à ne pas reprendre : l'étape 3 de `tests/fuite_autres_fenetres.rs` dit « avec le
  focus », le code prend `hors_barre_des_taches`. `PRISES` est un état global : à justifier.
- **API à garder** : `autres_fenetres::{GARAGE_MAX, AutresFenetres::gardees}`,
  `Ouverture::{meme_forme, loin_de}`, `systeme::{Ressources, ressources}`.

### Lot 5 — Les autres fenêtres, II (après 4 ; avec 7)

| De `main` | Place dans `refonte` |
|---|---|
| C-134 : `Suite`, `Jeton`, `partantes`, `raccorder`, `inscrire`, `ajouter`, `retirer` | `src/bords/fenetres/autres/registre.rs` ; l'enchaînement, au cœur s'il se sépare |
| C-134, C-141 : `Poignee` | `src/bords/fenetres/toutes_faites.rs` |
| C-135 : `suivre_la_boucle` | `src/bords/fenetres/autres/` (fichier à lui) |
| C-135 : `oublier_le_logo`, le numéro d'image | `src/dessin/parametres.rs`, `src/bords/fenetres/parametres.rs` |
| C-141 : `ALEcran` | `src/bords/fenetres/autres/registre.rs` |

- **Essais** : `tests/boucle_relancee.rs` ; les essais `autres_fenetres::*` et `toutes_faites::*`
  de C-134, C-135 et C-141.
- **Pièges** : `Suite` existe déjà dans la refonte (`fenetres::Suite`, la suite d'une demande) :
  autre nom pour celle du registre. Un contenu refusé se lâche **hors** du verrou (1042ff2).
  **Remarque du Master sur C-135 : § 4.**
- **API à garder** : `toutes_faites::Poignee::montree_depuis`.

### Lot 6 — « Signaler un problème » (après 1 ; avec 3 et 4)

| De `main` | Place dans `refonte` |
|---|---|
| `src/signaler/page.rs` | `src/dessin/signaler.rs` |
| `src/signaler.rs` (fenêtre, fil du rapport), `signaler/sortie.rs` | `src/bords/fenetres/signaler.rs`, `signaler/sortie.rs` ; façade `src/signaler.rs` |
| `src/systeme/enregistrer_sous.rs`, `systeme/presse_papiers.rs` | `src/bords/systeme/`, mêmes noms |
| 4 000 caractères, nom proposé, octets UTF-8 avec BOM | cœur : calculs purs |
| `src/textes.rs` (+ 19 champs, français et anglais) | `ic_coeur::textes` (`textes.rs`, `textes/catalogue.rs`) |
| `examples/demo.rs` | même place, après les changements du lot 1 |

- **Essais** : `signaler/essais.rs` (885 lignes : à répartir entre le cœur, le dessin et les
  bords), les essais des textes. **Images** (8) : `signaler-*`.
- **Pièges** : `catch_unwind` et le fil du rapport restent dans les bords ; `page.rs` ne doit
  appeler ni Windows ni eframe (`tests/etages.rs`). La page prend la couleur dans
  `dessin::couleur`, pas dans `apparence`.
- **API à garder** : `signaler::{ouvrir, CLE, TAILLE, TAILLE_MIN, Preparer}`, ce que `signaler`
  reprend de sa page (`BoutonSignaler`, `DESCRIPTION_MAX`, `Ecran`, `EtatSignaler`, `Geste`,
  `dessiner`), les `Textes::signaler_*`.

### Lot 7 — Le presse-papiers (après 3 et 6 ; avec 5)

| De `main` | Place dans `refonte` |
|---|---|
| `src/presse_papiers.rs` et ses essais | `src/bords/presse_papiers.rs` ; la traduction des touches, au cœur si elle se sépare |
| `src/systeme/presse_papiers.rs` (lire, copier) | `src/bords/systeme/presse_papiers.rs` (venu du lot 6) |
| branchement : `volet::veiller`, `parametres/fenetre.rs`, `signaler/sortie.rs` | `src/bords/fenetres/volet.rs`, `fenetres/parametres.rs`, `fenetres/signaler/sortie.rs` |
| GitHub : `ESSAI_PRESSE_PAPIERS=oui cargo test --test presse_papiers_station` | `verifications.yml` ; `[[test]]`, `harness = false`, dans `Cargo.toml` |

- **Essais** : `presse_papiers/essais.rs` ; `tests/presse_papiers_station.rs` et les ajouts à
  `tests/entrees_fabriquees.rs`, **sur GitHub seulement** (`ESSAI_PRESSE_PAPIERS=oui`,
  `ESSAI_SENDINPUT=oui`) : jamais sur le PC. Sans la variable, ils ne font rien.
- **Pièges** : `presse_papiers.rs` touche eframe et un fil : jamais dans le dessin. La copie de
  « Signaler » (C-137, ses trois marques) ne doit pas passer par la copie ordinaire.
  `fenetres/parametres.rs` est aussi touché par le lot 5 (une ligne chacun).
- **API à garder** : `presse_papiers::{laisser_les_raccourcis, brancher}`.

### Lot 8 — La clôture (seul, à la fin)

- Les commits de `main` arrivés entre-temps, ajoutés au § 2 et reportés.
- `docs/COMPORTEMENTS.md` : les 143 lignes, noms d'essais de la refonte, bilan refait ;
  `docs/MIGRATION.md` (les fiches de `main` depuis « Un PC qui ne voit pas ses écrans »),
  `docs/CARTE.md`, `docs/ORGANIGRAMME.md` §7, le point ouvert du lecteur d'écran (21e42b2).
- `tests/compatibilite.rs` relu contre l'API publique de `main`, nom par nom.
- `PLAN-REFONTE.md` §6, condition 1, réécrite (§ 5). **Condition 2 à refaire** : les trois
  logiciels n'ont été essayés qu'avant ces lots.

**Essais à vraies fenêtres.** Ceux dont les fenêtres restent voilées ou hors de l'écran
(`repos_sans_reveil`, `volet_cache_au_repos`, `fenetre_ouverte_sans_image`,
`volet_apres_parametres`, `fuite_*`, `boucle_relancee`) tournent sur le PC comme dans `main`.
Seuls `entrees_fabriquees` et `presse_papiers_station` sont réservés à GitHub.

## 4. Les deux remarques du Master

### C-130 : ne pas attendre le fil quand l'envoi échoue (lot 3)

- **Le défaut, dans `main`** : `Demandes::send` (`src/fenetres.rs`) appelle toujours
  `sonde::attendre_le_fil(FIL_DES_FENETRES)`. Si le récepteur n'existe plus, la sonde attend d'un
  fil au repos une lecture qui ne viendra pas, et le dit « ne répond plus » à tort, s'il est encore
  inscrit. Cela vaut pour un logiciel qui tient sa propre boucle et garde l'inscription plus
  longtemps que le récepteur.
- **Dans la refonte** : `src/bords/fenetres/canal.rs`, `Demandes::send` : `attendre_le_fil`
  **seulement si `r.is_ok()`**. Le fil de la bibliothèque se désinscrit déjà à sa sortie
  (`icone/fil.rs`, `_surveille`, panique comprise) : à garder, un essai à l'appui.
- **Essai** : un récepteur lâché, le fil encore inscrit et au repos ; l'envoi rend une erreur, et
  la sonde ne dit jamais ce fil bloqué.

### C-135 : fermer la fenêtre qui fait perdre la boucle deux fois de suite (lot 5)

- **Le défaut, dans `main`** : une fenêtre dont le dessin panique à chaque fois revient montrée et
  prend le focus, jusqu'à la limite des pertes en rafale, puis à chaque clic.
- **Où la marquer** : `src/bords/fenetres/autres.rs`, `image_ou_essai`, la branche
  `Err(p) if dessinee.get()` : noter dans les `Marques` de la fenêtre qu'elle vient de faire perdre
  la boucle, juste avant `resume_unwind`. La panique suit toujours son cours (C-62).
- **Où décider** : `ic_coeur::gestes::secours`, à côté de `Pertes` : une fonction pure qui reçoit
  les pertes d'une fenêtre et dit « recréer » ou « fermer ».
- **Où appliquer** : `suivre_la_boucle`, qui recrée les fenêtres à la relance : à la seconde perte,
  la fenêtre est retirée au lieu d'être remontrée, et `sonde::noter` l'écrit au journal, avec son
  titre. Si `fermee` ou `peut_fermer` du contenu est appelée là, sous `catch_unwind` : c'est le
  contenu qui vient de paniquer, une seconde panique emporterait la relance.
- **Essai** : dans `tests/boucle_relancee.rs`, un contenu qui panique à chaque dessin : remontré
  une fois, fermé à la seconde perte, une ligne au journal, les autres fenêtres intactes.
- **« De suite », à fixer** : § 6, point 3. La remarque devient une ligne de plus, **C-143**.

## 5. La condition 1 de la bascule

`PLAN-REFONTE.md` §6 parle des « 116 lignes » : c'était le compte du jour où il a été écrit.

| | Lignes | Automatiques | GitHub | À la main |
|---|---|---|---|---|
| Le plan | 116 | 110 | 4 | 2 |
| `refonte` aujourd'hui (C-01 à C-117, C-125) | 118 | 112 | 4 | 2 |
| `main` aujourd'hui (C-01 à C-142, sans trou) | 142 | 136 | 4 | 2 |
| **Le report complet** | **142** | **136** | **4** | **2** |
| Avec la remarque C-135 comptée (C-143) | 143 | 137 | 4 | 2 |
| Avec la correction du plantage (C-144, 11 déc.) | 144 | 138 | 4 | 2 |

- **24 lignes** entrent : C-118 à C-124 et C-126 à C-142. Les 4 de GitHub restent C-53 à C-56, les
  2 à la main C-06 et C-84. Trois lignes changent de texte : C-90, C-107, C-115. (Le bilan écrit
  dans le `COMPORTEMENTS.md` de `main` est périmé : il en compte 134.)
- **Images de référence : 50** (36 de la refonte, 14 neuves de `main`). Parmi les 34 communes, 12
  diffèrent, refaites et annoncées par la refonte : celles de la refonte restent.
- **Huit des 24 lignes portent en plus, dans `main`, une vérification à la main jamais faite**
  (C-123, C-126, C-127, C-130, C-131, C-132, C-137, C-138) : elles comptent comme automatiques,
  puisqu'un essai les garde ; l'audit de la bascule doit le savoir.

La condition 1 se lit donc : **les 142 lignes de `COMPORTEMENTS.md` (144 avec C-143 et C-144), les
50 images, et `tests/compatibilite.rs` étendu à l'API de `main`**.

## 6. Tranché par l'Atelier (11 déc.)

Les quatre choix proposés ci-dessous sont retenus.

1. **`Case::debranche`** (lot 1) : `IDEAL.md` de `main` voulait ne garder que `etat` à la refonte,
   mais C-120 promet que l'ancien champ vaut toujours. Proposé : **le garder jusqu'après la
   bascule** (même API, aucun logiciel à changer), puis le retirer.
2. **L'alerte du volet** (lot 1) : dans `main`, elle vit dans la mémoire d'egui ; l'idéal la veut
   dans l'état de la fenêtre du volet. Mais `alerte::montrer(ctx, cle)` et `retirer(ctx)`, publics,
   prennent le contexte egui. Proposé : **comme `main`**, l'écart noté à l'organigramme, §7.
3. **« Deux fois de suite »** (C-135, lot 5) : le compte d'une fenêtre fautive ne peut pas retomber
   à sa première image réussie (elle peut dessiner bien, puis paniquer plus loin). Proposé : il
   retombe quand une autre cause fait perdre la boucle, quand la fenêtre est rouverte, ou après
   60 s sans perte.
4. **Les champs ajoutés à `ChoixIllustre`, `Case` et `Pastille`** (lot 1) empêchent de compiler un
   logiciel qui les construit champ par champ : déjà vrai et déjà annoncé dans `main`
   (`MIGRATION.md`) ; la condition 2 se refait donc sur les logiciels à jour.

## 7. Les noms rendus internes (11 déc.)

Le relevé de `PLAN-REFONTE.md` §4, ligne 1, refait sur l'API d'aujourd'hui et sur le `main` des
trois logiciels, recompilés contre elle. **305 chemins publics de moins : de 1 617 à 1 312**
(types, champs, variantes, méthodes, fonctions, constantes ; un nom repris à deux chemins y
compte deux fois). Un type cité emporte ses champs, ses variantes et ses méthodes. Deux noms de
`sonde`, `retenir_les_paniques` et `lieu_de_la_derniere_panique`, sont redevenus publics : KVMSoft
venait de les prendre.
`theme::HAUTEUR_LIGNE` a disparu (ligne 3).

| Module | Compte | Noms devenus internes ou retirés |
|---|---|---|
| la racine | 3 | `GenreEtat::icone_et_couleur`, `Identite::logo_rvba`, `Rgb::luminance` |
| `alerte` | 5 | `DELAI_BOUTONS`, `MARGE_SOURIS`, `haut_des_boutons`, `montrer`, `retirer` |
| `apparence` | 2 | `est_un_message_du_theme`, `Apparence::force` |
| `autres_fenetres` | 12 | `APRES_DESTRUCTION`, `CREATIONS_MAX`, `DESTRUCTION_MAX`, `affichage_change`, `attente_apres_destruction`, `id_de`, `AutresFenetres::{ouvrir_boite, prochaine_image, reveiller, reveiller_dans}`, `Ouverture::{constructeur, meme_forme}` |
| `bandeau` | 1 | `couleur_glyphe` |
| `briques` | 4 | `largeur`, `Ton::{couleur, fond_bandeau, glyphe}` |
| `clics` | 2 | `evenement`, `Evenement::nom` |
| `dessin` | 7 | `ETAT_ICONE`, `entete_section`, `etat_long`, `largeur_interrupteur_ecrit`, `largeur_ligne`, `ligne`, `ligne_menu_grasse` |
| `fenetres` | 71 | `ANTI_REBOND`, `Appuis`, `Clic`, `DejaMontree`, `GARDE`, `GARDE_MAX`, `Garde`, `GardeDuFil`, `LENTE`, `Mesure`, `NonLues`, `Ouvreur`, `Pertes`, `RAFALE`, `RECREATIONS_EN_RAFALE`, `Reveil`, `Suite`, `boucle_des_fenetres`, `cause_de_panique`, `decider_le_clic`, `deja_montree`, `est_dehors`, `fermer_sur_appui`, `nom_de`, `ouvrir_le_volet`, `phrase_deja_montree`, `phrase_demande_oubliee`, `phrase_lue_en_retard`, `phrase_ouverture_annulee`, `phrase_pas_lues_a_la_sortie`, `suite`, `Liens::{alerte_voulue, fenetre, ferme_a, quitter, juste_fermee, mettre_devant, poser_alerte, poser_en_cours, prendre_alerte, prendre_en_cours}`, `Reception::{lecteur, racine, recevoir}` |
| `horloge` | 6 | `ARGUMENTS_MAX`, `ARGUMENTS_OCTETS_MAX`, `ATTENTE_FERMETURE`, `DELAI_ICONE`, `Recepteur`, `RecepteurArguments` |
| `icones` | 22 | `ACCUEIL`, `ANNULER`, `A_PROPOS`, `CLAVIER`, `COCHE`, `DEBRANCHE`, `DEMARRAGE`, `DOSSIER`, `FERMER`, `INSTALLER`, `JOURNAL`, `LANGUE`, `LICENCE`, `LUNE`, `MISE_A_JOUR`, `NOTIFICATIONS`, `OUVRIR`, `PROBLEME`, `QUITTER`, `RECHERCHER`, `RETABLIR`, `RETOUR` |
| `menu` | 3 | `ACTIONS_PROPRES_MAX`, `LIGNES_EN_PLUS_MAX`, `Ligne::en_gras` |
| `menu_choix` | 3 | `ECART_ANCRE`, `LIGNE_DOUBLE`, `MARGE_FENETRE` |
| `mesures` | 38 | `ESPACE_COMMUNES`, `ILLUSTRE_BARRE`, `ILLUSTRE_CASE_ECART`, `ILLUSTRE_CASE_H`, `ILLUSTRE_CASE_L`, `ILLUSTRE_LARGEUR`, `ILLUSTRE_LIGNE`, `LIGNE_ARRONDI`, `LIGNE_ECART`, `LIGNE_ICONE`, `LIGNE_ICONE_X`, `LIGNE_MARGE_DROITE`, `LIGNE_TEXTE_X`, `MENU_LARGEUR`, `MENU_MARGE`, `NAVIGATION_DROITE`, `NAVIGATION_LARGEUR_MAX`, `NAVIGATION_LARGEUR_MIN`, `NAVIGATION_LIGNE`, `NAVIGATION_MARGES`, `NAVIGATION_TEXTE_X`, `RAYON_ALERTE`, `SEPARATEUR`, `TAILLE_LOGO`, `TAILLE_NOM`, `VOLET_BARRE`, `VOLET_ECART`, `VOLET_ENTETE_DROITE`, `VOLET_ENTETE_ECART`, `VOLET_LARGEUR`, `VOLET_LIGNE`, `VOLET_MARGE`, `VOLET_MARGE_ETAT`, `VOLET_RACCOURCI`, `VOLET_ROUE`, `VOLET_SECTION`, `VOLET_SEGMENTS`, `VOLET_SOUS_LIGNE` |
| `nuancier` | 3 | `dessiner_pastille`, `grille`, `pastille` |
| `parametres` | 25 | `ESPACE_COMMUNES`, `LIGNE_NAVIGATION`, `TAILLE`, `TAILLE_LOGO`, `TAILLE_MIN`, `TAILLE_NOM`, `fenetre::fenetre_parametres`, `modele::Page`, `modele::Valeur`, `modele::simplifier`, `Parametres::{brouillon_a_confirmer, changer_groupe, changer_groupe_a_confirmer, conserver, tic}`, `modele::Retour::envois` |
| `pastilles` | 6 | `dessiner_choix`, `dessiner_pastilles`, `largeur_choix`, `largeur_pastilles`, `texte_x`, `titre_section` |
| `place` | 21 | `Cote`, `ECART_VOLET`, `RETENIR_APRES`, `Retenue`, `SuiviDePlace`, `cote_de_la_barre`, `garder_visible`, `placer`, `placer_au_point`, `placer_contre_l_icone`, `PlacementVolet::{ecart_px, hauteur_max_points, placer}` |
| `polices` | 1 | `titre` |
| `seuils` | 2 | `deplacer`, `texte_sur` |
| `sonde` | 8 | `Creation`, `Fil`, `SEUIL_DE_CREATION`, `Surveillance`, `creation`, `est_une_veille` |
| `surface` | 4 | `couleur_etat`, `dessiner_menu`, `dessiner_volet`, `largeur` |
| `systeme` | 15 | `Reveil`, `bouton_enfonce`, `cacher`, `centree`, `habiller`, `marquer_reduite`, `montrer_sans_activer`, `premier_plan`, `sans_cadre`, `sans_focus`, `taille_fenetre`, `transparente` |
| `theme` | 15 | `FERMETURE_FONDU_MS`, `HAUTEUR_LIGNE`, `Image`, `OUVERTURE_FONDU_MS`, `OUVERTURE_OPACITE_DE_DEPART`, `contraste`, `fermeture`, `ouverture`, `ralenti_a_l_arrivee`, `Rgb::luminance`, `Ton::{couleur, fond_bandeau, glyphe}` |
| `toutes_faites` | 14 | `HAUTEUR_MAX`, `LARGEUR_SIMPLE`, `barre_avancement`, `mots`, `EtatLecture::{mot_vu, zone_vue}`, `EtatSimple::{hauteur, abandonner, champ, choix, confirmation}`, `Ton::{couleur, fond_bandeau, glyphe}` |
| `volet` | 4 | `IMAGE_DE_FONDU`, `PAS_DE_VEILLE`, `faire`, `fleches_en_tab` |
| `zone` | 8 | `ICONES_MAX`, `INFOBULLE_MAX`, `raccourcir`, `texte_menu`, `FenetresCommunes::{demandes, ouvrir_le_logiciel}`, `Message::de`, `Zone::guid` |

Dans le cœur (`ic-coeur`), de 1 040 à 983 : un nom n'y est public que si la bibliothèque le prend.
Les méthodes du cœur qui se voyaient à travers les façades y sont des fonctions libres.
