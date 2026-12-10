# Organigramme du journal commun

| Projet | Date | Version de l'organigramme | Relu par |
|---|---|---|---|
| Journal commun (dans l'interface commune) | 2026-12-10 | 1 | à relire : sous-agent neuf, puis l'Atelier Master, avant tout code |

## 1. L'idée en trois phrases

Chaque logiciel du propriétaire note ce qui lui arrive dans un fichier, son journal, pour qu'on
puisse comprendre une panne. Cette pièce tient ce fichier à leur place, pour tous de la même
façon : taille bornée, rien de privé dedans, jamais de ralentissement du logiciel. Un bouton
« Signaler un problème » en prépare un extrait que l'utilisateur relit en entier avant d'en faire
ce qu'il veut : rien ne part tout seul.

Elle ne fait **pas** : aucun envoi en ligne, aucun serveur, aucune adresse de contact. Ce serait
une nouvelle décision du propriétaire ; le §11 dit où cela se brancherait.

## 2. Les blocs

Cinq blocs purs (ils calculent, sans toucher au PC : on les essaie avec des lignes inventées),
trois blocs du bord (ils touchent à Windows ou au disque).

### Nettoyage (pur)
- **Rôle** : remplacer dans une ligne tout ce qui mènerait à l'utilisateur ou à son matériel.
- **Ne fait pas** : écrire ; décider si une ligne est utile. Il ne dispense pas un projet de sa
  discipline : ne jamais noter un titre, un texte lu, un mot de passe.
- **Entrées / sorties** : une ligne, les noms connus à cacher (dossiers du profil, nom de session,
  nom du PC, noms choisis par l'utilisateur) et le sel → la ligne nettoyée. Le **sel** est un
  nombre tiré au hasard à l'installation : sans lui, deux rapports du même appareil ne se relient
  pas entre deux PC et un nom ne se devine pas.
- **Touche le système ?** : non.
- **Test sans matériel** : un tableau de lignes inventées, et des lignes tirées au hasard
  (« rien de ce qui devait disparaître ne survit », « nettoyer deux fois ne change plus rien »,
  « aucune ligne ne fait planter ni traîner »).

Ce qu'il remplace, toujours dans cet ordre, **puis** seulement on coupe la ligne trop longue :

| Reconnu | Devient | Vient de |
|---|---|---|
| identifiants d'appareils Windows (`\\?\hid#…`, `usb#`, `bthenum`, `bthle`, `swd\`) | `VID:PID#empreinte`, ou `#empreinte` | PowerPeek |
| chemins réseau (`\\serveur\partage`, `//serveur/partage`) | `<réseau>` | PowerPeek, élargi |
| dossiers du profil, toutes écritures (casse, `/`, `\\` doublés, noms courts, accents) | `%USERPROFILE%`, `%LOCALAPPDATA%`… | Vocalis et PowerPeek |
| tout autre chemin | `X:\…` | PowerPeek |
| adresses : Web, e-mail, IPv4, IPv6, matérielles (Bluetooth, réseau, toutes écritures) | `<adresse>` | PowerPeek, élargi |
| numéros de série (`série`, `serial`, `SN`, `S/N`), SID (numéro de compte Windows), longues suites hexadécimales | `#empreinte` | PowerPeek, élargi |
| nom de session, nom du PC, noms donnés par le logiciel (mot entier, dès 3 lettres) | `<nom>` | nouveau |

Dans le doute, il remplace : un numéro de version à quatre nombres peut passer pour une adresse.

### Forme (pur)
- **Rôle** : composer la ligne : `AAAA-MM-JJ HH:MM:SS,mmm [NIVEAU] auteur : message`, sur une seule
  ligne (les retours deviennent ` / `), 2 000 caractères au plus, et la relire.
- **Ne fait pas** : lire l'heure (on la lui donne).
- **Entrées / sorties** : heure, niveau (info, attention, erreur), auteur, message → la ligne ; une
  ligne → ses morceaux.
- **Touche le système ?** : non.
- **Test sans matériel** : des lignes inventées, composées puis relues.

### Répétitions (pur)
- **Rôle** : une même erreur n'est écrite qu'une fois ; les suivantes sont comptées, puis dites en
  une ligne (« répété 37 fois ») au bout de 10 min, puis 20, 40… jusqu'à 6 h.
- **Ne fait pas** : retenir une information ordinaire (niveau info) : seules attentions et erreurs.
- **Entrées / sorties** : message nettoyé, heure → à écrire, à compter, ou un bilan à écrire. La
  clé est le message, nombres mis à part. 64 clés au plus : la plus vieille dit son compte avant
  d'être oubliée.
- **Touche le système ?** : non.
- **Test sans matériel** : une suite de messages à des heures inventées.

### Déclaration (pur)
- **Rôle** : le texte du contrat `JOURNAUX_PARTAGES` de KVMSoft, version 1, **tel quel** :
  `{"version":1,"journal":"<chemin complet>"}`, et rien d'autre.
- **Ne fait pas** : changer le contrat ; ajouter un logiciel à la liste de KVMSoft.
- **Entrées / sorties** : chemin, état (installé, journal sain) → déclarer ce texte, ou retirer la
  déclaration. Un logiciel ne retire jamais celle d'un autre dossier.
- **Touche le système ?** : non.
- **Test sans matériel** : le lecteur strict de KVMSoft, repris comme essai croisé.

### Rapport (pur)
- **Rôle** : le texte de « Signaler un problème » : nom et version du logiciel, version de Windows
  (« Windows 11 », sans modèle ni nom de PC), ce que l'utilisateur a décrit, les 200 dernières
  lignes du journal courant.
- **Ne fait pas** : reprendre une ligne détaillée, une ancienne copie, ou un fichier sans l'en-tête
  connu.
- **Entrées / sorties** : lignes du journal, description, versions → un texte. Chaque ligne repasse
  au nettoyage. **L'heure devient le temps écoulé** depuis la première ligne (« +00:12:31 ») : ni
  fuseau, ni horaires de l'utilisateur.
- **Touche le système ?** : non.
- **Test sans matériel** : un journal inventé, plein de données privées inventées : aucune ne sort.

### Écrivain (bord : le disque)
- **Rôle** : tenir les fichiers. Le logiciel dépose sa ligne dans une file et repart aussitôt ; un
  fil à part l'écrit. Au-delà de 1 Mio, le journal devient l'ancienne copie (1 ou 2 gardées) et un
  neuf commence.
- **Ne fait pas** : faire attendre le logiciel. File pleine (512 lignes) : la ligne est comptée
  perdue, et le journal dit « n lignes perdues ».
- **Entrées / sorties** : messages → fichiers ; les dernières lignes, pour l'écran.
- **Touche le système ?** : oui, le disque.
- **Test sans matériel** : un dossier d'essai ; un disque qui refuse ou qui traîne (imité).

Les cas difficiles : le fichier ne peut pas être tourné (tenu par un autre) → on continue dedans
jusqu'à 2 Mio, puis on compte les pertes ; plantage → la dernière ligne s'écrit tout de suite, sans
la file, en attendant les verrous 200 ms au plus ; arrêt → la file est vidée, 200 ms au plus ;
second lancement du même logiciel → il ajoute sa ligne, il ne tourne jamais le fichier.

### Bord Windows
- **Rôle** : donner aux autres l'heure, les dossiers et noms à cacher, la version de Windows, le
  sel ; poser et retirer la déclaration.
- **Ne fait pas** : décider.
- **Entrées / sorties** : questions → valeurs.
- **Touche le système ?** : oui.
- **Test sans matériel** : ses valeurs s'imposent dans un essai.

### Fenêtre « Signaler un problème » (dans l'interface commune)
- **Rôle** : demander « Que s'est-il passé ? », montrer le rapport **en entier**, laisser
  l'utilisateur y retirer ce qu'il veut, puis trois boutons : « Copier », « Enregistrer… »,
  « Fermer ». Les deux premiers s'activent quand il a défilé jusqu'en bas.
- **Ne fait pas** : envoyer, ouvrir un courriel ou une page ; connaître le journal : elle reçoit un
  texte et rend un geste.
- **Entrées / sorties** : un texte → « copier » ou « enregistrer » ce texte, tel qu'à l'écran.
- **Touche le système ?** : oui (fenêtre, presse-papiers, choix d'un fichier).
- **Test sans matériel** : le dessin sans fenêtre de l'interface commune.

## 3. Le tableau des flux (il fait foi)

| De | Vers | Ce qui circule | Sens / déclencheur |
|---|---|---|---|
| Logiciel | Écrivain | niveau, auteur, message | chaque chose à noter ; ne bloque jamais |
| Logiciel | Écrivain | noms à cacher (la liste entière) | au démarrage, puis à chaque changement |
| Bord Windows | Écrivain | heure, dossiers et noms à cacher, sel | au démarrage ; l'heure à chaque ligne |
| Écrivain | Nettoyage | message, noms à cacher, sel | avant d'entrer dans la file |
| Nettoyage | Écrivain | message nettoyé | réponse |
| Écrivain | Répétitions | message nettoyé, heure | chaque attention ou erreur |
| Répétitions | Écrivain | écrire, compter, ou un bilan | réponse |
| Écrivain | Forme | heure, niveau, auteur, message | chaque ligne à écrire |
| Forme | Écrivain | la ligne | réponse |
| Écrivain | Déclaration | chemin, installé, journal sain | au démarrage, à chaque nouveau fichier |
| Déclaration | Bord Windows | texte à poser, ou retrait | réponse |
| Logiciel | Rapport | description, versions (du bord), dernières lignes (de l'écrivain) | clic sur « Signaler un problème » |
| Rapport | Nettoyage | chaque ligne | pendant la préparation |
| Rapport | Fenêtre | le texte | à l'ouverture |
| Fenêtre | Logiciel | copier ou enregistrer ce texte | geste de l'utilisateur, jamais autrement |

## 4. Le schéma

```mermaid
flowchart LR
    L[Logiciel] -->|message| E[Écrivain]
    W[Bord Windows] -->|heure, noms, sel| E
    E <-->|ligne| N[Nettoyage]
    E <-->|erreur| R[Répétitions]
    E <-->|ligne| F[Forme]
    E -->|état| D[Déclaration]
    D -->|texte| W
    E -->|dernières lignes| P[Rapport]
    L -->|description| P
    P <-->|lignes| N
    P -->|texte| S[Fenêtre Signaler]
    S -->|geste| L
```

## 5. Les fils

Un seul fil de plus par logiciel, « journal » : il prend les lignes dans la file et les écrit. Les
autres fils ne font que déposer. Deux verrous, tenus le temps d'une copie, jamais pendant une
écriture : la liste des noms à cacher (remplacée d'un bloc) et les dernières lignes (copiées pour
l'écran).

## 6. Où vit l'état

Dans l'Écrivain seul : la file, les répétitions en cours, les 200 dernières lignes, le nombre de
lignes perdues, les noms à cacher. Aucun état global : le logiciel garde son `Journal` et le donne
à qui en a besoin.

## 7. Les fichiers écrits

Dans le dossier de données du logiciel, aux noms qu'il donne (`log.txt` pour PowerPeek,
`vocalis.log` pour Vocalis : le contrat y tient).

| Fichier | Rôle | Version du format | Écrit par | Si plus récent ou abîmé |
|---|---|---|---|---|
| `<nom>` | le journal ; première ligne : « Journal de <logiciel>, format 1 » | 1 | Écrivain | autre première ligne : mis de côté sous un nom d'ancienne copie, jamais déclaré ni repris dans un rapport |
| `<nom>` ancien (1 ou 2) | les copies d'avant | 1 | Écrivain | jamais lues par la pièce |
| `<nom>-detaille.txt` | mode détaillé, coupé tout seul au bout de 24 h | 1 | Écrivain | effacé ; **jamais déclaré, jamais dans un rapport** |
| `journal-sel` | le sel | 1 | Bord Windows | refait au hasard |
| `JournauxPartages\<logiciel>.json` | la déclaration | 1 (contrat KVMSoft) | Bord Windows | remplacée d'un coup |
| le rapport | choisi par l'utilisateur | — | Fenêtre | — |

Mettre le détaillé **dans un fichier à part** règle d'un coup « les lignes détaillées ne partent
jamais » : le fichier déclaré n'en contient aucune, sans tri à faire, et la déclaration n'a plus à
être retirée.

## 8. Les erreurs

Le journal ne dérange jamais : disque plein, dossier refusé, fichier tenu → il compte les lignes
perdues, le dit dès qu'il peut, et le logiciel n'en sait rien. Le rapport, lui, se dit à l'écran :
« journal illisible » dans le texte, « enregistrement refusé » sous le bouton. Rien n'est fatal.

## 9. Bloc → dossier ou crate

Dans le dépôt de l'interface commune (licence MIT, déjà prise par tous les projets), qui devient un
espace de travail à trois crates. Les outils communs ne conviennent pas : on les emploie comme
programmes, jamais comme dépendance.

| Bloc | Dossier ou crate | Pur (sans système) ? | Dépendances autorisées |
|---|---|---|---|
| Nettoyage, Forme, Répétitions, Déclaration, Rapport | `journal/coeur` | oui (`unsafe` et disque interdits) | aucune |
| Écrivain, Bord Windows | `journal` | non | `journal/coeur`, `windows` |
| Fenêtre « Signaler » | `interface-commune` (`src/signaler.rs`) | non | egui, déjà là ; pas `journal` |

Un programme sans fenêtre (service, moteur) prend `journal` seul, sans egui.

## 10. Le vocabulaire

| Mot | Nom dans le code | Nom à l'écran | Ce que c'est |
|---|---|---|---|
| journal | `Journal` | « journal » | ce que le logiciel tient pour noter |
| ligne | `Ligne` | — | une chose notée, sur une seule ligne |
| niveau | `Niveau` | — | info, attention ou erreur |
| auteur | `auteur` | — | la partie du logiciel qui note |
| détaillé | `detaille` | « journal détaillé » | le mode qui note davantage, dans son fichier à part |
| nettoyer | `nettoyer` | — | retirer le privé d'une ligne |
| noms à cacher | `Caches` | — | ce que le nettoyage doit remplacer |
| empreinte | `empreinte` | — | un court code à la place d'un identifiant |
| sel | `Sel` | — | le hasard propre à l'installation, dans l'empreinte |
| tourner | `tourner` | — | commencer un fichier neuf, garder l'ancien |
| perdue | `perdues` | — | une ligne qui n'a pas pu être écrite, comptée |
| répétition | `Repetitions` | — | la même erreur, encore |
| déclaration | `Declaration` | — | le fichier qui dit où est le journal (contrat KVMSoft) |
| rapport | `Rapport` | « Signaler un problème » | l'extrait que l'utilisateur relit |
| geste | `Geste` | « Copier », « Enregistrer… » | ce que l'utilisateur fait du rapport |

## 11. Les changements types

| Changement probable | Blocs touchés | Fichiers à toucher | Essai qui le prouve |
|---|---|---|---|
| une donnée privée de plus à reconnaître | Nettoyage | sa règle, son tableau d'essais | la ligne inventée, et « rien ne survit » |
| un logiciel de plus | aucun | son code seulement | ses essais |
| l'envoi en ligne, si le propriétaire le décide un jour | Fenêtre (un `Geste` de plus) | `signaler.rs` ; l'envoi lui-même dans une pièce nouvelle | aucun geste sans clic |
| un contrat de déclaration version 2 | Déclaration | un fichier | l'essai croisé |

## 12. Les doutes

| Doute | Mon avis | Qui tranche |
|---|---|---|
| Heure dans le fichier : KVMSoft écrit en UTC, les deux autres en heure locale | heure locale partout (l'utilisateur la lit), et le temps écoulé dans le rapport ; la sonde de l'interface commune n'écrira plus d'heure UTC, qui révélait le fuseau | l'Atelier Master |
| KVMSoft note les noms donnés par l'utilisateur à ses PC et écrans | gardés lisibles chez lui ? Non : cachés comme le reste, puisque la pièce nettoie à l'écriture ; KVMSoft dira s'il en a besoin pour dépanner | KVMSoft, puis l'Atelier Master |
| Défiler jusqu'en bas avant de copier : utile ou agaçant ? | on garde : 200 lignes au plus | l'Atelier Master |
| Le nettoyage cache trop et gêne un dépannage | on le verra au premier projet ; une règle se resserre avec son essai | l'Atelier |
| PowerPeek note 24 octets bruts des appareils en mode normal : une série peut s'y trouver | ces lignes passent en détaillé | PowerPeek |

**L'ordre d'adoption**, quand KVMSoft aura livré ses journaux partagés : PowerPeek (le plus proche),
Vocalis, KVMSoft ; chacun par son Atelier. Les branches en cours sur les journaux (PowerPeek,
KVMSoft) entrent dans leur projet avant l'adoption.
