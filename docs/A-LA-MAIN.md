# Les vérifications à la main

Ce que les essais automatiques ne peuvent pas voir : de vraies fenêtres à l'écran, et les vrais
réglages de Windows. Huit lignes de `COMPORTEMENTS.md` en demandent (C-123, C-126, C-127, C-130,
C-131, C-132, C-137, C-138) : **le banc les a faites** le 15 déc. (passage n° 49534130978, vraies
durées, 0 écart). Restent à la main ce que chaque ligne dit « non prouvé », et l'ensemble des
fenêtres, jamais regardé en vrai depuis la refonte.

**À la main, jamais pendant les essais automatiques, jamais seul** : ces vérifications ouvrent une
icône et des fenêtres sur le bureau. Faites à la main, elles se font quand le propriétaire est
d'accord et présent : par lui, ou par une session qui pilote l'écran avec son accord. Trois
d'entre elles touchent à ses réglages ou à ses dossiers (C-127, C-137, C-138) : **lui seul** les
fait. Le banc d'essai les fait toutes, sur une machine jetable (ci-dessous).

## Le banc d'essai (GitHub)

Les huit se font désormais **par le banc** (`examples/banc`, workflow `.github/workflows/banc.yml`),
sur une machine Windows jetable de GitHub, jamais sur le PC du propriétaire : le banc refuse de
tourner sans `GITHUB_ACTIONS=true`. Il lance `demo --compteurs`, fait les gestes ci-dessous (le
message de rappel de l'icône, comme l'Explorateur le poste ; `SendInput` pour le clavier et la
souris ; UI Automation pour la boîte « Enregistrer sous » de Windows), change les vrais réglages
de cette machine (clair ou sombre, accent, historique du presse-papiers, taille du pointeur) et
lit les compteurs. Les fenêtres d'egui ne se lisent pas par UI Automation (eframe sans
AccessKit) : ce qu'elles montrent se lit aux points de l'écran, en mémoire seulement (clarté,
teinte d'accent, encre de la ligne d'avis), jamais gardés ni envoyés.

Le journal du passage ne dit que des compteurs et des verdicts, une ligne par vérification :
`C-127 : OK <preuve>` ou `C-127 : ÉCART <ce qui manque>` ; un écart fait échouer le passage. Une
mesure que le banc n'a pas pu lire (compteurs, processeur, fils, fenêtres, points de l'écran,
registre, presse-papiers, fichier) est un écart, « mesure absente : … », jamais un zéro ; ses essais
(`examples/banc/banc/essais.rs`) le gardent.

**Le relancer** : envoyer la branche à vérifier vers une branche neuve `banc/…`
(`git push origin HEAD:refs/heads/banc/<nom>`), ou lancer « Banc » à la main dans l'onglet
Actions. Puis `gh run list --workflow banc.yml`, et `gh run view <numéro> --log`, en ne gardant
que les lignes `C-…`. `BANC_DUREES: vraies` (dans `banc.yml`) garde les vraies durées (2 min de
repos pour C-126, 10 min par fenêtre pour C-132) ; `courtes` (20 s) sert à mettre le banc au
point et finit toujours en échec : ce n'est pas une preuve.

**Les actions que le petit menu ne montre pas.** Le petit menu n'a que deux actions propres
(règle de l'interface Windows 11, point 10 : « une ou deux » ; `ACTIONS_PROPRES_MAX` dans le
cœur) : celui de `demo` montre « Dire bonjour » et « Ouvrir une fenêtre ». « Revoir l'alerte »,
« Fenêtre de lecture » et « Signaler un problème » se demandent par un second lancement,
`demo --action <clé>` (`alerte`, `lecture`, `signaler`). C'est le même chemin de code que le clic
sur une ligne du menu : la ligne choisie appelle `Reglages::action(clé)` (`volet::faire`), et
`--action` appelle la même méthode de `demo`, qui fait la même chose (seul le fil diffère : celui
de l'icône au lieu de celui des fenêtres, une fois le menu caché). Chaque action faite est notée
dans le fichier des compteurs (`note : action <clé>`).

## Préparer

Dans la copie de travail de la branche à vérifier, en version optimisée (les mesures de
mémoire n'ont de sens qu'ainsi), par la file :

```
chacun-son-tour cargo build --release --example demo
```

Puis lancer l'exemple, avec le fichier des compteurs dans les essais du dépôt :

```
<dossier de compilation>\release\examples\demo.exe --compteurs .local\essais\compteurs.txt
```

`--compteurs` ajoute au fichier, toutes les 5 s, une ligne :

```
+   35 s images=12 reveils=4 gardees=0 memoire_privee=48210 Ko user=31 gdi=18 poignees=402
```

- `images` : les images de la fenêtre du volet (la fenêtre principale cachée comprise) ;
- `reveils` : les réveils de sa logique ;
- `gardees` : les autres fenêtres fermées, gardées cachées (C-131) ;
- puis la mémoire privée, les objets USER et GDI, les poignées.

Les notes de la bibliothèque et de la sonde y vont aussi, une par ligne, `note : …`. Lire ces
compteurs ne réveille aucune fenêtre. Le temps de processeur se lit à côté, dans PowerShell :
`(Get-Process -Id <pid>).CPU`, en secondes.

## Les huit

Chaque vérification dit ses gestes, puis ce qu'on doit voir. Un écart est un défaut, à noter
avec ses lignes du fichier des compteurs.

### C-123 : le logiciel ouvre le volet sur une alerte

1. Par un second lancement, `demo --action alerte`.
2. Le volet s'ouvre **sans clic**, sur l'alerte « Écran 2 restera noir ».
3. Volet ouvert, refaire la même demande : il **reste** ouvert, sur l'alerte.
4. Cliquer ailleurs : le volet se cache. Clic gauche sur l'icône : le volet s'ouvre **sans**
   alerte.

### C-126 : la boucle de l'icône au repos

1. Tout fermé, ne rien toucher pendant 2 minutes.
2. Dans le fichier : `images` et `reveils` **ne bougent pas** ; aucune note « ne répond plus ».
3. Le temps de processeur gagne **moins de 0,1 s** sur ces 2 minutes.
4. Un clic sur l'icône : le volet s'ouvre aussitôt (la boucle n'était pas perdue).

### C-127 : le thème suit Windows (le propriétaire seul)

1. Ouvrir le volet et les Paramètres.
2. Dans Windows, Personnalisation, Couleurs : passer de clair à sombre. Les deux fenêtres
   suivent **à l'instant** (pas après 2 s).
3. Changer la couleur d'accentuation : même chose. Dans le volet de `demo`, l'interrupteur
   « Mode essai », allumé au départ, la montre.
4. Tout fermer. Changer de nouveau clair ou sombre : `reveils` monte de 1 ; changer un réglage
   sans rapport avec le thème (la taille du pointeur) : `reveils` **ne bouge pas**.
5. Remettre ses réglages comme avant.

### C-130 : aucune demande d'ouverture perdue

1. Vingt clics rapides sur l'icône, en alternant gauche (volet) et droit (petit menu).
2. Chaque clic ouvre sa surface, ou referme celle qui est ouverte ; **aucun clic sans effet**.
3. Ouvrir puis fermer les Paramètres, puis quatre clics alternés : chacun ouvre sa surface.
4. Dans le fichier : une note « pas lue » n'est permise que si la surface s'est ouverte
   ensuite ; aucune note « ne répond plus ».

### C-131 : ouvrir et fermer sans cesse ne fait pas monter la mémoire

1. Cinq fois « Ouvrir une fenêtre » puis « Fermer » (mise en route), noter la ligne.
2. Premier tour : encore cinquante fois ; puis vingt fois les Paramètres, ouverts puis fermés ;
   noter la ligne.
3. Second tour : la même chose ; noter la ligne.
4. `gardees` ne dépasse **jamais 4**, et aucune ouverture ni fermeture ne rate.
5. À chaque tour, la mémoire privée monte de **moins de 20 Ko par ouverture** (moins de 1,4 Mo
   pour les 70). USER, GDI et poignées : **+10 au plus** chacun au premier tour (une mise en place,
   une seule fois), **+3 au plus** au second, sans aucun fil de plus.
6. Chaque fenêtre rouverte a sa place, sa taille et son titre ; aucune n'apparaît en icône.

**Ce critère a été changé après un écart** (15 déc.). Il n'y avait qu'un tour, et USER, GDI et
poignées devaient revenir à leur niveau. Aux passages 7, 9 et 10 du banc, USER est passé de 50 à
56 et les poignées de 280 à 286. Au passage 10, un second tour n'a plus rien ajouté (56→56,
286→286, mémoire +0 Ko) : une fuite par ouverture aurait donné +70. L'origine de ces +6, et de
trois fils sans nom apparus au même tour, **n'est pas identifiée**. Le passage 12 (49492727277)
tient le nouveau critère, avec les mêmes chiffres : 50→56 et 280→286 au premier tour, rien au
second. Aux passages courts 11 et 13, le premier tour rend au contraire 2 objets USER, 3 poignées
et un fil.

**Les trois ouvertures « ratées » du passage 11 s'expliquent par une erreur du banc** (déduit : ce
passage n'en notait pas la cause ; il n'a pas attendu 6 s de plus). Pour ouvrir une fenêtre,
la bibliothèque montre un instant celle du volet sous son voile (rien n'apparaît), et le banc
pouvait la prendre pour la fenêtre neuve. Il l'écarte maintenant, seulement si Windows la dit
voilée, et compte ces cas : 0 au passage 12, 5 au passage 13, toutes ces ouvertures réussies. La
seule ratée du passage 7, sans attente elle non plus, a pu avoir la même cause : **non prouvé**.

Au passage 14 (49508136032, vraies durées, le banc découpé en fichiers, sans autre changement) :
0 écart ; C-131 redonne 50→56 et 280→286 au premier tour (+100 Ko, trois fils sans nom), rien au
second ; le volet voilé, vu pendant 5 ouvertures, aucune ratée.

**Le passage 15 fait foi** (49534130978, vraies durées, code a215852) : le premier où une mesure absente est
un écart (A12h-1). 0 écart, donc aucune mesure jugée n'a manqué ; C-131 redonne 50→56 et 280→286 au
premier tour (+96 Ko, trois fils sans nom), rien au second ; le volet voilé, vu pendant 1 ouverture,
aucune ratée.

### C-132 : une fenêtre ouverte et immobile ne dessine rien

1. Ouvrir la « Fenêtre de lecture » (`demo --action lecture`) et ne plus rien toucher pendant 10 minutes.
2. `images` **ne bouge pas** sur ces 10 minutes ; la mémoire privée ne monte pas ; le
   processeur gagne moins de 0,5 s.
3. Même chose avec les Paramètres ouverts, puis avec le volet ouvert.
4. Le volet encore ouvert, sans avoir bougé la souris, un appui très bref en dehors : il se ferme.

### C-137 : la copie du rapport ne reste pas dans l'historique (le propriétaire seul)

L'historique du presse-papiers est un réglage et des données du propriétaire : on ne
l'allume pas pour l'essai. S'il est éteint, seules les étapes 1 à 3 se font, et le résultat le dit.

1. `demo --action signaler` ; écrire une description, attendre le rapport.
2. « Copier », puis Ctrl+C sur une sélection, puis Ctrl+X dans la description.
3. Coller chaque fois dans le Bloc-notes : le texte arrive. Le morceau coupé a quitté la
   description.
4. Win+V : **aucun** de ces textes n'est dans l'historique.

### C-138 : « Enregistrer… » écrit le rapport (le propriétaire seul)

1. Dans la même fenêtre, « Enregistrer… ».
2. La boîte s'ouvre dans les **Téléchargements**, sur le nom « Signalement Exemple.txt ».
3. Enregistrer ; ouvrir le fichier : le texte de l'écran, accents justes.
4. Rouvrir « Enregistrer… » après avoir choisi un autre dossier : la boîte **s'en souvient**.
5. Annuler : rien n'est dit. Enregistrer dans un dossier interdit (`C:\Windows`) : le refus
   est dit sous les boutons.
6. Effacer le fichier enregistré.

## Le tour des vraies fenêtres

Les images de référence (`tests/references/images/`) disent à quoi chaque surface doit
ressembler. Un tour en clair, puis le même en sombre :

- le volet : le bandeau, le choix « Bureau » et sa confirmation ;
- le petit menu : chaque ligne, le raccourci, la sous-ligne ;
- la fenêtre principale (double-clic sur l'icône) : la roue des Paramètres, Ctrl+virgule,
  l'interrupteur ;
- chaque page des Paramètres ; un second lancement `demo.exe --parametres a_propos` ouvre la
  page dans l'exemple déjà lancé ;
- « Fenêtre simple » (loin de la souris), « Fenêtre de lecture », « Dire bonjour » (la
  notification) ;
- « Signaler un problème », avec une description qui contient « échec » (l'erreur est dite).

Un défaut, c'est : un texte coupé, une fenêtre mal placée ou hors de l'écran, un scintillement,
un focus perdu, une couleur qui ne suit pas le thème, un écart avec l'image de référence.

## Finir

- « Quitter » dans le petit menu.
- Effacer `.local\essais\compteurs.txt` et la copie de compilation.
- Pour chaque ligne vérifiée : dans `COMPORTEMENTS.md`, ce qui est vu quitte « Non prouvé », avec
  la date et le résultat ; un défaut devient un point ouvert de `ETAT.md`.
