# Passer chaque logiciel à l'interface commune

Pour chaque projet : ajouter la dépendance (voir le README), écrire le trait `Logiciel`, retirer
le code devenu commun, garder ses tests propres, puis faire essayer au propriétaire. Une session
de travail par projet, sur sa branche.

## Passer à la refonte, et en revenir (la bascule, pour tous)

Le dernier commit de l'ancienne bibliothèque est **8a7287d85a311d583de86d1ce3de23021e46d82d**. Le
numéro de version reste 0.1.0 : dans `Cargo.toml`, seul `rev` change.

Essayé le 15 déc. sur une copie jetable du `main` de chacun, contre c7f98f9 : avec les seuls
changements ci-dessous, `cargo clippy --workspace --all-targets -- -D warnings` passe chez les
trois. Leurs essais à eux n'y ont pas été lancés : chacun les lance sur sa branche.

| Logiciel | `rev` avant | À changer, en plus de `rev` |
|---|---|---|
| Vocalis (`interface/`) | 262ae1f | `Reglages` → `ReglagesDuJournal` dans `src/journal.rs` et `src/journal/essais.rs` |
| KVMSoft (`crates/kvmsoft/`) | 262ae1f | `Reglages` → `ReglagesDuJournal` dans `src/journal.rs`, `src/journal/essais.rs` et `src/journal/essais/rapport.rs` ; dans `src/interface/logiciel/tests/`, retirer la ligne 33 de `pages.rs` (`PAGES_POUR_RECHERCHE`) et écrire 2 à la ligne 15 de `signaler.rs` (`LIGNES_EN_PLUS_MAX`) |
| PowerPeek (`crates/powerpeek/`) | 8a7287d | `Reglages` → `ReglagesDuJournal` dans `src/journal.rs` et `src/journal_tests.rs` |

Chacun, sur une branche à lui (l'ordre Vocalis, KVMSoft, PowerPeek n'est plus demandé) :
1. changer `rev` partout où il est écrit (`interface-commune` et `journal-commun` ensemble, jamais
   l'un sans l'autre), puis les lignes du tableau ;
2. lancer ses propres essais (PowerPeek : ses images de référence aussi ; « Rechercher un
   paramètre » est maintenant toujours montré, `PLAN-REFONTE.md` §5, R3) ;
3. revenir une fois à l'ancien `rev`, compiler, relire les fichiers écrits par la nouvelle version
   (`PLAN-REFONTE.md` §6, condition 4), puis repasser au nouveau.

**Ce qui se voit**, sans rien changer au code :
- « Rechercher un paramètre » toujours montré ; le titre centré d'une carte sans explication ; la
  carte « Journal » effaçable qui grandit (`PLAN-REFONTE.md` §5, R3 à R5) ;
- le logo des Paramètres, qui disparaissait quand leur fenêtre était dessinée dans un nouveau
  contexte egui, revient (c1d6d3e) : des images de référence peuvent changer ;
- **le journal cache plus de choses, donc des lignes ordinaires perdent leur fin.** Un mot qui
  annonce un numéro cache tout ce qui le suit (`docs/SECURITE.md`, « Un mot annonceur cache tout son
  champ »). Le cas le plus courant : « n° 2 », trois mots au plus, puis `:`, `=` ou `#`
  (« écran n° 2 du bureau : allumé »). « série » et « serial » annoncent toujours ; « sans-numero »,
  suivi d'un de ces signes, annonce aussi. La règle ne s'assouplit pas : chaque logiciel relit ses
  lignes et change ses mots (« l'écran 2 »), et ses essais qui lisent le journal avec.
  Depuis la correction d'A12i, les règles repèrent toutes sur le texte d'origine (`docs/ORGANIGRAMME-JOURNAL.md`,
  « Nettoyage »). Ce qui change dans les lignes : le signe collé devant un chemin relatif part avec lui (`'a\b\c` devient `<chemin>`) ; le numéro annoncé
  derrière un chemin a sa marque (`D:\x.txt, série : …` devient `D:\… : #numéro-…`) ; la phrase
  derrière un chemin sans lecteur ou `\\serveur\partage` part si elle contient un autre `\` ; un mot
  qui annonce cache son champ même quand une adresse s'y trouve (`clé absente, adresse …`). Se
  cachent aussi `..\\x`, `a\b/c` et `50%\a\b`, lisibles avant. Depuis le 27 déc., se cachent aussi les
  chemins d'Unix sous `/run`, `/tmp`, `/srv`, `/opt`, `/var` et `/private`, et ceux de toutes les racines
  derrière un signe (`'/mnt/x`), quels que soient les signes de leurs noms (`/tmp/[x]/y`, `/home/<_x>`,
  `/media/x/Disque "y"/z`), et les noms de disques, d'appareils et de réseaux (`/dev/disk`, `/dev/mapper`,
  `/etc/NetworkManager`…) : un essai qui lisait un tel chemin dans le journal change. L'erreur
  derrière ` : ` se lit : l'écrire derrière chaque chemin, sinon la phrase part avec lui. Elle part
  quand même si le chemin d'Unix contient « Clé », « key » ou « Série » et devient `<chemin>`
  (`/media/x/Clé : disque plein`), ou s'il a aussi un blanc (`/home/<nom>/Mon Dossier/Clé : …`). Le reste de
  `/dev` et de `/etc`, `/proc`, `/sys` et `/usr` se lisent aussi (`journal/LISEZ-MOI.md`, « Ce que le nettoyage ne
  voit pas »).

**En revenir** : remettre l'ancien `rev` et défaire les lignes du tableau (annuler le commit du
logiciel suffit). Aucun fichier du logiciel n'est à reconvertir.

## Ce qui change depuis la version 0.1.0 (pour tous)

- **Le trait `Logiciel` est coupé en deux.** `Reglages` porte tout ce que demandent les
  Paramètres (`identite`, `textes`, `action`, `rechercher_mise_a_jour`, `accueil`, `pages`,
  `dessiner_page`, `dessiner_general`, `alerte`, `communs`, `changer`, `place_parametres`,
  `retenir_place`) ; `Logiciel: Reglages` ajoute l'icône, le volet et le petit menu (`etat`,
  `dessiner_rapides`, `largeur_rapides`, `actions_menu`, `lignes_en_plus`, `quitter`,
  `noter` ; `dessiner_rapides` et `largeur_rapides` disparaissent à la refonte, voir plus bas). À faire : déplacer ces méthodes dans un `impl Reglages for …`. Un logiciel qui ne
  veut que les Paramètres n'écrit que `Reglages`.
- **`Identite::glyphe` disparaît**, remplacé par `logo: Option<FaireLogo>` : le vrai logo,
  en RVBA, à la taille demandée (l'en-tête des Paramètres le montre en 32 points, la page À
  propos et la fenêtre simple aussi). `None` : l'icône du logiciel sert de logo.
- **Français ou anglais.** Tous les mots écrits par la bibliothèque viennent de `Textes`
  (`textes::FRANCAIS`, `textes::ANGLAIS`) ; `Reglages::textes` rend ceux de la langue du
  logiciel (par défaut : le français), et peut changer en direct. Prennent désormais
  `&Textes` : `menu::lignes`, `menu::Action::ouvrir_le_journal`, `dessin::interrupteur_ecrit`,
  `modele::pages_communes`, `modele::page_accueil`, `modele::navigation`. Dans une page,
  `Contexte::textes`.
- **Une seule boucle, plusieurs fenêtres.** `Poste::fenetres()` rend les `AutresFenetres` du
  logiciel : `ouvrir(cle, Ouverture, contenu)` (le contenu écrit le trait
  `autres_fenetres::Contenu`), `fermer`, `devant`, `redessiner`, depuis n'importe quel fil.
  Les Paramètres s'ouvrent aussi dans cette boucle (plus de deuxième boucle, plus d'erreur
  « EventLoop can't be recreated »). `Liens::devant` disparaît ; `Liens::page_voulue` est
  partagé.
- **Plusieurs icônes, la boucle du logiciel** (`zone`, pour PowerPeek). Un logiciel qui
  garde sa boucle de messages crée `Zone::creer(nom, graine)` sur son fil : `poser(id,
  &Image, infobulle)` ajoute ou change une icône (GUID stable tiré de `graine`, du chemin du
  programme et de `id`), `retirer(id)`, `notifier(id, titre, texte, Niveau)` pose la
  notification sur cette icône, `rect(id)`. Après chaque `DispatchMessageW`, `evenements()`
  rend les gestes : l'icône, le `Message` (appui, relâche, double-clic, sélection, clavier,
  menu contextuel, clic sur la notification), le point du geste et la place de l'icône ;
  `Message::geste()` le passe à `clics::Clics`. L'Explorateur redémarré : les icônes sont
  remises seules. `menu_windows(point, &[LigneMenu])` : le menu gris de Windows de secours,
  avec cases cochées, lignes grisées et sous-menus. `horloge::Horloge` ne change pas.
- **Les Paramètres sans l'icône.** `parametres::fenetre::ouvrir` devient `ouvrir_seuls`
  (fenêtre principale de sa boucle) ; dans la boucle d'un logiciel qui a la sienne :
  `parametres::fenetre::ouvrir_dans_boucle(&autres, &reglages, &page_voulue, page)`, avec
  `autres.lier(Some(ctx))` une fois et `autres.montrer(ctx, &palette)` à chaque image de sa
  fenêtre principale ; ou `Parametres::dessiner(ui, &palette, &reglages)` dans sa propre
  fenêtre.
- **Fenêtres toutes faites** (`toutes_faites`) : `ouvrir_simple` (titre, nouveautés, état,
  barre d'avancement, champ, choix, boutons avec confirmation ; la hauteur suit le contenu)
  et `ouvrir_lecture` (texte lu, mot surligné et suivi, clic sur un mot). Elles se changent
  par leur poignée (`changer`, `fermer`) et rendent les clics par un rappel. Leurs fonctions
  de dessin servent aussi seules.
- **Nouveau, facultatif** : `Reglages::dessiner_general` (cartes propres dans Général) ;
  `Reglages::alerte` (point d'alerte dans la navigation ; par défaut sur Mise à jour quand une
  version est prête ; rendre `false` pour n'en avoir aucun) ; `Communs::dossier_fixe` (cache
  « Choisir… » ; un `Communs { … }` écrit en entier doit l'ajouter) ;
  `Poste::notifier_action` (un clic sur la notification rend une action au logiciel) ;
  `dessin::champ_raccourci` (saisie d'un raccourci clavier).
- **Nouveau dans les pages communes (point 7)**, tout facultatif :
  - cartes propres dans Mise à jour et À propos : `Reglages::dessiner_mise_a_jour`,
    `Reglages::dessiner_a_propos` ;
  - `Communs::demarrage_bloque` : « Démarrer avec Windows » grisé, la raison à la place de
    l'explication ;
  - `Communs::recherches` (interrupteur « Chercher les mises à jour », clé
    `cles::RECHERCHES`) et `Communs::dossier_automatique` (bouton « Automatique », action
    `cles::DOSSIER_AUTO`) ; les états `EtatMiseAJour::Coupee` et `Information(texte)` se
    montrent comme des informations (dossier introuvable, refusé…), pas comme des erreurs ;
  - `Reglages::retablir_explication` : la phrase de la confirmation de « Rétablir » ;
  - `Communs::fichier_licences` : bouton « Voir les licences » (action `cles::LICENCES`) ;
    les crédits passent à la ligne ;
  - `Contexte::changer_groupe` : plusieurs réglages changés d'un geste, une seule bulle
    « Annuler » qui les remet tous (`Annulation::annuler` rend maintenant une liste) ;
  - `Simple::version_prete` : la fenêtre « <Logiciel> x.y.z est prête » (« Plus tard »,
    « Installer maintenant ») à ouvrir avec `ouvrir_simple` ;
  - déjà dans la bibliothèque : l'anti-rebond du clic sur l'icône (`fenetres::ANTI_REBOND`,
    400 ms), le menu de secours sans OpenGL, le journal des temps d'ouverture (première
    ouverture et ouverture lente, au-delà de 150 ms), « Ouvrir le journal » dans le petit
    menu par défaut.
  Un `Communs { … }` écrit en entier doit ajouter les nouveaux champs (ou finir par
  `..Default::default()`).
- **Même volet et même petit menu pour tous** (point 6). Le volet se décrit par des briques
  (`Logiciel::briques`, module `briques`) que la bibliothèque dessine : interrupteur, choix
  coché avec raccourci à droite, choix segmenté, appareil (icône, nom, %, barre, sous-ligne),
  titre de section, liste de raccourcis, action. Un interrupteur ou un choix segmenté appelle
  `Reglages::changer` sans fermer le volet ; les autres rendent leur clé à
  `Reglages::action`. `dessiner_rapides` ne servait qu'au passage : il disparaît à la refonte
  (bloc F, voir plus bas).
- **Les mesures, écrites une fois** dans `mesures` : petit menu comme Windows 11 (lignes de
  32, écart de 2, marge de 4, séparateur de 9, icône 16 centrée à 20, texte à 42) ; volet
  (briques de 36, choix segmenté de 32, écart de 2, section de 28, raccourci de 24, marges 6
  et 14) ; Paramètres (celles de PowerPeek). Les lignes du petit menu passent de 36 + 8 à
  32 + 2 : plus serrées, comme KVMSoft et PowerPeek.
 : `Horloge::recevoir_messages(f)`
  reçoit les messages de la fenêtre cachée qui ne sont pas à la bibliothèque (`WM_HOTKEY`, ses
  messages internes, ses minuteries…) et voit la fin de session ; `Poste::sur_le_fil_principal(f)`
  fait du code sur le fil de cette fenêtre (`RegisterHotKey` sur l'adresse reçue). Plus besoin
  d'une boucle de messages à soi.
- **Notifications à trois niveaux** : `Poste::notifier_avec(texte, Niveau, AuClic)`
  (information, avertissement, erreur). **Icône selon l'état** : `Logiciel::icone_etat`, au
  plus un changement par seconde.
- **Fenêtre vide au démarrage corrigée** : chaque fenêtre préparée d'avance (volet et petit
  menu, Paramètres, autres fenêtres) reste voilée (`DWMWA_CLOAK`) jusqu'à son ouverture pour de
  bon ; eframe 0.37 la montrait d'office à sa première image. Vocalis peut retirer son
  contournement `voile_volet.rs`.
- **Fenêtres flottantes** (Vocalis : carte de réponse, pastille, panneau de traduction) :
  `Ouverture::sans_focus` pose `WS_EX_NOACTIVATE` (et `WS_EX_TOOLWINDOW` sans barre des tâches) et
  montre la fenêtre par `SW_SHOWNOACTIVATE` (`systeme::sans_focus`, `systeme::montrer_sans_activer`) :
  elle ne prend jamais le clavier. `Contenu::prete` (vrai par défaut) garde la fenêtre cachée tant
  que le contenu n'est pas prêt (taille connue, place attendue) ; `Ouverture::pose_par_le_contenu`
  : la bibliothèque ne centre pas la fenêtre, le contenu la pose lui-même (près d'une zone).
  `AutresFenetres::ouvrir`, `fermer` et `redessiner`, appelés depuis un autre fil quand la boucle
  est au repos (volet caché), réveillent maintenant la fenêtre principale (`systeme::reveiller`) :
  sans cela, la fenêtre demandée ne se dessinait pas. Une fenêtre `sans_cadre` ou `sans_focus`
  est reposée à chaque image cachée (`systeme::sans_cadre`, `systeme::sans_focus`) : winit réécrit
  les styles de la fenêtre à chaque changement de ses réglages (visibilité, boutons) et efface ceux
  qu'il ne connaît pas. `systeme::fenetre_du_fil(titre, prises)` ne rend qu'une fenêtre de la classe de
  winit et pas déjà attribuée à une autre : une fenêtre cachée étrangère du même titre (celles que
  le pilote OpenGL de NVIDIA crée dans chaque programme) n'est jamais prise pour une fenêtre du
  logiciel, donc jamais montrée.
- **Licences** : copier `docs/LICENCES.md` (avis MIT d'egui et des crates sans fichier de
  licence) dans l'avis de licence livré avec le logiciel.

## Les noms d'avant (refonte, A12-6 et A12-25, pour tous)

Des types publics différents portaient le même nom (trois `Geste`, trois `Evenement`…). Chacun a
maintenant un nom à lui ; **les anciens noms restent valables**, à leurs anciens chemins
(`tests/compatibilite/` le vérifie) : rien à changer. Le nouveau nom est aussi au même chemin, à
préférer dans le code neuf.

| Ancien chemin | Nouveau nom (même chemin) |
|---|---|
| `clics::Evenement`, `clics::Geste` | `EvenementIcone`, `GesteIcone` |
| `fenetres::Evenement` | `EvenementPerte` |
| `zone::Evenement`, `zone::Bouton`, `zone::Image` | `EvenementZone`, `BoutonSouris`, `ImageIcone` |
| `signaler::Geste` | `GesteSignaler` |
| `briques::Geste` | `GesteBrique` |
| `alerte::Confirmation`, `briques::Confirmation` | `Alerte` |
| `capture::Options`, `capture::Image` | `OptionsCapture`, `ImageCapture` |
| `seuils::Options`, `seuils::Zone` | `OptionsSeuils`, `ZoneSeuils` |
| `toutes_faites::Bouton`, `Clic` | `BoutonSimple`, `ClicSimple` |
| `menu_choix::Ligne` | `LigneMenuChoix` |
| `autres_fenetres::REPRISE` | `APRES_CHANGEMENT_D_AFFICHAGE` (« reprise » désignait aussi `fenetres::Reprise`) |

Gardent leur nom : `zone::Zone`, `fenetres::Reprise`, `menu::Choix`, `menu_choix::Touche`,
`toutes_faites::Reponse`, `horloge::Reveil`, `clics::Suite`. `parametres::modele::Confirmation`,
que nul logiciel ne prend, devient `parametres::modele::Conservation`, sans ancien nom (plus bas).

Deux anciens noms de la racine disparaissent **sans ancien nom gardé** : chacun portait le nom
d'un autre type public d'un autre paquet, et aucun logiciel ne les emploie (KVMSoft, Vocalis et
PowerPeek relus) :

| Ancien chemin | Seul nom qui reste (même chemin) | Homonyme qu'il cachait |
|---|---|---|
| `toutes_faites::Choix` | `toutes_faites::ChoixSimple` | `menu::Choix` (le choix du petit menu) |
| `menu::Ligne` | `menu::LignePetitMenu` | `journal_commun::Ligne` (une ligne du journal, devenue `LigneDuJournal`, plus bas) |

`menu_choix::Ligne` reste : KVMSoft l'emploie.

`fenetres::Reveil` n'existait que hors de Windows, où la bibliothèque ne compile plus
(`docs/DECISIONS.md`, n° 14) : il disparaît, sans rien changer sous Windows.
Le cœur suit : `ic_coeur::parametres::Confirmation` devient `ic_coeur::parametres::Conservation`,
sans ancien nom (le cœur n'est pas pris par les logiciels). `Confirmation` ne désigne donc plus
que l'ancien nom de l'`Alerte` du volet. De même, `ic_coeur::gestes::ouverture::Clic` (ce que
fait un clic sur l'icône) devient `DecisionDuClic`, pour ne plus porter le nom de
`toutes_faites::Clic`.

Dans le journal commun, quatre noms changent **sans ancien nom gardé** : aucun logiciel ne les
emploie (KVMSoft, Vocalis et PowerPeek relus) ; seul le code de la bibliothèque y touche.

| Ancien nom | Nouveau nom |
|---|---|
| `journal_commun::Niveau`, `journal_commun_coeur::forme::Niveau` | `NiveauDeLigne` |
| `journal_commun_coeur::tenue::Ouverture` | `OuvertureDuJournal` |
| `journal_commun_coeur::tenue::Contenu` | `ContenuLu` |
| `journal_commun_coeur::tenue::Pertes` | `PertesDuJournal` |

Deux autres noms du journal changent aussi, **sans ancien nom gardé** (décision de l'Atelier, 12
déc.) : ils portaient le nom d'un type de la racine (le trait `Reglages` ; l'alias
`menu_choix::Ligne`, que KVMSoft emploie).

| Ancien nom | Nouveau nom |
|---|---|
| `journal_commun::Reglages` | `ReglagesDuJournal` |
| `journal_commun::Ligne`, `journal_commun_coeur::Ligne`, `journal_commun_coeur::forme::Ligne` | `LigneDuJournal` |

Aucun logiciel ne prend `Ligne`. Chacun des trois prend `Reglages`, dans le fichier ci-dessous et
dans les essais de son journal (la liste entière : « Passer à la refonte », plus haut) : à la
bascule, `Reglages` y devient `ReglagesDuJournal`, dans l'import et à chaque emploi.

| Logiciel | Fichier | La ligne d'import, après |
|---|---|---|
| KVMSoft | `crates/kvmsoft/src/journal.rs` (import ligne 16 ; emploi ligne 96) | `use journal_commun::{Refus, ReglagesDuJournal};` |
| Vocalis | `interface/src/journal.rs` (import ligne 8 ; emplois lignes 35 et 44) | `use journal_commun::{DETAILLE_SECONDES, Refus, ReglagesDuJournal};` |
| PowerPeek | `crates/powerpeek/src/journal.rs` (import ligne 15 ; emplois lignes 44 et 50) | `use journal_commun::{Refus, ReglagesDuJournal};` |

## La clé d'une fenêtre va au journal (refonte, pour tous)

- Les lignes du journal qui parlent d'une fenêtre la nomment par **sa clé**
  (`AutresFenetres::ouvrir`, `ouvrir_simple`, `ouvrir_lecture`), plus par son titre, qui peut être
  un texte de l'utilisateur.
- **À vérifier dans chaque logiciel** : ses clés sont des noms fixes du code, jamais un texte de
  l'utilisateur ni le nom d'un appareil. Un essai qui cherche un titre dans le journal cherche
  maintenant la clé.

## Une fenêtre dont le dessin plante deux fois de suite (refonte, C-143, pour tous)

Une fenêtre du logiciel (ou les Paramètres) dont le dessin fait perdre la boucle des fenêtres deux
fois de suite est **fermée** au lieu d'être remontrée ; les autres reviennent, et le journal le dit
avec sa clé. Avant, elle revenait devant et prenait le focus à chaque relance. Rien à changer :
le contenu l'apprend comme d'habitude (`Contenu::peut_fermer(true)`, puis `fermee`), et la fenêtre
peut être rouverte.

## « Signaler un problème » (branche `journal-signaler`, pour tous, en option)

Une fenêtre toute faite de plus (`signaler`, C-136 à C-140) : « Que s'est-il passé ? », puis le
rapport en entier, que l'utilisateur retouche, copie ou enregistre. Rien n'est envoyé. Le logiciel
l'ouvre d'un appel, depuis n'importe quel fil (une ligne du petit menu, un bouton des Paramètres) :

```rust
signaler::ouvrir(&poste.fenetres(), reglages, move |description| {
    // Sur un fil à part : lire le journal, composer le rapport (`journal`), prendre son temps.
    rapport(&description).map_err(|e| e.to_string())
});
```

- `reglages` : son trait `Reglages` (les textes, le nom du logiciel, l'icône de la fenêtre).
- La fonction reçoit ce que l'utilisateur a décrit (peut-être rien) et rend le texte du rapport, ou
  la raison de l'échec, montrée telle quelle sous les boutons : une phrase, dans la langue du
  logiciel, sans donnée privée. Elle est rappelée si l'utilisateur réessaie ; un plantage est
  rattrapé. Elle ne doit pas attendre l'utilisateur.
- **Le rapport se nettoie avant d'arriver ici** : la fenêtre montre et copie le texte tel quel.
- Déjà ouverte : elle passe devant, et la réponse est `false`. La fermer : `fermer(signaler::CLE)`.
- Le mot du bouton ou de la ligne de menu : `textes().signaler_titre`.
- `Textes` a 19 champs de plus : un logiciel qui en écrit un en entier (sans `..textes::FRANCAIS`)
  doit les ajouter.
- Copier, Ctrl+C et Ctrl+X dans cette fenêtre ne laissent rien dans l'historique du presse-papiers
  ni en ligne. Les autres champs copient comme tous les logiciels (C-142).

## Une fenêtre remplacée aussitôt par une autre (branche `correctif/rouverture`, signalé par KVMSoft, pour tous)

`poignee.fermer()` puis `ouvrir_simple` (ou `ouvrir_lecture`) de la même clé, aussitôt, rendait
`None` et n'ouvrait rien. Maintenant la neuve s'ouvre, et l'appel rend sa poignée (C-134) : un
logiciel qui attendait son passage suivant pour rouvrir peut retirer ce détour. `None` veut dire
« déjà ouverte » : la neuve ne s'ouvre pas, même si l'autre se ferme à ce moment-là (sa croix) ;
une fenêtre toute faite qui s'ouvre rend toujours sa poignée. Un logiciel qui doit montrer la
neuve à tout prix la redemande quand l'autre lui dit « Fermee ».

## Depuis quand une fenêtre est à l'écran (branche `correctif/montree-depuis`, demandé par KVMSoft, pour tous)

`poignee.montree_depuis()` (C-141) : `Some(instant)` depuis que la fenêtre est vraiment à l'écran ;
`None` avant, ou réduite, ou fermée. Pour un bouton qui ne doit pas accepter un clic destiné à autre
chose : refuser le clic quand elle rend `None`, ou un instant trop proche. `ouvrir_simple` ne fait
que demander la fenêtre : compter depuis cet appel ne protège pas.

## Copier et coller dans les champs (branche `coller`, pour tous)

Rien à faire : le volet, le petit menu, les Paramètres et les autres fenêtres copient, coupent et
collent avec les autres logiciels (C-142). Aucune bibliothèque de plus. Un logiciel qui ouvre sa
propre fenêtre par eframe appelle les deux, jamais un seul :
`presse_papiers::laisser_les_raccourcis(&mut options)` avant de l'ouvrir, et
`presse_papiers::brancher(&cc.egui_ctx)` à sa création ; **jamais dans un essai**, qui toucherait au
vrai presse-papiers. Ne pas activer la fonctionnalité `clipboard` d'eframe : elle figerait les
fenêtres quand un autre programme est lent.

**KVMSoft, avant de livrer** : essayer en vrai, dans un de ses champs, le collage d'un texte copié
sur l'autre PC (son propre texte promis) ; ici, ce cas n'est qu'imité. Pas d'essai automatique sur
le presse-papiers de l'utilisateur.

## La sonde n'écrit plus d'heure (branche `correctif/sonde-sans-heure`, pour tous)

Ses lignes (clic sur l'icône, création de fenêtre qui dure) donnaient une heure UTC : à côté de
l'heure locale du journal, elle disait le fuseau. Elles n'en donnent plus ; le journal du logiciel
met la sienne. Rien à changer, sauf un outil qui lirait ces lignes.

## Une fenêtre ouverte n'est plus redessinée toutes les 5 s (branche `correctif/reveil-sans-image`, signalé par KVMSoft, pour tous)

La sonde demandait une image au fil des fenêtres à chaque passage (5 s) dès qu'une fenêtre était
ouverte : la fenêtre et la fenêtre principale cachée étaient redessinées sans fin, et le pilote
OpenGL peut garder un peu de mémoire à chaque image. Elle poste maintenant un message vide
(C-132) ; le chien de garde garde son but et ses délais.

Rien à changer, il suffit d'épingler la nouvelle version, sauf ceci : **une fenêtre ouverte ne se
redessine plus toute seule toutes les 5 s**. Un contenu qui change sans geste (une heure, un
avancement, un état venu d'un autre fil) doit le demander : `Liens::redessiner` (ou
`AutresFenetres::redessiner`) quand l'état change, ou `ctx.request_repaint_after` dans son dessin.
C'était déjà la règle ; l'image de la sonde cachait un oubli.

## Les autres fenêtres gardées cachées : plus de fuite à chaque ouverture (branche `correctif/fuite-autres-fenetres`, signalé par KVMSoft, pour tous)

Chaque autre fenêtre (une fenêtre du logiciel ouverte par `autres_fenetres`, les Paramètres, une
fenêtre toute faite) était une fenêtre OpenGL d'eframe créée à l'ouverture et détruite à la
fermeture ; le pilote OpenGL en gardait chaque fois de 85 à 190 Ko de mémoire privée, jamais
rendus. Maintenant, une fenêtre fermée est cachée et gardée (`autres_fenetres::GARAGE_MAX`, 4 au
plus), puis reprise à l'ouverture suivante de **la même clé** et de **la même forme**
(`Ouverture::meme_forme` : cadre, focus, barre des tâches, « toujours devant »,
redimensionnement, taille minimale, icône). Le contenu est toujours neuf ; le titre, la taille et
la place sont reposés à chaque ouverture (C-131).

Rien à changer dans le logiciel : il suffit d'épingler la nouvelle version. À savoir :
- **Une clé stable** pour une fenêtre rouverte souvent (`"parametres"`, `"journal"`…) : une clé
  neuve à chaque ouverture (un compteur dedans) ne reprend jamais rien, et au-delà de 4 fenêtres
  gardées la plus ancienne est détruite (la fuite revient pour elles).
- Une fenêtre fermée **réduite ou agrandie** n'est pas gardée (la remontrer à sa taille d'avant la
  ferait apparaître trop tôt) : elle est détruite, comme avant.
- Une fenêtre gardée existe encore pour Windows : cachée et voilée, sans bouton dans la barre des
  tâches ni place dans Alt+Tab. Un logiciel (ou un essai) qui cherche une fenêtre par son titre
  (`FindWindow`) peut la trouver cachée.
- Chaque fenêtre gardée est redessinée, vide et cachée, avec chaque image de la fenêtre
  principale (sinon egui la détruirait) ; au repos il n'y a aucune image (C-125), donc aucun coût.
- Un essai d'endurance verra encore la mémoire monter pendant une mise en route du pilote (quelques
  dizaines d'ouvertures, quelques Mo), puis rester plate : mesurer la pente après elle.
- Pour le diagnostic : `AutresFenetres::gardees()` (le nombre de fenêtres gardées) et
  `systeme::ressources()` (mémoire privée, objets USER et GDI, poignées du processus).

## Plus aucune image au repos : la fuite de mémoire du pilote OpenGL (branche `fuite-fenetre-cachee`, reportée dans la refonte, pour tous)

Sous Windows, la fenêtre cachée du volet était dessinée en entier à chaque réveil (winit ne dit
jamais qu'une fenêtre est cachée) ; avec certains pilotes OpenGL, chaque image garde de la
mémoire : un logiciel qui redessine souvent grossit sans fin au repos. Corrigé dans la
bibliothèque, rien à changer dans le logiciel : il suffit d'épingler la nouvelle version.
`volet::images_dessinees()` compte les images complètes de la fenêtre du volet (pour un essai
d'endurance ou le journal) : au repos, il ne bouge plus (C-125).
`volet::images_au_repos()` classe les images faites quand même alors que rien n'est ouvert
(`marque_perdue`, `malgre_la_marque`, `autre_etape`) et le journal du logiciel note chaque cause
la 1re, la 10e, la 100e… fois, avec l'état de la fenêtre : de quoi trouver ce qui réveille encore
le dessin. Les images d'une ouverture ou d'une fermeture ne sont pas du repos et ne sont plus
comptées : seul compte ce qui arrive après une seconde de calme depuis la dernière ouverture ou
fermeture (et pas depuis la dernière image : des images rapprochées sont toutes comptées). Au
repos, `images_au_repos()` doit donc rester à zéro ; un essai peut l'exiger.
`volet::memoire_egui()` donne la mémoire tenue par egui, mesurée à la deuxième image du volet,
puis toutes les 60 (`image`, nombre de `textures`, `octets_textures`, `octets_chargeurs` des images chargées) : un
essai d'endurance fenêtre ouverte peut ainsi dire si une croissance de la mémoire vient d'egui ou
d'ailleurs (pilote, logiciel). Dans la refonte, la marque est posée dans
`src/bords/systeme/fenetre.rs` (reprise à `systeme::marquer_reduite`) ; les décisions « noter la
n-ième fois » et « est-ce du repos, et pour quelle cause » vivent dans le cœur
(`ic_coeur::gestes::sonde::fois_a_noter`, `cause_au_repos`, `CALME`) ; la mesure d'egui, dans
`src/bords/fenetres/volet/memoire.rs`.

## Fenêtre principale, roue dentée, interrupteur écrit (branche `claude/ic-double-clic`)

Rien ne change pour un logiciel qui n'en veut pas : tout est facultatif.

- **Fenêtre principale.** Un logiciel qui en a une écrit, dans `impl Logiciel` :
  `fenetre_principale()` → `Some(FenetrePrincipale::default())` et
  `ouvrir_fenetre_principale()` (il l'ouvre ou la met devant). Alors :
  - le double-clic sur l'icône l'ouvre (sans elle : les Paramètres, comme avant) ;
  - le petit menu commence par « Ouvrir <logiciel> » en gras (icône E8A7,
    `menu::Choix::Ouvrir`, `menu::lignes_avec`) ; `menu::lignes` ne change pas ;
  - relancer le logiciel déjà ouvert (`Reveil::Parametres`, le défaut) l'ouvre aussi ;
  - pour un logiciel à plusieurs icônes (`zone`), `Aiguilleur::avec_logiciel` fait de même.
  Le calcul est dans `clics::suite(geste, principale)`.
- **`clic_gauche: true`** : le clic gauche (et Entrée ou Espace) ouvre la fenêtre principale
  au lieu du volet. Pour un logiciel dont la fenêtre est tout l'usage :

  ```rust
  impl Logiciel for MonLogiciel {
      fn fenetre_principale(&self) -> Option<FenetrePrincipale> {
          Some(FenetrePrincipale { clic_gauche: true })
      }
      fn ouvrir_fenetre_principale(&self) {
          // poste.fenetres().ouvrir("principale", Ouverture::new("Mon logiciel", [900.0, 640.0]), Fenetre { .. });
      }
      // …
  }
  ```
- **La roue dentée des Paramètres** (E713), en haut à droite d'une fenêtre, avec l'info-bulle
  « Paramètres » et le raccourci Ctrl+virgule (`dessin::RACCOURCI_PARAMETRES`) :

  ```rust
  ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
      if dessin::roue_parametres(ui, palette, textes) {
          poste.ouvrir_parametres(None);
      }
  });
  ```
- **Interrupteur écrit** (audit KVMSoft, C6) : `dessin::interrupteur_ecrit(ui, p, t, &mut actif)`
  écrit « Activé » ou « Désactivé » à gauche de l'interrupteur, à place fixe, et le texte se
  clique aussi. `dessin::interrupteur` (sans texte) ne change pas. **KVMSoft** : remplacer ses
  appels à `interrupteur(` dans les cartes par `interrupteur_ecrit(`.
- **Taille des cartes** (audit KVMSoft, C2) : les explications des cartes passent en 14 px
  (`theme::TAILLE_EXPLICATION`), toujours en gris ; les précisions et légendes restent en
  12 px (`theme::TAILLE_PETIT`).
- **Redite retirée** (audit KVMSoft) : quand les recherches de mise à jour sont actives, la
  carte « Chercher les mises à jour » n'écrit plus de phrase qui redit le chemin des
  installateurs : la carte du dossier, juste en dessous, le dit déjà. La phrase retirée
  dépendait du logiciel, par exemple « Dans le dossier « Installateurs », trouvé tout seul. »
  ou « Dans le dossier des installateurs, réglé plus bas. ». La carte n'a donc plus
  d'explication : son titre est centré sur sa hauteur (bloc Transversal).
  `Textes::recherches_automatique` et `recherches_dossier` restent, inutilisés.
- **Deux défauts du dessin corrigés** (bloc Transversal, trouvés par l'essai de compatibilité
  de PowerPeek ; aucun changement d'API) :
  - la carte « Journal », quand le journal est effaçable, réserve la place de ses deux boutons
    mesurés dans la langue du moment (« Effacer le journal » recouvrait la fin de
    l'explication en français) : l'explication passe à la ligne et la carte grandit ;
  - une carte sans explication centre son titre sur sa hauteur, comme son icône et son
    contrôle (il restait collé en haut).

  Les images de référence d'un logiciel qui montrent la page « Général » avec le journal
  effaçable, ou une carte sans explication, changent : à refaire après la montée de version.

## Les manques de KVMSoft, couverts (branche `manques-kvmsoft`)

Tout est facultatif et a une valeur par défaut qui ne change rien. KVMSoft peut retirer ses
contournements :

- **Instance unique avec arguments** : `horloge::instance_unique_avec(nom, &Reveil)` avec
  `Reveil::Arguments(vec!["--choisir=2"…])` (transmis à l'instance en cours), `Reveil::Rien`
  (le démarrage automatique en double : rien du tout, sans chercher la fenêtre) ou
  `Reveil::Parametres` (l'ancien comportement). L'instance en cours les reçoit par
  `Horloge::recevoir_arguments(|args| …)` (sur le fil de l'icône, à rendre vite : le second
  lancement attend 3 s au plus). **À retirer de `systeme.rs`** : `instance_deja_la`,
  `instance_unique` (et son `FindWindowW`/`PostMessageW`), `WM_CHOISIR` et son traitement dans
  `Horloge::recevoir_messages` ; `--choisir=N` devient un argument transmis (`--choisir=N`
  relu par `recevoir_arguments`). Les arguments sont bornés (16, 4 Ko), marqués et vérifiés.
- **Fermeture des Paramètres** : `Reglages::peut_fermer(imposee)`, toujours appelé (croix,
  Alt+F4, barre des tâches, fenêtre réduite, `fermer`, `tout_fermer`) ; `false` garde la fenêtre
  ouverte (pas pour `imposee`, quand le logiciel se ferme : la réponse est alors ignorée).
  **À retirer** : l'enregistrement accroché à `retenir_place`, le « dernier signe de vie »
  (`SILENCE`) qui devinait la fermeture ; `peut_fermer` appelle
  `enregistrer_maintenant()` et rend son résultat (`true` si le service est arrêté : rien ne
  partira plus). `retenir_place` ne garde que la place.
- **Brouillon entier et pied de page** : `Reglages::instantane()` (le brouillon, cloné au début
  de chaque image), `Reglages::remettre(&Instantane)` (« Annuler »), `Contexte::brouillon_modifie
  (titre)` (une page a changé le brouillon : une seule bulle « Annuler » qui le remet d'un
  coup) et `Reglages::dessiner_pied` (sous **toutes** les pages, communes comprises : refus en
  rouge, avis du service, « Annuler mes changements »). **À retirer** : `Annulation` de KVMSoft
  (`interface/annulation.rs`), `avant_image`, `bulle_annuler`, le `pied` dessiné par les pages
  (il passe dans `dessiner_pied`).
- **Sélecteur de dossier** : `parametres::fenetre::choisir_dossier(&reglages, depart, titre)`
  (propriétaire : la fenêtre des Paramètres), ou `systeme::choisir_dossier(Some(hwnd), …)` ;
  `systeme::dossier_de_depart` et `systeme::disque_local` (disque du PC seulement, jamais un
  partage réseau ni un lien) y sont aussi. **À retirer de `systeme.rs`** : `choisir_dossier`,
  `dossier_de_depart`, `disque_local`, `sans_redirection`, `racine_de_lecteur` et leurs essais
  (repris tels quels dans la bibliothèque).
- **Fenêtres qui ne « gèlent » pas** : `Horloge::sans_fantome()` (ou `systeme::sans_fantome()`
  avant toute fenêtre) ; et une fenêtre bloquée ne retient pas la fermeture du logiciel plus
  de 5 s (`horloge::ATTENTE_FERMETURE`, le logiciel le note). **À retirer** :
  `systeme::sans_fantome` et son appel dans `main.rs` (devenu `.sans_fantome()` sur l'icône).
- **Captures pour la documentation** : le module `capture` (`volet`, `petit_menu`,
  `parametres`, `toutes`) fait des PNG sans ouvrir aucune fenêtre, avec un logiciel de données
  inventées ; il remplace l'ancien `--capture=<dossier>` de KVMSoft (qui avait déjà disparu
  avec `interface/capture.rs`). Pour le rétablir : `--capture=<dossier>` appelle
  `capture::toutes(&kvm_simule, dossier, 1.0)`. Il ne fait ni la fenêtre « est prête » ni
  `toutes_faites` (à dessiner avec `capture::` si besoin plus tard).

## KVMSoft (le plus simple : la bibliothèque en vient)

- Remplacer par la bibliothèque : `theme.rs` (sauf le dessin de l'icône, qui reste dans
  KVMSoft et devient `Identite::icone`), le placement, les clics de l'icône, la fenêtre unique du
  menu (`menu.rs`), la boucle de l'icône et le menu de secours.
- Le volet de KVMSoft (écran choisi, dispositions) devient `dessiner_rapides` ; ses actions
  propres (« Relire les écrans »…) deviennent `actions_menu`.
- Ses pages de Paramètres deviennent `pages` + `dessiner_page` ; Général, Mise à jour et À
  propos viennent de la bibliothèque (`communs` donne les valeurs, `changer` les applique).
- À vérifier : les raccourcis clavier globaux restent dans KVMSoft ; les tests de thème et de
  placement de KVMSoft peuvent partir (ils sont dans la bibliothèque).
- Depuis 0.1.0 : couper son `impl Logiciel` en `Reglages` + `Logiciel` ; `logo` à la place de
  `glyphe` ; la saisie de ses raccourcis dans ses pages peut prendre `dessin::champ_raccourci`.
- Ses manques sont couverts (point 7) : sa carte « Chercher les mises à jour » et son bouton
  « Automatique » deviennent `Communs::recherches` et `Communs::dossier_automatique` ; ses états
  « coupée » et « introuvable » deviennent `EtatMiseAJour::Coupee` et `Information(…)` (plus
  `Erreur`) ; son volet devient des briques (`Logiciel::briques`) ; sa fenêtre de version
  prête devient `Simple::version_prete` ; ses messages Windows (`WM_HOTKEY`…) passent par
  `Horloge::recevoir_messages`.

## Vocalis

- La branche `claude/interface-rust-987b2a` a déjà une interface Rust : garder ce qui est propre
  à Vocalis (état de l'écoute, choix du micro et de la voix) et le passer par `etat`,
  `dessiner_rapides` et ses pages ; jeter ce qui double la bibliothèque (icône, volet, menu,
  thème, squelette des Paramètres).
- L'état de l'écoute va dans `Etat` (Prêt / En cours / Attention / Problème) ; un changement
  d'état appelle `Poste::redessiner_icone` et `Poste::redessiner`.
- Les textes affichés restent en français ; ajouter à ses tests `verification::caracteres_absents`
  sur ses propres fichiers.
- Depuis 0.1.0, ce qui remplace son code à lui :
  - ses fenêtres simples et sa fenêtre de lecture (`simples.rs`, `fenetres.rs`, et leur repli
    quand une deuxième boucle était refusée) → `toutes_faites::ouvrir_simple` et
    `ouvrir_lecture` sur `Poste::fenetres()` ; sa barre de lecture (langue, pause, vitesse,
    voix) devient la `BarreLecture` qu'il dessine ; ses événements deviennent le rappel ;
  - sa carte propre de la page Général → `Reglages::dessiner_general` ;
  - son dossier des installateurs non réglable → `Communs::dossier_fixe = true` ;
  - le retour à Vocalis au clic sur une notification → `Poste::notifier_action(texte,
    probleme, "<son action>")` ;
  - le champ de saisie d'un raccourci → `dessin::champ_raccourci` (`Saisie::Commencee` : il
    suspend ses raccourcis ; `Changee` ou `Annulee` : il les reprend) ;
  - le point d'alerte de sa navigation → `Reglages::alerte`.

## PowerPeek

- PowerPeek est sous licence MIT depuis sa version 0.20.0. Ses Paramètres servent de modèle
  à ceux de la bibliothèque (règles de l'interface, point 7) : en-tête avec le vrai logo (32
  points), nom en 16 points, version en 12, lignes de navigation de 38 points, colonne de 250
  à 340 points selon le plus long nom de page, point d'alerte à 16 points du bord droit,
  fenêtre de 920 × 680 points (au moins 700 × 500), page à 18 points du bord gauche et 22 du
  haut.
- Il peut ne prendre que les Paramètres : écrire `Reglages` seul (ses pages propres,
  `textes()` en anglais quand sa langue est l'anglais, `logo` = son logo), puis, dans sa
  propre boucle, `parametres::fenetre::ouvrir_dans_boucle` avec ses `AutresFenetres`
  (dessinées par sa fenêtre principale), ou `Parametres::dessiner` dans une fenêtre à lui.
  Le titre de la fenêtre est « <logiciel> Settings » en anglais.
- Branche `powerpeek-appareil` : la brique `Appareil` prend `plus: PlusAppareil` (image de
  l'appareil dans une tuile, couleur de la barre, texte du niveau, éclair de charge, appareil
  éteint, bouton « Oublier », aide sur le niveau) ; `PlusAppareil::default()` garde l'appareil
  simple. Nouvelles mesures `VOLET_TUILE` (44) et `VOLET_BOUTON` (22), icône `ECLAIR`.
- Retirer ensuite son ancien code de Paramètres ; l'icône, le volet et le petit menu de la
  bibliothèque (`Logiciel`) restent un choix pour plus tard.

### Passer au volet commun (branche `volet-powerpeek`)

Ce qui manquait au volet commun pour remplacer celui de PowerPeek est ajouté, sans rien
changer pour KVMSoft ni Vocalis (tout est facultatif, avec la valeur d'avant par défaut) :

- **Le contexte egui pour les briques** : `Logiciel::briques_avec_contexte(ctx)` (par défaut,
  elle rend `briques()`). PowerPeek y charge les images de ses appareils
  (`ImageAppareil::texture`) et les garde comme aujourd'hui. Elle est appelée une fois par
  image du volet (avant : deux fois, pour la largeur et pour le dessin).
- **Le placement** : `Logiciel::placement_volet()` rend un `place::PlacementVolet` :
  `contre_l_icone` (en face de l'icône, du côté opposé à la barre, comme `lbt::popup::place`),
  `ecart` en points (converti en pixels réels à l'échelle de l'écran : 8 points pour PowerPeek)
  et `hauteur_max` en points (600 pour PowerPeek ; toujours bornée aussi par la zone de travail
  de l'écran). Au-delà, l'en-tête (titre, roue) et l'état restent en place et **les briques
  défilent**. Hors fenêtre : `surface::dessiner_borne(ui, p, s, l, Some(hauteur))`.
  Le volet borné **grandit avec son contenu** jusqu'à cette hauteur (corrigé : il restait à la
  taille de la fenêtre du moment, donc ne grandissait plus quand des appareils apparaissaient
  après l'ouverture). Capture sans fenêtre : `capture::volet_borne`.
  **Le pied fixe** : `Logiciel::briques_du_pied()` (vide par défaut) rend des briques toujours
  visibles en bas, sous un séparateur (« Rechercher les appareils » pour PowerPeek : à sortir de
  `briques()` pour l'y mettre). Avec une hauteur maximale, seule la liste défile au-dessus du
  pied, avec une barre de défilement visible dès qu'elle dépasse.
- **L'icône par les mécanismes communs** : `zone::FenetresCommunes::lancer(&zone, logiciel,
  parametres, secours)` lance le fil des fenêtres de la bibliothèque (le même que celui
  d'`Horloge`, aussi public : `horloge::lancer_le_fil_des_fenetres`). Chaque événement de
  `zone.evenements()` passe par `communes.geste(&e)` (clics par icône, `Demandes`, `Liens`,
  second clic qui referme, anti-rebond, double-clic vers les Paramètres) ; il rend
  `SuiteDuGeste::Secours { icone, point }` (menu gris : `zone.menu_windows`) ou
  `Notification(icone)`. `secours` est appelé sur le fil des fenêtres : poster un message à
  `zone.fenetre()`, le menu s'ouvre sur le fil de la zone. À « Quitter » :
  `communes.fermer()` (5 s au plus). La logique seule, sans thread : `zone::Aiguilleur` ;
  sans zone : `fenetres::envoyer_le_clic`.
- **La place des Paramètres retenue 1 s après un déplacement**, et jamais celle d'une fenêtre
  réduite ou agrandie : dans les Paramètres communs (`place::SuiviDePlace`), pour tous les
  logiciels. PowerPeek peut retirer `FenetreParametres` (son `REMEMBER_AFTER`) et ouvrir les
  Paramètres communs (`parametres::fenetre::ouvrir_dans`, ou `FenetresCommunes`).

Ce que PowerPeek retire ou change de son côté : sa fenêtre du volet (`gui::host::WindowHost`,
`MenuWindow`, `MenuUi::show`, `lbt::tray::motion` pour le volet), son placement
(`lbt::popup::place`, `MenuRequest`) et son propre fil des fenêtres ; `volet_commun::Volet`
devient son `Logiciel` complet (état, `briques_avec_contexte` avec ses textures,
`placement_volet`, `actions_menu`, `quitter`, `noter`, ses `Reglages`) ; sa boucle de messages
donne les gestes de sa `Zone` à `FenetresCommunes::geste` et appelle
`FenetresCommunes::redessiner` quand un appareil change. L'animation du volet devient celle de
la bibliothèque (fondu de 83 ms, sans glissement).

## Plus aucun réveil au repos : le thème et la sonde (branche `theme-sonde-sans-reveil`, pour tous)

Au repos (volet et petit menu cachés, aucune autre fenêtre), la logique de la fenêtre du volet
n'est plus réveillée du tout (C-128) : `volet::reveils_de_la_logique()` compte ses réveils et ne
bouge plus au repos. Rien à changer dans un logiciel qui utilise `Horloge` ou `Zone` : il suffit
d'épingler la nouvelle version. Aucune signature ne change ; `Apparence` reste sans `Drop` (un
champ peut toujours en être pris : `Apparence::de(…).palette`).

- **La sonde** (C-126) : le fil de l'icône et celui des fenêtres disent quand ils attendent leur
  prochain message (`sonde::au_repos()`) ; un fil au repos n'est plus réveillé toutes les 5 s
  (avant : un message vide à l'icône, une image demandée au volet) ni dit bloqué. Un blocage
  pendant un travail est toujours dit, après le même délai. Un fil d'un projet inscrit par
  `sonde::inscrire` est réveillé comme avant, sauf s'il appelle `sonde::au_repos()` **juste avant**
  d'attendre ses messages (jamais avant un travail : un blocage n'y serait pas vu).
  `sonde::fil_au_repos(nom)` dit si un fil est au repos (diagnostic, essais).
  `fenetres::inscrire_le_fil_des_fenetres(&liens)` inscrit le fil des fenêtres (appelée par
  `Horloge` et par les essais).
- **Le thème** (C-127) : `Apparence::suivre` ne relit plus le thème toutes les 2 s quand une
  fenêtre écoute Windows (`apparence::windows_ecoute()`) : la fenêtre cachée de `Horloge` et celle
  d'une `Zone` le font d'elles-mêmes. Le thème est relu sur `WM_SETTINGCHANGE`,
  `WM_THEMECHANGED`, `WM_SYSCOLORCHANGE` et `WM_DWMCOLORIZATIONCOLORCHANGED` ; s'il a changé,
  chaque fenêtre dont l'image appelle `suivre` est réveillée et l'applique. Aucune image n'est
  plus demandée pour relire. **Un logiciel sans `Horloge` ni `Zone`** (les Paramètres seuls,
  par exemple) garde l'ancienne relecture toutes les 2 s : il ne perd pas le suivi du thème. S'il a
  sa propre fenêtre cachée de premier niveau (pas une fenêtre « message-only » `HWND_MESSAGE`,
  qui ne reçoit aucune diffusion de Windows), il peut écouter lui-même :
  `let _ecoute = apparence::ecouter_windows();` gardé autant que la fenêtre, et
  `apparence::message_de_windows(msg);` au début de sa procédure de fenêtre.
  `Apparence::relire` (relire tout de suite) ne change pas.
- **Pour les essais et le diagnostic seulement** : `sonde::fil_au_repos`,
  `fenetres::inscrire_le_fil_des_fenetres`, `volet::reveils_de_la_logique`,
  `apparence::windows_ecoute` et `apparence::est_un_message_du_theme` ne sont pas une promesse
  pour les projets (elles peuvent changer ou disparaître).

## Un clic qui n'ouvre rien laisse une trace (branche `correctif/volet-apres-parametres`, pour tous)

Signalé par KVMSoft : après des heures de marche, les Paramètres ouverts puis fermés, plus aucun
clic sur l'icône n'ouvrait le volet ni le petit menu, et le journal ne disait plus rien. La
cause n'a pas pu être reproduite sans vraie fenêtre ; chaque chemin où une demande d'ouverture
se perdait en silence dit maintenant pourquoi, et deux d'entre eux se rattrapent (C-130). Rien
à changer dans un logiciel qui utilise `Horloge` ou `Zone` : il suffit d'épingler la nouvelle
version et de garder son journal branché (`Logiciel::noter`, `sonde::brancher_le_journal`).

- **Une demande pas lue** : le clic suivant, si la plus ancienne demande attend depuis plus de
  `fenetres::DEMANDE_OUBLIEE` (3 s), note une fois « Fenêtres : N demande(s) d'ouverture pas
  lue(s) par la fenêtre du volet, la plus ancienne depuis … ms (fil des fenêtres au repos ou au
  travail, dernière étape « … ») ; elle est réveillée de nouveau. » Une demande lue en retard
  le dit aussi (« Volet : demande d'ouverture lue … ms après son envoi … »).
- **La sonde** : une demande envoyée au fil des fenêtres le sort du repos (C-126) aux yeux de
  la surveillance ; s'il ne la lit pas, il est dit « ne répond plus » avec sa dernière étape,
  après le délai habituel (15 s). Avant, un fil au repos qui ne se réveillait plus restait
  muet.
- **Une demande pour la surface déjà montrée** n'est plus ignorée en silence : encore en mise
  en place, la mise en place est relancée ; dite montrée mais cachée pour Windows, la surface
  est rouverte ; montrée et visible, la ligne dit qu'elle est en double.
- **Une ouverture annulée avant d'apparaître** (un clic sur l'icône ou en dehors pendant la
  mise en place) est notée : « Volet : ouverture annulée avant d'apparaître (…) : un clic l'a
  refermé. »
- **Pour les essais et le diagnostic seulement** : `fenetres::NonLues`,
  `fenetres::DejaMontree`, `fenetres::deja_montree`, `Reception::attente` et les fonctions
  `fenetres::phrase_…` ne sont pas une promesse pour les projets.

## La sonde des fils (branche `kvmsoft-sonde`, pour tous)

Une icône qui ne réagit plus alors que la fenêtre cachée répond encore, c'est un fil pris. La
bibliothèque a maintenant `sonde`, active **par défaut**, sans rien à changer dans un projet :
- une ligne au journal (`Logiciel::noter`) à chaque clic reçu par l'icône (gauche, droit,
  double) ;
- une ligne au début et une à la fin (la durée) de chaque appel qui fait tourner sa propre
  boucle de messages : menu de secours de Windows, menu de la zone, sélecteur de dossier,
  fenêtre des Paramètres seule ;
- un chien de garde, un seul fil pour tous : les fils « icône » (sa boucle de messages) et
  « fenêtres » (le volet) ont chacun un compteur de battements ; toutes les 5 s il est lu, et un
  compteur immobile depuis 15 s donne une ligne (une seule par blocage) avec **la dernière
  étape** du fil (changement de contexte OpenGL, dessin, `Shell_NotifyIcon`…) et, si le fil est
  dans une boucle imbriquée, laquelle et depuis combien de temps ; une autre ligne dit quand il
  repart, avec la durée totale.
Les lignes ne portent jamais rien de l'utilisateur : seulement des noms écrits dans le code.
Coût : un compteur atomique et un petit verrou sans attente par étape.

Pour un projet : rien d'obligatoire. `sonde::regler(Delais { pas, blocage })` change les délais
(avant `Horloge::lancer`) ; un fil à soi qui a sa boucle s'inscrit avec `sonde::inscrire`,
bat avec `sonde::battement()`, pose `sonde::etape("…")` avant un appel à risque et entoure un
appel à boucle propre de `sonde::imbriquee("…")`.

## La fenêtre du volet perdue est recréée (branche `kvmsoft-volet-recree`, pour tous)

Le défaut : au bout de quelques heures (une nuit d'écrans en veille, carte NVIDIA, OpenGL), plus
rien ne s'ouvrait au clic sur l'icône. Une panique dans la boucle des fenêtres (eframe garde des
`unwrap()` sur son contexte OpenGL, par exemple `make_current`) remontait de `run_native` et
**tuait le fil des fenêtres en silence** : ses fenêtres détruites avec lui, aucune ligne au
journal (le crochet de panique par défaut écrit sur une console absente), le chien de garde muet
(le fil mort sort de la surveillance), et les clics envoyés à un canal sans personne au bout.

Maintenant, sans rien à changer dans un projet :
- `boucle_des_fenetres` attrape la panique, note « Fenêtre du volet et du petit menu perdue
  (panique : …, à fichier:ligne, étape « … ») : recréée », recrée la fenêtre tout de suite et
  refait le clic qui était en train de s'ouvrir (`Liens::poser_en_cours`) ;
- plus de 3 pertes en 60 s : le menu de secours pour ce clic, la fenêtre recréée au clic
  suivant (jamais de boucle folle) ; un échec de recréation après une première préparation
  est passager (secours pour ce clic, nouvel essai au suivant), plus jamais définitif ;
- une fermeture de la fenêtre par Windows est notée aussi ;
- les lignes du journal de ces pertes ont une seule forme pour toutes les fenêtres
  (`EvenementPerte::phrase_de`, 12 déc.) : « menu de secours pour ce clic » partout, et un échec
  se dit « Fenêtre du volet et du petit menu impossible à recréer (…) : menu de secours pour ce
  clic, nouvel essai au clic suivant. » Un logiciel qui cherchait l'ancien texte dans son journal
  cherche celui-ci ;
- `GardeDuFil` : si le fil s'arrête quand même, l'icône passe au menu de secours et le journal
  le dit ; un clic dont la demande ne peut plus partir ouvre aussi le menu de secours ;
- `sonde::retenir_les_paniques()` (posé par le fil des fenêtres) garde le lieu de la panique
  (deux derniers éléments du chemin seulement), puis passe la main au crochet déjà en place.

## Le volet et le petit menu s'ouvrent sous le doigt (branche `latence-volet`, pour tous)

Le défaut : une impression d'attente à chaque ouverture. Mesuré image par image
(`examples/mesure_ouverture.rs`, fenêtre voilée, rien à l'écran) : le retard avant
l'animation était déjà minime (2 à 7 ms du clic à la première image) ; c'est l'animation qui
faisait attendre. Sa première image montrée était transparente, le fondu partait de 0 sur
167 ms et le volet montait de 50 px en 250 ms : lisible vers 150 ms, à sa place à 260 ms.

Maintenant, sans rien à changer dans un projet : le volet et le petit menu apparaissent à leur
place, sans glisser, en un fondu de 83 ms parti de 50 % d'opacité ; lisibles dès ~20 ms,
animation finie vers 90 ms. « Effets d'animation » coupés : opaques tout de suite. Dans
`theme` : `VOLET_GLISSEMENT_MS`, `VOLET_FONDU_MS`, `MENU_FONDU_MS`, `VOLET_DECALAGE` et
`Image::decalage` disparaissent ; `OUVERTURE_FONDU_MS`, `OUVERTURE_OPACITE_DE_DEPART` ;
`ouverture(ms, effets)` ne prend plus la surface. `volet::observer` sert aux mesures seulement.

Le symptôme « des fois, un moment sans rien, puis le menu d'un coup, sans animation » : quand
l'échange de la première image (SwapBuffers) fait attendre, l'horloge de l'animation avançait
quand même, et l'image suivante était déjà la dernière. Maintenant l'animation avance image
par image, d'au plus 20 ms par image : elle se joue toujours en entier. Le journal note le
délai du clic à la première image présentée (au-delà de 150 ms) et toute image de l'ouverture
bloquée plus de 100 ms : de quoi voir quand et combien l'écran fait attendre.

## Les Paramètres glissent d'un écran à l'autre (branche `parametres-ecrans-dpi`, pour tous)

Le défaut : sur deux écrans d'échelles différentes (un portable à 150 % sous un écran à
100 %…), une fenêtre glissée d'un écran à l'autre sautait dans tous les sens et revenait sur le
premier écran. La cause est dans winit 0.30 : à chaque changement d'échelle (`WM_DPICHANGED`),
il « repousse » la fenêtre vers l'écran qu'elle quitte, ce qui relance un changement d'échelle.
Le correctif de winit (#4341 : prendre le rectangle que Windows suggère) n'est que dans sa
future version 0.31 ; la bibliothèque le reprend.

Maintenant, sans rien à changer dans un projet : les Paramètres et toutes les fenêtres de
`AutresFenetres` suivent la souris d'un écran à l'autre (`echelle::suivre_windows`), et les
Paramètres seuls sont posés à leur place retenue à chaque image cachée (taille exacte même
rouverts sur un écran d'une autre échelle). Un logiciel qui dessine les Paramètres dans **sa
propre** fenêtre appelle `interface_commune::echelle::suivre_windows(hwnd)` une fois, sur le fil
de cette fenêtre. Dans `place` : `place_au_changement_d_echelle`, `ecran_de`, `centre_de`.

## La version à droite du gros titre du volet (pour tous)

Le volet montre la version (« x.y.z », `Identite::version`) petite et grise, à droite du gros
titre et sur sa ligne de base. Rien à changer dans le code d'un projet. **Le gros titre
(`Etat::titre`) est le nom du logiciel** : un état (disposition, mode…) va dans la ligne d'état
(`Etat::ligne`), pas dans le titre. Un test qui cherchait le texte « Nom x.y.z » dans le volet
cherche maintenant « x.y.z », à droite du titre.

## La roue des Paramètres en haut à droite du volet (pour tous)

La roue dentée n'est plus en bas du volet : elle est **en haut à droite, sur la ligne du
titre** (comme le volet de OneDrive), toujours au même endroit. Il n'y a plus de ligne du
bas (ni trait ni marge) : le volet est plus court d'environ 60 points. Rien à changer dans le
code d'un projet ; même bulle « Paramètres », même clic (`Choisi::Parametres`). Le titre ne
passe jamais sous la roue : il garde au moins 8 points avec elle et se coupe par « … » ; la
version reste entière. Avec une hauteur maximale (`PlacementVolet::hauteur_max`), l'en-tête
(titre, roue) et l'état restent en place et les briques défilent dessous. Au clavier, la roue
est le premier élément du volet (Tab) : elle est la première dans l'ordre de lecture, de haut
en bas, comme dans les volets de Windows 11. Un test qui cherchait la roue en bas du volet la
cherche en haut à droite.

**Note signalée par PowerPeek : un cache de textures et `capture`.** Le contexte egui d'une
capture (`capture::volet`, `capture::toutes`…) est **neuf à chaque passe**. Un logiciel qui
garde d'une passe à l'autre un cache de textures (les images de ses appareils, via
`briques_avec_contexte(ctx)`) rend des **carrés noirs** : le cache pointe vers des textures
d'un ancien contexte. Dans un contexte de capture, recharger les textures à chaque passe (ne
pas réutiliser le cache), ou le vider dès que le contexte change.

## Les raccourcis clavier en toutes lettres (pour tous)

Un raccourci s'affiche comme dans Windows en français : « Ctrl+Maj+K », « Alt+Flèche droite »,
« Win+Échap », jamais en symboles (⇧, ⌃, ⌘, →). Une seule fonction,
`interface_commune::touches::lisible(&str) -> String`, met en forme n'importe quelle écriture
(« ctrl+alt+shift+k », « Ctrl+Alt+→ », « ⌃⇧K », les noms d'egui comme « Down » ou « PageUp ») :
modificateurs d'abord (Win, Ctrl, Alt, Maj), puis la touche ; elle ne change pas deux fois
(`lisible(lisible(x)) == lisible(x)`). Le volet (`Brique::Choix::raccourci`,
`Brique::Raccourcis`) et le champ `dessin::champ_raccourci` l'appliquent seuls, y compris pour
mesurer la largeur : **la valeur gardée par le logiciel ne change pas**, seul l'affichage passe
par elle. Un logiciel qui écrit ses propres raccourcis ailleurs (une info-bulle, un menu qu'il
dessine lui-même) appelle `touches::lisible`. « Commande » (⌘) vaut Ctrl, comme dans egui sous
Windows ; la touche Windows s'écrit « Win » (ou « Super »).

## « Conserver ces modifications ? » (pour tous)

Règle commune des Paramètres : **effet immédiat partout** (la bulle « Annuler » reste), jamais
de bouton Appliquer. Mais un réglage qui **peut couper l'écran, la souris, le clavier ou la
liaison** est appliqué tout de suite, puis une carte demande « Conserver ces modifications ? »,
comme Windows après un changement de résolution d'écran : deux boutons « Conserver » et
« Revenir », et le compte à rebours « Retour au réglage d'avant dans 15 s ». Sans réponse au
bout de 15 s, tout revient comme avant.

Dans la page du réglage, **une ligne de plus** : `changer_a_confirmer` à la place de `changer`.

```rust
fn dessiner_page(&self, _cle: &str, ui: &mut egui::Ui, page: &mut Contexte) {
    // … la carte, le choix de l'utilisateur : `avant` et `apres` …
    if apres != avant {
        // Au lieu de `page.changer(…)` : appliqué tout de suite, puis « Conserver ? ».
        page.changer_a_confirmer("affichage.mode", "Mode d'affichage",
                                 Valeur::Texte(avant), Valeur::Texte(apres));
    }
}
```

Les mêmes trois formes qu'« Annuler » : `Contexte::changer_a_confirmer(cle, titre, avant,
apres)`, `Contexte::changer_groupe_a_confirmer(titre, changements)` (plusieurs réglages d'un
geste) et `Contexte::brouillon_a_confirmer(titre)` (un brouillon entier, pour les logiciels qui
ont `Reglages::instantane` et `Reglages::remettre`).

**Ce que fait la bibliothèque, sans rien d'autre à écrire :**
- le changement part au logiciel tout de suite (`Reglages::changer`), **sans** bulle
  « Annuler » (la carte la remplace) ;
- « Revenir », **Entrée** (le bouton par défaut, qui a le focus), **Échap**, le délai écoulé et
  la **fermeture des Paramètres** rendent la valeur d'avant **par le même chemin qu'« Annuler »** :
  `Reglages::changer(cle, avant)` (ou `Reglages::remettre(&brouillon)`). Le logiciel n'a donc
  rien de nouveau à gérer : il applique et enregistre comme pour tout changement ;
- « Conserver » : les changements restent, rien n'est rendu ;
- à la fin de la question, le logiciel l'apprend (`Reglages::confirmation_finie`, ci-dessous) ;
- **une seule confirmation à la fois** : un nouveau changement à confirmer pendant le compte à
  rebours **garde l'état d'avant le premier**, et le compte à rebours repart de 15 s ; revenu à la
  valeur de départ, il n'y a plus rien à confirmer ;
- la carte est devant les Paramètres (le reste ne répond plus tant qu'elle est là) ; sombre et
  clair comme le reste ; textes dans `Textes` (`conserver_question`, `conserver_retour` avec le
  nombre de secondes, `conserver`, `revenir`), en français et en anglais.

Le délai est la constante publique `parametres::modele::DUREE_CONSERVER` (15 s). Le calcul pur
(compte à rebours, valeurs d'avant, retour) est `parametres::modele::Conservation`, testé sans
fenêtre. Pour un logiciel qui dessine les Paramètres dans sa propre boucle : `Parametres::dessiner`
fait tout (il vérifie le délai à chaque image, et demande lui-même la prochaine image à
chaque seconde) ; à la fermeture, `Parametres::fermer(l)` doit être appelé **avant** l'enregistrement
(la fenêtre des Paramètres de la bibliothèque le fait seule). Limite : le délai n'est vérifié
qu'à l'image suivante ; une fenêtre réduite et jamais redessinée ne reviendrait qu'à sa
réouverture ou à sa fermeture.

**Savoir comment la question finit (facultatif).** Un logiciel arrêté pendant que la question
attend ne reçoit aucun retour : au lancement suivant, le réglage risqué est encore là. Pour le
défaire, il écrit une méthode de plus sur `Reglages` (vide par défaut) :

```rust
fn changer(&self, cle: &str, valeur: Valeur) {
    if cle == "affichage.mode" {
        // Noter « à confirmer », avec la valeur d'avant ; une note déjà là garde la sienne.
    }
    // … appliquer et enregistrer …
}

fn confirmation_finie(&self, _issue: IssueConfirmation) {
    // Conservee ou Rendue : la question est finie, effacer la note.
}
```

Au lancement, une note encore là veut dire « jamais confirmé » : revenir à la valeur notée. Les
appels qui remettent l'ancien état arrivent **avant** `Rendue`, qui efface donc aussi ce qu'ils ont
noté. Pour un brouillon entier, la note s'écrit au moment d'appeler `brouillon_a_confirmer`. La
méthode est appelée sur le fil des fenêtres : elle rend la main tout de suite.

À quoi s'en servir : un mode d'affichage ou de disposition des écrans, la vitesse ou le bouton
principal de la souris, un raccourci clavier global, l'adresse ou le port de la liaison entre
deux PC. Pas pour un simple thème ou une langue : « Annuler » suffit.

Un exemple sans fenêtre, qui écrit deux captures (clair et sombre) : `cargo run --example
conserver -- <dossier>`.

## Deux briques de plus au volet : `Pastilles` et `ChoixIllustre` (branche `volet-pastilles`, pour tous)

Deux **nouvelles variantes** de `Brique` (aucune brique existante ne change ; un `match` complet sur
`Brique` doit en tenir compte). `Brique::Pastilles { titre, pastilles }` : une rangée d'appareils
(`Pastille` : clé facultative, lettre, couleur, nom, mention « ce PC », glyphe, absent hachuré) sur
2 colonnes, retour à la ligne dès 3 ; avec une clé, un clic ferme le volet et la rend.
`apparence::couleurs_pastilles()` donne les couleurs lisibles en clair et en sombre (10 depuis la
branche `couleurs-12`, voir plus bas).
`Brique::ChoixIllustre` : un choix à deux lignes avec une illustration de 1 à 4 cases d'écran
(`Case` : lettre, couleur, veille), le raccourci en toutes lettres, et, actif, « ✓ » et
`etiquette_active` en accent ; un clic ferme le volet et rend la clé. `Choix` reste inchangé.
Exemple et captures sans fenêtre : `cargo run --example volet_pastilles -- <dossier>`.

### Le vrai plan des écrans dans un choix illustré (branche `plan-des-ecrans`, pour tous ceux qui utilisent `Case`)

- **`Case` reçoit `place: Option<[i32; 4]>`** : `[x, y, largeur, hauteur]` en pixels du bureau, valeurs
  quelconques (négatives permises). **À faire dans chaque `Case { … }` existante : ajouter `place: None`
  ou `..Default::default()`** (`Case` est désormais `Default`, et reste `Copy` et `PartialEq`).
- Quand **toutes** les cases d'un choix ont une place valide (largeur et hauteur > 0), l'illustration
  n'est plus une rangée de cases égales : c'est le plan des écrans, à l'échelle, centré dans la même
  zone qu'avant (même largeur : le texte ne bouge pas ; toute la hauteur de la ligne). Sinon, la
  rangée d'aujourd'hui. Lettre, couleur et veille ne changent pas ; 4 cases au plus. Dans le plan,
  pas de pied d'écran, et une case de moins de 12 points de haut n'est que sa couleur.
- `pastilles::plan_des_cases(places, zone) -> Vec<Rect>` : le calcul pur, public (échelle = le plus
  petit des deux rapports, proportions gardées, centré, chaque case réduite de 1 point de chaque côté).
- L'exemple `volet_pastilles` montre un plan de 3 écrans (« Trois écrans »).

### Un écran débranché dans un choix illustré (branche `correctif/case-debranchee`, pour tous ceux qui utilisent `Case`)

- **`Case` reçoit `debranche: bool`** (faux par défaut). **À faire dans chaque `Case { … }` qui
  n'a pas `..Default::default()` : ajouter `debranche: false`.**
- Un écran débranché garde sa place (dans la rangée comme dans le plan des écrans) : sa case
  garde sa couleur et sa lettre (ou son logo), mais toute en pâle (opacité 0,4), avec un bord en
  tirets clair de 1 point ; dans la rangée, son pied pâlit aussi. S'il est aussi en veille,
  débranché l'emporte. Rien ne change pour les autres cases (images de référence inchangées).
- L'exemple `volet_pastilles` le montre (« Portable seul ») ; images de référence
  `cases-debranchees-clair` et `cases-debranchees-sombre`.

## Les couleurs dans les Paramètres : `couleurs` (branche `couleurs-parametres`, pour tous, en option)

Nouveau module `couleurs`, **rien d'existant ne change** (`nuancier::pastille` garde son
comportement ; elle partage seulement son dessin avec `nuancier::dessiner_pastille`). Les couleurs
sont celles du volet : `couleurs::palette()` = `apparence::couleurs_pastilles()`, aucune autre liste.
- `couleurs::pastille_de_carte(ui, palette, &Pastille)` : la pastille d'un appareil (carré, lettre,
  hachuré si absent), à poser dans le contrôle d'une `dessin::carte`.
- `couleurs::choisir_couleur(ui, palette, &couleurs, choisie, nom) -> Option<usize>` : une rangée de
  pastilles rondes, comme l'accent de Windows 11 : contour sur la choisie, flèches gauche/droite pour
  passer de l'une à l'autre, Entrée ou Espace pour choisir, contour de focus. Rend le rang choisi.
- `couleurs::carte_couleur(ui, page, glyphe, texte, explication, &couleurs, choisie, annuler)` : la
  carte avec la rangée. `annuler: Some((cle, titre))` : le choix part aussi au logiciel par
  `Reglages::changer(cle, Valeur::Nombre(rang))` et la bulle « Annuler » remet l'ancien rang ;
  `None` : rien n'est signalé, tout reste au logiciel. À toi d'enregistrer le rang (et de colorer
  le volet avec `palette()[rang]`).
Exemple et captures sans fenêtre : `cargo run --example couleurs -- <dossier>`.

## Les logos dans les pastilles et le menu flottant de choix : `menu_choix` (branche `glyphes-menu-choix`, pour tous, en option)

**À faire dans chaque `Pastille { … }` écrite en entier : ajouter `logo: None`** (ou `..` si tu
as un `Default` à toi). `Pastille` n'a pas de `Default` ; `Case` en a un, donc `Case { …, ..Default::default() }`
ne change pas. Le champ s'appelle `logo` (et non `glyphe` : `Pastille::glyphe` existe déjà, c'est le
petit glyphe après la mention « ce PC »).
- **`Pastille::logo` et `Case::logo`** : `Option<char>`, un glyphe de Segoe Fluent Icons dessiné **à la
  place de la lettre**, `None` par défaut = la lettre, comme avant. `couleurs::pastille_de_carte` le
  prend aussi. Le glyphe est blanc ou noir selon la couleur du carré, avec la même règle que la lettre
  (le plus fort contraste des deux, au moins 3:1), en clair et en sombre ; hachuré/absent : grisé.
- **Jamais un carré vide** : si la police d'icônes chargée n'a pas ce glyphe (Windows 10 n'a que Segoe
  MDL2 Assets), la **lettre** s'affiche. Aucune police de plus n'est lue : on interroge celle que
  `polices::polices()` a déjà chargée (`polices::icone_disponible(c)`, réponses retenues). La décision
  est pure : `pastilles::marque(logo, lettre, disponible) -> Option<Marque>`. Pour tes tests :
  `verification::logos_absents(&[…])` rend les logos qui retomberaient sur la lettre.
- **Nouveau module `menu_choix`** : un menu flottant au style des menus de Windows 11, des lignes
  (`Ligne` : clé, logo, lettre, couleur, texte, sous-texte, coche, grisée). Il s'ouvre **dans la
  fenêtre** (une `egui::Area`, jamais une fenêtre de plus), sous la case ou au-dessus si la place
  manque, sans sortir de la fenêtre (défile si même alors il est trop haut).
  - Dans l'état du logiciel : un `MenuChoix` (`ouvrir`, `fermer`, `basculer`, `est_ouvert`, `active`).
    Dans la page : `menu_choix::afficher(ui, palette, &mut menu, id, case, &lignes, "coché")` rend
    `Some(Resultat::Choisi(rang))` ou `Some(Resultat::Ferme)` ; le logiciel appelle `menu.basculer(..)`
    au clic sur la case (un clic sur la case ne ferme pas le menu tout seul).
  - Clavier : flèches (font le tour, sautent les lignes grisées), Début, Fin, Entrée, Échap ; contour
    de focus sur la ligne active (au clavier seulement) ; Échap ou un clic à côté ferme. Souris : le
    survol rend la ligne active, un clic la choisit (une ligne grisée ne se choisit pas).
  - **Lecteur d'écran** : chaque ligne a un nom `texte, sous-texte, coché` (`nom_accessible`, le mot
    « coché » vient du logiciel : français ou anglais), le rôle `MenuItemRadio` quand une ligne est
    cochée. Le sens ne repose pas sur la couleur seule : texte + coche dessinée.
  - **La logique est pure, sans fenêtre** : `suivre(grisees, active, touche) -> Effet`,
    `ligne_initiale`, `placer(ancre, taille, fenetre) -> Rect`, `hauteur_totale`, `largeur_menu`.
- `capture::dessin(taille, options, |ui, palette| …)` : une capture sans fenêtre de ce que dessine le
  rappel (pour documenter un élément hors des Paramètres).
Exemple et captures sans fenêtre, en clair, en sombre, à 150 % et menu au-dessus de la case :
`cargo run --example menu_choix -- <dossier>`.

## Les sections repliables dans les Paramètres (branche `section-repliable`, pour tous, en option)

Rien d'existant ne change. Dans une page, `Contexte` sait dessiner une section repliable, comme
l'« Expander » des Paramètres de Windows 11 :
```ignore
page.section_repliable(ui, "Réglages avancés", "Pour les cas rares.", &["Délai de veille"],
    |ui, page| { /* les cartes de la section ; `page` signale les changements */ });
```
(`section_repliable_avec_icone` ajoute une icône à gauche du titre.) L'en-tête est une carte : titre,
explication, chevron « ∨ » à droite qui tourne de 180° en 83 ms (rien si Windows a coupé les effets
d'animation). **Repliée à chaque ouverture des Paramètres** ; l'état est gardé par page et par titre :
deux sections d'une même page ne doivent pas porter le même titre. Au clavier, l'en-tête prend le
focus ; Entrée et Espace l'ouvrent et la ferment ; pour les lecteurs d'écran : un bouton « ouvert » ou
« fermé ». Le contenu reçoit `page` en second argument (la page ne pourrait pas servir deux fois).
- **La recherche** : quand on arrive sur la page en la choisissant dans « Rechercher un paramètre »,
  `page.recherche()` rend ce qui était tapé (vide sinon, et oublié dès qu'on change de page à la
  main). Si tous les mots tapés sont dans le titre ou dans les `mots` de la section
  (`modele::section_trouvee`, accents et majuscules sans importance), elle s'ouvre une fois ; on peut la
  refermer. `Parametres::aller_a_par_recherche(cle, tape)` fait la même chose depuis le code (captures).
- **À faire dans chaque logiciel** : mettre aussi le titre et les `mots` de la section dans
  `Page::avec_mots` de la page ; sinon la recherche ne trouve pas la page.
- `dessin::carte_chevron` reste pour ouvrir une **sous-page**.

Exemple et captures sans fenêtre (repliée, ouverte) : `cargo run --example section_repliable -- <dossier>`.

## La page « Mise à jour » à la façon de Windows Update

- **Une seule icône selon l'état** (coche verte = à jour, flèche = version disponible, triangle rouge
  = la recherche a échoué), un titre qui le dit (« Vous êtes à jour » / « Version x.y.z disponible »,
  « You're up to date » / « Version x.y.z is available »), une ligne grise dessous (la raison d'une
  erreur, la version installée, la dernière recherche) et **un seul bouton principal** (bleu :
  « Installer maintenant » ou « Rechercher une mise à jour »).
- **Nouveau champ `Communs::derniere_recherche: Option<String>`** : la date de la dernière recherche,
  écrite par le logiciel dans la langue de l'utilisateur. `None` : rien n'est montré. Comme `Communs`
  se remplit avec `..Default::default()`, rien ne casse ; à renseigner pour avoir la ligne complète.
- **Nouveaux champs de `Textes`** (`maj_erreur`, `derniere_recherche`) : seul un logiciel qui écrit
  son propre `Textes` en entier doit les ajouter. Les textes `maj_a_jour` et `maj_prete` changent
  (« Vous êtes à jour », « Version {} disponible »).
- Nouveau : `parametres::presentation_mise_a_jour` (état → icône, ton, titre) et
  `parametres::ligne_grise_mise_a_jour`, testés ; `texte_mise_a_jour` garde sa signature.

Exemple et captures sans fenêtre : `cargo run --example mise_a_jour -- <dossier>`.

## Les pages envoyées après l'ouverture des Paramètres (branche `parametres-pages-tardives`, pour tous)

- **La navigation suit les pages** : à chaque image, si `Reglages::accueil()` ou les clés de
  `Reglages::pages()` ont changé (des pages arrivées après l'ouverture, d'un autre processus par
  exemple), la liste des pages est refaite. La page montrée reste si elle existe encore, sinon
  Général. Seules les clés sont comparées : un titre changé sous la même clé ne refait rien.
- `pages()` est donc appelé à chaque image des Paramètres : il doit rester bon marché (pas de
  lecture de disque).
- Nouveau, public : `Parametres::suivre(&reglages)` (déjà appelé par `Parametres::dessiner`).
  Rien à changer dans les logiciels ; Vocalis peut retirer son contournement (pages envoyées
  d'avance).

## Dix couleurs de pastilles au lieu de six (branche `couleurs-12`, pour tous)

- **`apparence::couleurs_pastilles()`, `pastilles::couleurs_pastilles()` et `couleurs::palette()`
  rendent `[Rgb; 10]`** au lieu de `[Rgb; 6]`. À faire : changer le type là où un logiciel l'écrit
  (`[Rgb; 6]` → `[Rgb; 10]`) ; un code qui prend `.len()`, une tranche ou un rang n'a rien à changer.
  Un logiciel qui borne lui-même un rang enregistré (par exemple `rang.min(5)` ou `rang % 6`) doit
  passer à `palette().len()`.
- **Les rangs déjà enregistrés gardent leur couleur** : les 6 premières ne changent pas (rangs 0 à 5 :
  violet #7B57C9, magenta #B03A9C, sarcelle #1D7F86, brun #94604F, ardoise #667A94, olive #857A2A).
  Quatre s'ajoutent derrière : 6 indigo #3865F3, 7 framboise #C0416B, 8 prune #8E679E, 9 taupe #7C6D61.
- Toutes sont à un écart ΔE2000 d'au moins 12 l'une de l'autre (le plus petit : 12,3), en plus des
  règles d'avant (lettre à 4,5:1, 3:1 sur le fond clair et sombre, loin du vert, de l'orange, du
  rouge et de l'accent). Le test `tests/palette_pastilles.rs` le contrôle ; ΔE2000 y est écrit en Rust
  seul et vérifié sur les 34 paires de référence de Sharma (2005).
- Pourquoi 10 et non 12 : à la clarté que demandent ces règles, il ne reste aucune place pour un
  pétrole (bleu-vert) entre la sarcelle et l'ardoise, et un ocre est trop près de l'orange d'état
  (#9D5D00) et serré contre le brun, l'olive et le taupe.
- **`couleurs::choisir_couleur` passe sur plusieurs lignes** quand la rangée ne tient pas : des lignes
  égales, lues de gauche à droite puis de haut en bas (`couleurs::colonnes(n, largeur)`, public).
  `carte_couleur` garde une ligne quand la carte est assez large (fenêtre des Paramètres à sa taille
  par défaut), deux lignes de 5 un peu plus étroite, trois lignes (4, 4, 2) à la plus petite taille.
  Flèches gauche et droite : d'une couleur à la suivante, d'une ligne à l'autre. Rien à changer.

## Un PC qui ne voit pas ses écrans (branche `ecrans-pas-vus`, demandé par KVMSoft, pour tous)

Sept pièces pour dire au volet qu'un PC ne voit pas des écrans qui devraient lui être branchés.
L'exemple `volet_pastilles` les montre toutes (`cargo run --example volet_pastilles -- <dossier>` :
images `volet-pastilles-pas-vus-*` et `volet-pastilles-alerte-*`) ; l'exemple `demo` aussi, en
vraies fenêtres. Images de référence nouvelles : `volet-ecrans-pas-vus-*`, `volet-alerte-*`,
`bandeaux-*` ; aucune autre n'a changé.

**À faire dans chaque logiciel, même sans utiliser ces pièces** (sinon il ne compile plus) :

- chaque `Pastille { … }` reçoit `badge: None` ;
- chaque `Brique::ChoixIllustre { … }` reçoit `ton_sous_ligne: None, confirmer: None` ;
- chaque `Case { … }` sans `..Default::default()` reçoit `etat: EtatCase::Normal` (ou passe à
  `..Default::default()`) ;
- un `match` complet sur `toutes_faites::Ton` reçoit `Ton::Attention`.

Chez KVMSoft (relevé le 4 déc.) : `Pastille` dans `interface/logiciel/volet.rs` et
`interface/editeur.rs`, trois `Case` complètes dans `interface/logiciel/volet.rs` ; aucun `match`
sur `Ton`. Les filtres `Brique::ChoixIllustre { …, .. }` n'ont rien à changer.

Les pièces :

1. **Le bandeau du volet** : `Logiciel::bandeau(&self) -> Option<bandeau::Bandeau>` (par défaut
   `None`). `Bandeau { ton, titre, phrase }` : une bande pleine largeur entre l'état et les
   briques, fond et glyphe selon le ton (jaune et triangle pour `Ton::Attention`), titre en gras,
   phrase dessous qui passe à la ligne. Elle reste tant que le logiciel la rend, et ne défile pas
   avec les briques.
2. **Le badge d'une pastille** : `Pastille::badge: Option<Badge>` ; `Badge::Attention` pose un petit
   triangle jaune sur le coin haut droit du carré (détouré du fond, pour se lire sur toute
   couleur). L'infobulle de la pastille ne change pas ; la hauteur non plus.
3. **La case « pas vue »** : `Case::etat: EtatCase` (`Normal`, `Debranche`, `PasVue`). `PasVue` :
   la case grise hachurée, sans la couleur du PC, avec le logo « débranché » (une prise barrée)
   au milieu ; lisible en clair et en sombre. `Debranche` : la case pâle d'aujourd'hui.
   **`Case::debranche` marche toujours** : `debranche: true` vaut `etat: EtatCase::Debranche`
   (`Case::etat_montre()` dit ce qui est montré : `etat` s'il n'est pas `Normal`, sinon
   `debranche`). Les deux l'emportent sur la veille. Passer à `etat` quand on veut :
   `debranche` reste jusqu'après la bascule de la refonte, puis disparaîtra.
4. **La sous-ligne colorée** : `Brique::ChoixIllustre::ton_sous_ligne: Option<Ton>` ; avec
   `Ton::Attention`, la sous-ligne est écrite dans l'orange (le jaune foncé de Windows en clair,
   le jaune en sombre), précédée du petit triangle ; `Ton::Probleme` : en rouge avec son glyphe.
   `Bon` et `EnCours` colorent sans glyphe ; `None` ou `Normal` : comme avant.
5. **La confirmation dans le volet** : `Brique::ChoixIllustre::confirmer: Option<Alerte>`
   (`Alerte { titre, phrase, confirmer, annuler }` ; son ancien nom `Confirmation` reste
   valable). Le clic sur ce choix ne rend rien : le volet montre l'alerte **à la place de ses
   briques** (triangle, titre, phrase, puis [confirmer] [annuler]). « Annuler » est le principal
   (en accent) ; Entrée, Échap et le bouton annuler retirent l'alerte, les briques reviennent, le
   volet reste ouvert ; un clic hors du volet le ferme. **Seul le bouton « confirmer » rend la
   clé du choix** (`Reglages::action`, volet fermé, comme un choix ordinaire). Les boutons ne
   sont jamais sous la souris du clic qui ouvre l'alerte (l'alerte garde la hauteur des briques,
   les boutons vont en bas, ou sous le texte, ou plus bas que le point) et ne répondent pas
   pendant 0,5 s (le second clic d'un double-clic ne confirme jamais).
6. **Ouvrir le volet depuis le logiciel** : `Poste::ouvrir_volet(Some(cle))` ouvre le volet près
   de l'horloge et y montre l'alerte du choix `cle` ; `None` : le volet seul. Déjà ouvert, il
   reste ouvert (jamais refermé ainsi). Sans fenêtres modernes : rien ne s'ouvre, le journal du
   logiciel le dit.
7. **Une fenêtre loin de la souris** : `Ouverture::new(..).loin_de(systeme::position_souris())`.
   La fenêtre s'ouvre centrée comme avant si le point n'est pas dessous ; sinon juste au-dessus du
   point (même abscisse), ou en dessous, ou à côté, toujours dans la zone de travail de l'écran du
   point, à 24 pixels au moins de lui (`place::loin_de`).

**Écarts avec l'API demandée** (et pourquoi) :

- Le bandeau est une **méthode du trait** (`Logiciel::bandeau`) et non un champ de `Etat` :
  `Etat` n'a pas de valeur par défaut, un champ de plus aurait cassé chaque `Etat { … }` de chaque
  logiciel ; la méthode ne casse rien.
- `Ton` vit désormais dans `theme::Ton` (le même type, repris par `toutes_faites::Ton` et
  `briques::Ton`) et gagne `Attention` (jaune et triangle) à côté de `EnCours`.
- `Case` garde `debranche: bool` à côté du nouveau `etat` (pour que KVMSoft compile sans changer ses
  `debranche: true`) ; ajouter un champ casse quand même les `Case { … }` complètes (voir plus haut).
- `loin_de` prend un `Option<[i32; 2]>` (ce que rend `systeme::position_souris()`) : `None` laisse
  la place d'aujourd'hui.
- `ouvrir_volet` n'existe que sur `Poste` (l'icône unique, `horloge`), pas pour les icônes d'une
  `zone` : KVMSoft n'en a pas besoin.

**Passer du repli de KVMSoft aux pièces** (le repli : l'état du volet en `GenreEtat::Attention`
qui dit « … ne voit pas … », la `mention` de la pastille, `debranche: true` sur les cases) :

- la phrase de l'état passe dans `Logiciel::bandeau()` (`Ton::Attention`, titre et phrase) ;
  l'état peut redevenir l'état ordinaire ;
- la pastille du PC reçoit `badge: Some(Badge::Attention)` (et peut garder sa `mention`) ;
- les cases des écrans pas vus passent de `debranche: true` à `etat: EtatCase::PasVue` (garder
  `Debranche` pour un écran vraiment débranché) ;
- le choix qui les utilise reçoit `ton_sous_ligne: Some(Ton::Attention)` et
  `confirmer: Some(Alerte { … })` ; son action ne change pas (elle n'arrive qu'après
  « confirmer ») ;
- le raccourci clavier d'un tel choix peut appeler `poste.ouvrir_volet(Some(cle))` au lieu d'agir
  aussitôt ; une fenêtre ouverte à cause d'un clic prend `.loin_de(systeme::position_souris())`.

## La refonte, bloc F : contrôles et traits (branche `claude/bloc-f-controles`, pour tous)

Changements 2 et 5 de `docs/PLAN-REFONTE.md`, §4. Tous les autres chemins restent
(`tests/compatibilite.rs` inchangé) : les contrôles, les briques, les pastilles, le menu de
choix, la barre à seuils, le nuancier, les couleurs et les traits sont rangés dans
`src/dessin/`, et repris à leur ancien chemin (`interface_commune::briques::Brique`,
`dessin::carte`, `Logiciel`, `Reglages`…).

- **`Logiciel::dessiner_rapides` et `Logiciel::largeur_rapides` disparaissent** (changement
  2). Aucun des logiciels ne les écrit (relevé du 25 nov.) : rien à changer. Un logiciel
  qui les écrirait passe ce contenu en briques (`Logiciel::briques`) : une `Brique::Choix`,
  un `Interrupteur` ou des `Segments`, que la bibliothèque dessine et place elle-même.
- **Le niveau d'un appareil du volet s'écrit « 42 % » avec l'espace insécable** (changement 5,
  C-98, R2). Rien à écrire ; seul un essai du logiciel qui comparerait ce texte doit y mettre
  `\u{A0}` (« 42\u{A0}% »). Aucune image de référence ne change (`tests/references` vert : les
  images du volet restent les mêmes).

## La recherche des Paramètres, toujours montrée (branche `recherche-parametres`, pour tous)

Demande du propriétaire (11 déc.). « Rechercher un paramètre » est montré quel que soit le nombre
de pages ; quand rien ne convient, la colonne dit « Aucun paramètre trouvé ». Rien à changer, sauf :

- **`parametres::modele::PAGES_POUR_RECHERCHE` disparaît.** KVMSoft s'en sert dans un essai
  (`crates/kvmsoft/src/interface/logiciel/tests/pages.rs`, ligne 33) : retirer cette ligne, le
  champ est toujours là.
- **`menu::LIGNES_EN_PLUS_MAX` devient interne** (le petit menu montre deux lignes en plus au plus) :
  un essai de KVMSoft s'en sert (`tests/signaler.rs`, ligne 15), écrire 2.
- **`Textes` gagne `aucun_parametre_trouve`** : seul un logiciel qui écrit un `Textes` complet
  (sans `..textes::FRANCAIS`) l'ajoute.
- **Nouveau, facultatif : `Reglages::mots_communs(cle)`**, les mots de ce que le logiciel ajoute à
  l'Accueil, à Général, à Mise à jour ou à À propos (`parametres::modele::{ACCUEIL, GENERAL,
  MISE_A_JOUR, A_PROPOS}`). Sans elle, ces ajouts ne se trouvent pas par la recherche (une carte
  « Signaler un problème » dans Général, par exemple). Une page propre garde `Page::avec_mots`.

  ```rust
  fn mots_communs(&self, cle: &str) -> Vec<String> {
      match cle {
          modele::GENERAL => vec!["Un réglage ajouté".into()],
          _ => Vec::new(),
      }
  }
  ```

À revoir dans chaque logiciel, puisque la recherche se voit désormais partout :

- **KVMSoft** : l'essai ci-dessus ; ses ajouts aux pages communes ;
- **PowerPeek** : les mots de ses trois pages, trop peu nombreux ; ses ajouts aux pages communes ;
- **Vocalis** : son Accueil, qui n'a aucun mot ; ses ajouts aux pages communes.

## Les noms rendus internes (branche `socle/internes`, pour tous)

Changements 1 et 3 de `docs/PLAN-REFONTE.md`, §4 : 307 chemins publics qu'aucun des trois logiciels
ne prenait ne se voient plus (la liste : `docs/REPORT.md` §7). **Rien à changer** dans KVMSoft,
PowerPeek ni Vocalis, relevés et recompilés sur leur `main` du 11 déc. Les noms cités plus haut pour
expliquer un fonctionnement (`fenetres::ANTI_REBOND`, `boucle_des_fenetres`, `GardeDuFil`,
`systeme::sans_focus`, `place::SuiviDePlace`…) en sont : ils se lisent, ils ne se prennent plus.

Un logiciel qui en prenait un (une branche plus ancienne, par exemple) ne compile plus à cette
ligne :

| Il prenait | Il prend |
|---|---|
| `parametres::modele::Page`, `parametres::modele::Valeur` | `Page`, `Valeur`, à la racine |
| `parametres::modele::Confirmation` (« Conserver ces modifications ? ») | `parametres::modele::Conservation` |
| `Parametres::{changer_groupe, changer_groupe_a_confirmer, brouillon_a_confirmer}` | les mêmes de `Contexte`, que reçoit chaque page |
| `parametres::{TAILLE, TAILLE_MIN}` | `mesures::{PARAMETRES_TAILLE, PARAMETRES_TAILLE_MIN}` |
| `surface::{dessiner_volet, dessiner_menu}` | `surface::dessiner`, ou `dessiner_borne` |
| `fenetres::ouvrir_le_volet`, `Liens::poser_alerte` | `Poste::ouvrir_volet` |
| `place::{placer, placer_contre_l_icone}`, les méthodes de `PlacementVolet` | `Logiciel::placement_volet` : la bibliothèque place le volet |
| `fenetres::{boucle_des_fenetres, Ouvreur}` | `FenetresCommunes::lancer`, ou `superviser_les_fenetres` pour sa propre boucle |
| `FenetresCommunes::{demandes, ouvrir_le_logiciel}` | `FenetresCommunes::{geste, ouvrir_parametres}` |
| `Ton::{couleur, glyphe, fond_bandeau}`, `GenreEtat::icone_et_couleur` | les couleurs de `Palette` ; un bandeau par `bandeau::dessiner` |
| une icône (`icones::…`) | son caractère, dans son propre fichier d'icônes, vérifié par `verification` |
| une mesure, un délai, une limite | sa propre constante |

Pour tout autre nom, ou s'il lui faut vraiment celui-là : le demander à l'Atelier de la
bibliothèque. Il redevient public en une ligne, avec la sienne dans `tests/compatibilite/api/`.

## Le journal : ne pas abréger un chemin soi-même (branche `journal/a12j`, pour tous)

Rien à changer dans le code qui appelle le journal. Une règle à suivre : un logiciel note un chemin
**entier**, et laisse le nettoyage l'abréger. S'il écrit lui-même `C:\… Mon dossier\plan.txt`, le
nettoyage prend `C:\…` pour sa propre marque, et la suite reste lisible. De même collée à `#numéro-…`
(`#numéro-1a2b3c\Mon dossier\plan.txt`), `%TEMP%\…`, et collée à `%USERPROFILE%`,
`%LOCALAPPDATA%`, `%APPDATA%` ou `%TEMP%`. Ne jamais écrire soi-même une marque du nettoyage, celles-là
comme les autres (`<adresse>`, `<réseau>`, `<chemin>`, `<nom#…>`).

## Les boutons sensibles (C-145, pour tous)

Rien à changer pour compiler. Un jour, les lecteurs d'écran liront nos fenêtres (`docs/ETAT.md`,
« le lecteur d'écran ») : tout programme de la session pourra alors demander un clic sur un bouton.
**Avant**, chaque logiciel marque les siens :

```rust
let r = dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Effacer", Genre::Danger));
if r.clicked() { … }
```

- **À marquer** : un bouton qui installe, efface, confirme, donne un droit ou un accès, ou coupe une
  protection ; tout ce qui ne se défait pas d'un clic. La souris et le clavier y marchent comme
  avant ; `sensible` prend n'importe quel contrôle d'egui, ou plusieurs, et rend ce que rend son
  contenu.
- **À ne pas marquer** : le reste. Un bouton sensible ne s'active plus depuis un lecteur d'écran :
  son utilisateur l'atteint, puis appuie lui-même sur Entrée.
- **Un interrupteur** reste ordinaire, sauf s'il **donne un accès ou coupe une protection** : il se
  marque alors de la même façon, `sensible(ui, |ui| interrupteur(…))`.
- **Dans une fenêtre simple**, un bouton qui donne un accès, installe ou confirme sans être rouge :
  `Bouton::new("permettre", "Permettre").sensible()`. Un bouton `danger()` l'est toujours. `Bouton` a donc
  un champ public de plus, `sensible` : qui l'écrit champ par champ l'ajoute (ou finit par
  `..Bouton::new(…)`).
- **Le focus** : quand un autre programme le pose sur un bouton sensible, quand le contrôle qui a le focus
  devient sensible, ou quand la fenêtre revient au premier plan, Entrée et Espace n'y font rien pendant
  500 ms. Une touche tenue n'y clique qu'une fois. Rien à faire ; Tab et la souris n'attendent pas.
- **Dans une fenêtre simple**, Entrée valide de partout le bouton d'accent. S'il est sensible et vient de
  paraître, elle attend aussi 500 ms : par exemple « Installer maintenant » à l'ouverture de « est prête ». Un
  essai qui envoie Entrée dès la première image attend donc une demi-seconde d'abord.
- **Le numéro d'un contrôle sensible** n'est jamais celui du contrôle ordinaire dessiné avant à sa place :
  `sensible` donne le sien à son contenu. Il ne reprend donc pas le focus : après « Effacer », l'utilisateur
  du clavier va à « Oui » par Tab ; donner le focus au choix sûr (« Non »), comme les Paramètres. Après sa réponse, ils le
  rendent au bouton de la question, la touche une fois relâchée (tenue, elle la rouvrirait). Dans une
  fenêtre simple, « Confirmer » n'a plus le focus de sa question, et chaque bouton a le numéro de sa clé.
  **Deux contrôles sensibles** dessinés tour à tour à la même place ont le même numéro : les séparer par
  `ui.push_id("effacer", |ui| dessin::sensible(ui, …))`. De même pour **une liste** : un numéro par ligne, tiré
  de l'objet (sa clé), jamais de son rang ; sinon, la ligne effacée, la suivante prend sa place et son focus,
  et l'Entrée d'après l'efface aussi. Dans une fenêtre simple, **une clé par objet** : « oublier-clavier » puis
  « oublier-souris », pas deux fois « oublier ».
- **Interdit** : poser soi-même le focus (`request_focus`) sur un bouton sensible. Rien ne l'y fait attendre :
  l'Entrée que l'utilisateur destinait à autre chose le cliquerait. Le donner au choix sûr.
- **La mise en page** ne change pas si le contenu réserve sa place (un bouton ordinaire d'egui le fait). Un contenu
  peint à une place fixe, sans rien réserver (`ui.interact`), gagne un espacement après lui : le dessiner dans un
  morceau à part, `ui.new_child(…)`. La bibliothèque le fait pour le petit bouton d'un appareil du volet.
- **Les numéros d'egui changent** dans les pages des Paramètres (chaque page a les siens) et dans `sensible` :
  un essai qui cherche un contrôle par son numéro le cherche par son nom.
- **Les champs et les curseurs** : le pont activé, un autre programme pourra y écrire sans cliquer
  (`SetValue`). Pour chacun, dire dans le `SECURITE.md` du logiciel ce qu'un texte changé peut faire, et si
  un bouton sensible le valide. Un secret ne s'affiche jamais en clair : un champ de mot de passe
  (`TextEdit::password(true)`) ne donne que des points. Un champ qui agit tout seul (enregistré en
  quittant la case) va dans `sensible(ui, |ui| ui.add(TextEdit…))` : un autre programme n'y écrit plus,
  le clavier et le collage marchent. Le prix : un lecteur d'écran n'y écrit pas non plus à la place de
  l'utilisateur.
- **Relire pour de vrai** : chaque bouton, interrupteur et champ du logiciel, un par un. Une recherche de
  texte en oublie.
- **Déjà faits par la bibliothèque** : « Installer maintenant » (aussi dans la fenêtre « est prête »),
  « Redémarrer maintenant », « Conserver », « Oui, effacer », « Oui, rétablir », l'interrupteur des
  recherches de mises à jour, « Annuler » un réglage, le bouton qui confirme l'alerte du volet, et
  dans une fenêtre simple les boutons `danger()` et le « Confirmer » de `confirmer(…)`.
- **Une brique du volet** ne se marque pas. Celle qui doit l'être devient un `Brique::ChoixIllustre`
  avec `confirmer`. Le petit bouton d'une brique « appareil » (« Oublier »), lui, se marque :
  `PlusAppareil { bouton_sensible: true, .. }`. `PlusAppareil` a donc un champ public de plus : qui
  l'écrit champ par champ, sans `..Default::default()`, ne compile plus tant qu'il ne l'ajoute pas.
- Un refus s'écrit au journal, sans le texte du bouton, si `sonde::brancher_le_journal` a été
  appelé (fait par `Horloge` et `FenetresCommunes` ; un logiciel aux Paramètres seuls l'appelle
  lui-même) et si la fenêtre a reçu `Apparence::appliquer` (fait dans celles de la bibliothèque).
  Sans journal, le refus tient quand même.
- **Ne pas activer** la fonction `accesskit` d'eframe : c'est l'étape d'après, ici, pour tous.
  `verifier-branche` la refuse (VB-45).

## Changer de page referme les questions des Paramètres (C-74, pour tous)

Rien à changer. `Parametres::aller_a` et `aller_a_par_recherche` remettent à `false` `confirmer_retablir` et
`confirmer_effacer`, comme le faisait déjà un clic dans la navigation. Un logiciel qui ouvrait lui-même une
de ces questions la pose **après** `aller_a`.

## Les premiers instants du volet retiennent aussi les réglages (C-29, pour tous)

Rien à changer. Pendant les 250 premières millisecondes du volet, et pendant son fondu de fermeture, un
clic ou une touche sur un interrupteur ou des segments n'appelle plus `Reglages::changer` : jusqu'ici,
seuls les choix qui ferment le volet étaient retenus.

## Le volet qui ne s'ouvrait plus au clic gauche (C-146, signalé par KVMSoft, pour tous)

Rien à changer. Le volet pouvait rester noté ouvert alors que sa fenêtre était restée réduite en pleine
ouverture. Chaque clic gauche était alors pris pour un clic qui ferme : rien ne s'ouvrait, et rien
n'était écrit au journal. Le clic droit marchait toujours. Désormais :

- un clic sur une surface notée ouverte, mais que Windows ne montre pas (cachée ou réduite), envoie la
  demande d'ouverture, et la fenêtre la relance ou la rouvre ;
- une mise en place restée en route est remontrée si sa fenêtre est vue réduite. Après 2 s, elle est
  abandonnée, et le clic suivant ouvre de nouveau ;
- nouvelles lignes du journal : « Icône : clic sur le volet, déjà montré : fermeture demandée. »,
  « Icône : clic ignoré : … vient de se fermer … », « Icône : … était noté ouvert, mais Windows ne le
  montre pas … », « Volet : … était vu réduit en pleine mise en place … : remontré. » et « Volet :
  ouverture abandonnée (…) : le prochain clic la refait. ». Les lignes « Icône : … » ne s'écrivent que
  pour les clics que la bibliothèque reçoit elle-même (`horloge`, `zone`). Un logiciel qui appelle
  `fenetres::envoyer_le_clic` lui-même profite de la correction, mais sans ces lignes.

La correction vaut aussi quand Windows refuse l'opacité à la fenêtre du volet (A14-1) : `Liens::surface_prete`
reste alors à 0, mais le clic regarde quand même la fenêtre.

Elle vaut aussi pour `Poste::ouvrir_volet` (A15-1) : un volet noté ouvert que Windows ne montre pas se rouvre,
au lieu de rester sans effet jusqu'au prochain clic sur l'icône.

## Pour tous

- `deny.toml` : `allow-git` pour ce dépôt seul.
- Vérifications GitHub : la clé de déploiement (README, « Sur GitHub »).
- Monter de version de la bibliothèque = changer `rev`, relancer les tests, faire essayer.
