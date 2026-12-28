# Organigramme du journal commun

| Projet | Date | Version de l'organigramme | Relu par |
|---|---|---|---|
| Journal commun (dans l'interface commune) | 2026-12-10 | 1 | sous-agent neuf : validable après corrections |
| Journal commun (dans l'interface commune) | 2026-12-10 | 2 : les corrections de cette relecture | l'Atelier Master : accord, avec trois précisions |
| Journal commun (dans l'interface commune) | 2026-12-10 | 3 : ces précisions (tout passe au nettoyage ; fil mort ; anciens fichiers) et ses choix (§12) | — |
| Journal commun (dans l'interface commune) | 2026-12-10 | 4 : les précisions venues du code du cœur (§2 : lettres invisibles, oubli d'une répétition, copies d'un fichier mis de côté, bornes du rapport) | à relire avec le code |
| Journal commun (dans l'interface commune) | 2026-12-10 | 5 : les précisions venues du code de l'écrivain (§2 : plantage écrit par un fil à part ; noms demandés sur le fil « journal » ; liens ; §5) | relu avec le code (sécurité) : livrable après corrections |
| Journal commun (dans l'interface commune) | 2026-12-10 | 6 : ces corrections (§2 : dernière ligne abîmée, fichier tenu ailleurs, droits plus grands, noms lents, rafale de plantages, rapport relu dans les fichiers ; §5 : deux verrous ; §7 : `journal-adopte`) | contre-vérification (sécurité) : livrable, un dernier passage |
| Journal commun (dans l'interface commune) | 2026-12-10 | 7 : ce passage (§2 : erreurs sur plusieurs lignes, registre, petit recul de l'heure, noms jamais connus, arrêt pendant l'attente d'un nom lent, fin abîmée tenue ailleurs) | l'Atelier Master : accord |
| Journal commun (dans l'interface commune) | 2026-12-11 | 8 : le premier retour d'un projet (§2 : un plantage rattrapé ne perd plus rien et ne double pas un ordre ; un nombre de six chiffres se cache) | relu avec le code, puis par l'Atelier Master : accord |
| Journal commun (dans l'interface commune) | 2026-12-11 | 9 : la marque d'un numéro (§2 : `#numéro-…`) | à relire avec le code |
| Journal commun (dans l'interface commune) | 2026-12-11 | 10 : un message de plantage composé pendant la marche n'est plus écrit (§2, signalé par un projet) | à relire avec le code |
| Journal commun (dans l'interface commune) | 2026-12-11 | 11 : aucun nom n'est plus demandé au réseau (§2, « Bord Windows », signalé par un projet) | à relire avec le code |
| Journal commun (dans l'interface commune) | 2026-12-12 | 12 : l'audit du 12 déc. (§2 : Tenue dit aussi ce qui suit l'ouverture et l'effacement ; toute attente se mesure à l'horloge du bord ; les noms lents ne servent qu'aux essais ; §5, §6 : le verrou et le rôle des fils du crochet de plantage ; §9 : quatre crates ; §11 : une donnée privée de plus) | à relire avec le code |

## 1. L'idée en trois phrases

Chaque logiciel du propriétaire note ce qui lui arrive dans un fichier, son journal, pour qu'on
puisse comprendre une panne. Cette pièce tient ce fichier à leur place, pour tous de la même
façon : taille bornée, rien de privé dedans, jamais de ralentissement du logiciel. Un bouton
« Signaler un problème » en prépare un extrait que l'utilisateur relit en entier avant d'en faire
ce qu'il veut : rien ne part tout seul.

Elle ne fait **pas** : aucun envoi en ligne, aucun serveur, aucune adresse de contact. Ce serait
une nouvelle décision du propriétaire ; le §11 dit où cela se brancherait.

## 2. Les blocs

Cinq blocs purs (ils calculent, sans toucher au PC : on les essaie avec des lignes inventées) et
trois blocs du bord (ils touchent à Windows ou au disque).

### Nettoyage (pur)
- **Rôle** : remplacer dans une ligne tout ce qui mènerait à l'utilisateur ou à son matériel.
- **Ne fait pas** : écrire ; décider si une ligne est utile. Il ne dispense pas un projet de sa
  discipline : ne jamais noter un titre, un texte dicté, un mot de passe.
- **Entrées / sorties** : un message, les noms à cacher et le sel → le message nettoyé.
- **Touche le système ?** : non.
- **Test sans matériel** : un tableau de lignes inventées, et des lignes tirées au hasard (« rien
  de ce qui devait disparaître ne survit », « nettoyer deux fois ne change plus rien », sauf de
  rares lignes dites dans `docs/SECURITE.md`, « Ce qui n'est pas couvert », « aucune ligne ne fait
  planter ni traîner »).

Il retire d'abord les lettres qu'on ne voit pas (elles couperaient un nom en deux). Puis **il repère
tout, et remplace ensuite, en une fois** :
1. chaque règle lit seule le texte d'origine, et dit les morceaux qu'elle y reconnaît ;
2. les morceaux qui se chevauchent sont réunis en un seul, sous la marque du premier commencé ;
3. tout est remplacé d'un coup.

Donc **tout ce qu'une règle reconnaît est caché**, quoi que trouvent les autres : aucune ne peut
découvrir la fin d'une donnée qu'une autre aurait entamée. Le texte obtenu repasse par les règles
jusqu'à ce que rien ne change (4 passages au plus) : cela ne peut que cacher davantage. Trois
exceptions : un mot qui annonce un numéro, quand il n'est qu'un morceau d'un nom déjà repéré
(`D:\Série : accès refusé`), laisse lire l'erreur qui suit, sauf si ses trois premiers mots, ou ce qui
suit leur signe, ressemblent à un numéro ;
rien ne commence dans une marque que le texte d'origine écrivait déjà (`C:\… Zorglub\x`,
`#numéro-1a2b3c\Zorglub\x` et, en partie, une donnée collée à un dossier du profil,
`%USERPROFILE%zorglub@example.com`, restent lisibles : un logiciel n'écrit pas lui-même nos marques ; les
trois cas, en entier : `docs/SECURITE.md`, « Ce qui n'est pas couvert ») ; et
la fin d'une donnée qui commence dans une autre de la même sorte, à plus de 1 024 lettres de la fin de
celle-ci (`RELUES`), reste lisible.
**Puis** seulement la ligne trop longue est coupée.

| Reconnu | Devient | Vient de |
|---|---|---|
| identifiants d'appareils Windows (`\\?\hid#…`, `usb#`, `bthenum`, `bthle`, `swd\`, `display\`, `monitor\`, `acpi\`, `root\`… ; `\\.\DISPLAY1`, le même partout, reste) | `VID:PID#numéro-empreinte`, ou `#numéro-empreinte` | PowerPeek |
| chemins réseau (`\\serveur\partage`, `//serveur/partage`) | `<réseau>` | PowerPeek, élargi |
| dossiers du profil **et tout ce qui les suit**, toutes écritures (casse, `/`, `\\` doublés, noms courts, accents) | `%USERPROFILE%\…`, `%LOCALAPPDATA%\…` | Vocalis et PowerPeek |
| tout autre chemin (hors des formes de `docs/SECURITE.md`, « Ce qui n'est pas couvert ») ; un chemin sans lecteur (un mot à deux `\` ou plus, ceux d'un retour à la ligne cité, `\n`, à part ; `~\`, `~/`, ou l'un des dossiers d'Unix de `RACINES`, `/mnt/`, `/run/`, `/tmp/`, `/var/`…) ; une clé du registre | `X:\…` ; `<chemin>` ; `HKCU\<chemin>` | PowerPeek ; nouveau |
| adresses : Web, e-mail, IPv4, IPv6, matérielles (Bluetooth, réseau, écritures courantes) | `<adresse>` | PowerPeek, élargi |
| numéros annoncés (les mots de `ANNONCEURS` : `série`, `serial`, `SN`, `S/N`, `S.N.`… toujours ; `clé`, `key`, `numéro`, `number`, `N°`, `Service Tag`… suivis d'un signe, de mots puis d'un signe, ou d'un blanc et de morceaux qui ressemblent à un numéro ; un chiffre collé derrière tout annonceur, pesé par la règle des morceaux, `n°12345678`, `Serial7XYZ1234`, et une lettre collée derrière un annonceur écrit avec un signe, `N°ABC123` ; un point, un tiret, un souligné ou une ouverture derrière lui valent un blanc, sans exception, `numéro-12345678`, `n°(12345678)`, `S/N. ABCDEFGH` ; fermés par un guillemet ou une parenthèse, `«série» :`, `‹série› :`, `(série)`, et ce qui est collé derrière pesé comme collé au mot, `[SN]7XYZ1234` ; fermés par `}` ou `*` si la suite annonce, `{serial}: …`, `**Serial**: …` ; au bout de la case d'un tableau, dont la suivante est la valeur, `| Serial | … |` ; en tête d'une liste, leur signe compris dans leurs guillemets, `["SN:", "…"]` : `entourage.rs` et `numeros/derriere.rs` ; échappés ou mal lus compris, sauf un mot de moins de `MAL_LU_MIN` lettres) : **tout le champ** qui suit le mot annonceur, jusqu'à la fin de la ligne, `;`, `|` (sauf collés entre deux lettres ou chiffres), ce qui ferme la valeur (derrière la virgule d'une liste, tout un groupe : `groupes.rs`), ou le mot annonceur suivant s'il est derrière un blanc ou annonce la ligne d'après ; seul au bout de sa ligne, toute la ligne non vide qui suit ; numéro de compte Windows (SID), suites hexadécimales d'au moins `HEXA_MIN` chiffres (sauf une empreinte déjà posée) | `#numéro-empreinte` : « #481516 » tout court peut être un vrai numéro, et n'est pas pris pour une empreinte | PowerPeek, élargi |
| nom de session, nom du PC et de son domaine, noms donnés par le logiciel (256 au plus, ceux du PC à part), même aux accents mal lus (`\u00e9`, `%C3%A9`, `Ã©`, `�`) : mot entier (avant et après, ni lettre ni chiffre : `nom-pc` et `nom_x` comptent), dès 3 lettres, ou 6 chiffres pour un nombre seul | `<nom#empreinte>` : deux noms restent distincts | nouveau |

L'**empreinte** est un court code à la place d'un nom ; le **sel**, un nombre tiré au hasard à
l'installation, y entre. Grâce à lui, un nom ne se devine pas en l'essayant, et le même appareil
n'a pas le même code sur deux PC. Dans le doute, le nettoyage remplace : un numéro de version à
quatre nombres peut passer pour une adresse. Un nom trop courant (`user`, `admin`, `utilisateur`…)
n'est pas caché. Ce qu'il ne voit pas, et qui reste à la discipline de chaque projet :
`journal/LISEZ-MOI.md`.

### Forme (pur)
- **Rôle** : composer la ligne, `AAAA-MM-JJ HH:MM:SS,mmm [NIVEAU] auteur : message`, sur une seule
  ligne (les retours deviennent ` / `), 16 000 caractères au plus ; et la relire : une ligne qu'elle
  ne sait pas relire n'est pas à nous.
- **Ne fait pas** : lire l'heure (on la lui donne).
- **Entrées / sorties** : heure, niveau (info, attention, erreur), auteur (un nom fixe du code),
  message → la ligne ; une ligne → ses morceaux, ou « inconnue ».
- **Touche le système ?** : non.
- **Test sans matériel** : des lignes inventées, composées puis relues.

### Répétitions (pur)
- **Rôle** : une même erreur n'est écrite qu'une fois ; les suivantes sont comptées, puis dites en
  une ligne (« répété 37 fois ») au bout de 10 min, puis 20, 40… jusqu'à 6 h, et à l'arrêt.
- **Ne fait pas** : retenir une information ordinaire : attentions et erreurs seulement.
- **Entrées / sorties** : message nettoyé, temps qui passe → écrire, compter, ou un bilan. Deux
  messages qui diffèrent d'un chiffre sont deux messages. 64 au plus : le plus vieux dit son compte
  avant d'être oublié (celui qu'on n'a plus vu depuis le plus longtemps) ; un message muet pendant
  6 h est oublié aussi : s'il revient, il est écrit de nouveau. Les plantages : dix par minute, les
  suivants comptés.
- **Touche le système ?** : non (le temps lui est donné ; une heure qui recule ne le trouble pas).
- **Test sans matériel** : une suite de messages à des temps inventés.

### Tenue (pur)
- **Rôle** : décider de ce qu'on fait des fichiers : tourner, continuer, compter les pertes, mettre
  de côté un fichier qui n'est pas à nous, reprendre une dernière ligne abîmée, effacer le détaillé, déclarer ou retirer la déclaration
  (le contrat `JOURNAUX_PARTAGES` de KVMSoft, dans sa version `VERSION`, **tel quel** :
  `{"version":…,"journal":"<chemin complet>"}`, dans le dossier `DOSSIER` ; les deux constantes
  sont dans `journal/coeur/src/tenue/declaration.rs`, et nulle part ailleurs).
- **Ne fait pas** : toucher au disque ; changer le contrat.
- **Entrées / sorties** : tailles, lignes reconnues ou non, détaillé ou non, installé ou non,
  déclaration déjà là → ce qu'il faut faire. Après l'ouverture (ou « Effacer »), ce que l'écrivain
  en retient : le journal est-il à nous (on peut le déclarer), à rouvrir (pas lu : il ne tourne
  pas d'ici là), l'adoption à noter, le détaillé à effacer encore. Elle ne retire jamais la déclaration d'un autre
  dossier ; elle la retire quand le détaillé est allumé, comme le contrat le dit. Un fichier mis de
  côté emporte ses copies (effacées) : elles n'ont pas été nettoyées non plus.
- **Touche le système ?** : non.
- **Test sans matériel** : un cas par ligne de tableau ; le lecteur strict de KVMSoft, repris comme
  essai croisé.

### Rapport (pur)
- **Rôle** : le texte de « Signaler un problème » : nom et version du logiciel, version de Windows
  (« Windows 11 », sans modèle ni nom de PC), ce que l'utilisateur a décrit (nettoyé aussi), les
  200 dernières lignes ordinaires.
- **Ne fait pas** : reprendre une ligne détaillée (il n'en reçoit jamais), une ancienne copie, ou
  une ligne que Forme ne sait pas relire.
- **Entrées / sorties** : lignes (ou « le journal n'a pas pu être relu »), description, versions, noms
  à cacher, sel → un texte. Chaque ligne repasse au nettoyage. **L'heure devient le temps écoulé**
  depuis la première ligne (« +00:12:31 ») ; après plus d'une heure de silence, ou une heure qui
  recule d'une minute ou plus, il dit « (plus tard) » et repart de zéro : une nuit ne se chiffre pas. Les dates, les heures
  et les fuseaux cités dans un message (ou dans la description) sont masqués. Une ligne est coupée à 2 000 caractères :
  l'utilisateur doit pouvoir tout relire.
- **Touche le système ?** : non.
- **Test sans matériel** : un journal inventé, plein de données privées inventées : aucune ne sort.

### Écrivain (bord : le disque)
- **Rôle** : tenir les fichiers, le sel et la déclaration. Le logiciel dépose son message et repart aussitôt ; un fil à part
  le nettoie et l'écrit. Au-delà de 1 Mio, le journal devient l'ancienne copie (1 ou 2 gardées) et
  un neuf commence.
- **Ne fait pas** : faire attendre le logiciel ; décider (Tenue le fait).
- **Entrées / sorties** : messages → fichiers ; les 200 dernières lignes ordinaires, relues dans le
  journal (et sa première copie) au moment du rapport : celles d'avant un plantage y sont, celles
  qu'un autre lancement vient d'effacer n'y sont plus.
- **Touche le système ?** : oui, le disque.
- **Test sans matériel** : un dossier d'essai ; un disque qui refuse ou qui traîne (imité).

| Cas difficile | Ce qui se passe |
|---|---|
| trop de messages en attente (512) | comptés, puis « n lignes perdues » |
| le fichier ne peut pas être tourné | on continue dedans jusqu'à 2 Mio en réessayant, puis on compte les pertes |
| plantage | un crochet (un geste appelé par Rust au plantage, posé par la pièce **avant** celui de l'interface commune, qui garde le sien) fait écrire **par un fil à part**, attendu 1 s au plus (un disque bloqué ne retient pas le logiciel, et un défaut du journal pendant le plantage n'arrête pas tout net), d'abord les messages en attente **avant le premier ordre** (une ligne notée après « Effacer » ne doit pas être écrite avant), puis « plantage, fichier:ligne, message ». Le message n'est écrit que s'il est **fixe** (écrit d'avance dans le code), et sans les textes cités ; composé pendant la marche, il peut contenir un texte de l'utilisateur : « message non noté », seul le lieu reste. Tout passe au nettoyage, comme le reste. Les noms à cacher pas obtenus en 200 ms : il n'écrit que « plantage, fichier:ligne », sans message, et dit combien de lignes attendent : elles restent dans la file, pour le fil « journal », car un plantage rattrapé n'arrête pas le logiciel. Tant qu'il écrit, le journal n'est pas « vidé », et un ordre l'attend (1 s au plus). Au-delà de dix par minute, ils sont comptés, puis dits en une ligne |
| coupure de courant : la dernière ligne est coupée, ou remplie de zéros | elle est ignorée à la lecture, et retirée avant la ligne suivante ; dans un fichier qui n'est pas à nous, elle est finie. Si un autre programme la tient, on réessaie une fois par minute, et les lignes d'ici là sont comptées perdues |
| le journal ne peut pas être lu (tenu par un antivirus) | ni mis de côté, ni tourné, ni déclaré, et ses copies restent : on y ajoute ses lignes, et on réessaie chaque minute |
| les noms à cacher se font attendre | rien ne s'écrit avant les premiers ; un nom lent (aucun aujourd'hui : ce cas ne sert qu'aux essais, `docs/DECISIONS.md`), demandé en dernier, est attendu 2 s : au-delà, on écrit, on le note, et il est caché dès qu'il arrive. À l'arrêt, 100 ms, puis on écrit avec les premiers ; sans eux, « n lignes perdues » seulement. Jamais connus (un plantage), aucun message ne s'écrit, mais les ordres (effacer, détaillé, déclaration) sont suivis |
| logiciel lancé en administrateur, ou service de Windows | le journal refuse de s'ouvrir : le logiciel continue sans lui |
| le fil « journal » est mort | relancé, une seule fois ; mort encore, les messages sont comptés perdus. Jamais d'écriture sur place : un disque qui traîne ferait attendre le logiciel |
| arrêt | messages en attente et bilans écrits, 200 ms au plus |
| second lancement, programme d'appoint | le journal s'ouvre toujours en « ajout seul » : il ajoute ses lignes, sans tourner, mettre de côté ni déclarer. Le logiciel l'élève au rang de principal une fois sûr d'être seul |
| le principal tourne le fichier pendant qu'un autre y écrit | l'autre le rouvre au plus tard 64 lignes après, et continue dans le neuf : ces lignes sont dans la copie, pas perdues |
| deux lancements commencent le fichier en même temps | celui qui le commence le tient seul le temps de sa première ligne ; l'autre attend, 1 s au plus |
| un lien à la place du dossier du logiciel ou d'un de ses fichiers | rien n'est écrit, lu ni effacé là où il mène ; les lignes sont comptées perdues. Un lien à la place du journal est mis de côté, lui |
| ancienne version relancée, qui écrit ses lignes à elle | vue à l'ouverture suivante : une seule ligne **entière** inconnue, et le fichier est mis de côté, jamais déclaré ni repris |

**Aucun message n'atteint le disque sans passer au Nettoyage**, par quelque chemin que ce soit : la
file, le plantage, l'arrêt, le mode détaillé, l'ajout seul (la première ligne et les comptes, textes du
code, à part). Dans le code, la seule fonction qui écrit
n'accepte qu'un message nettoyé, un type que seul le Nettoyage sait fabriquer.

### Bord Windows
- **Rôle** : donner l'heure, les dossiers et noms à cacher, la version de Windows, le hasard du
  sel, le dossier des déclarations, et si le programme a plus de droits que l'utilisateur. Rien
  d'autre ne lit l'horloge : une attente bornée (un verrou, un fil, les noms) se mesure au temps
  écoulé qu'il donne, et la date d'un fichier à ses secondes. Les noms
  sont demandés sur un fil passager. **Tout se lit sur ce PC** : le nom affiché de l'utilisateur
  vient de ce que Windows garde pour son écran de connexion ; aucune DLL du réseau n'est importée
  (un essai le vérifie), car un logiciel peut promettre « rien en ligne ».
- **Ne fait pas** : décider. La désinstallation reste à l'installateur de chaque logiciel.
- **Entrées / sorties** : questions → valeurs.
- **Touche le système ?** : oui.
- **Test sans matériel** : ses valeurs s'imposent dans un essai.

### Fenêtre « Signaler un problème » (dans l'interface commune)
- **Rôle** : deux écrans. Le premier demande « Que s'est-il passé ? ». Le second montre le rapport
  **en entier**, où l'utilisateur retire ce qu'il veut, avec « Copier », « Enregistrer… » et
  « Fermer ». « Copier » dit à Windows de ne garder ce texte ni dans l'historique du
  presse-papiers ni en ligne : sinon une simple copie partirait toute seule.
- **Ne fait pas** : envoyer, ouvrir un courriel ou une page ; connaître le journal : elle donne une
  description et reçoit un texte.
- **Entrées / sorties** : la description → le texte → le presse-papiers ou un fichier choisi, tel
  qu'à l'écran. Un refus se dit sous le bouton. Le nom proposé ne porte ni date ni nom.
- **Touche le système ?** : oui (fenêtre, presse-papiers, fichier).
- **Test sans matériel** : le dessin sans fenêtre de l'interface commune ; les marques du
  presse-papiers.

## 3. Le tableau des flux (il fait foi)

| De | Vers | Ce qui circule | Sens / déclencheur |
|---|---|---|---|
| Logiciel | Écrivain | niveau, auteur, message (et l'heure, si elle vient d'un autre programme) | chaque chose à noter ; ne bloque jamais |
| Logiciel | Écrivain | message détaillé, par une entrée à part | en mode détaillé seulement |
| Logiciel | Écrivain | noms à cacher en plus (la liste ne fait que s'allonger) | à l'ouverture, puis à chaque nouveau nom |
| Logiciel | Écrivain | principal, détaillé (jusqu'à quelle heure), effacer, arrêt | démarrage, réglages, fin |
| Bord Windows | Écrivain | heure, dossiers et noms, hasard du sel | à l'ouverture ; l'heure à chaque message |
| Écrivain | Nettoyage | message, noms, sel → message nettoyé | chaque message, sur le fil « journal » |
| Écrivain | Répétitions | message nettoyé, temps → écrire, compter, bilan | chaque attention ou erreur ; chaque minute ; à l'arrêt |
| Écrivain | Forme | heure, niveau, auteur, message → la ligne ; et l'inverse | chaque ligne écrite ; à l'ouverture |
| Écrivain | Tenue | état des fichiers → que faire | à l'ouverture, avant chaque écriture, à chaque réglage |
| Fenêtre | Logiciel | la description | fin du premier écran |
| Logiciel | Rapport | description, versions, noms et sel (du bord), dernières lignes (relues dans les fichiers) → le texte | aussitôt, jamais sur le fil des fenêtres |
| Rapport | Nettoyage | chaque ligne, la description | pendant la préparation |
| Rapport | Forme | chaque ligne → ses morceaux | pendant la préparation |
| Logiciel | Fenêtre | le texte du rapport | second écran |

## 4. Le schéma

```mermaid
flowchart LR
    L[Logiciel] -->|message, réglages| E[Écrivain]
    W[Bord Windows] -->|heure, noms, hasard| E
    E <--> N[Nettoyage]
    E <--> R[Répétitions]
    E <--> F[Forme]
    E <--> T[Tenue]
    L <-->|description, texte| P[Rapport]
    P <--> N
    P <--> F
    S[Fenêtre Signaler] -->|description| L
    L -->|texte| S
```

La façade relit elle-même les dernières lignes dans les fichiers, et prend les valeurs du bord,
pour les donner au rapport.

## 5. Les fils

Un seul fil de plus par logiciel, « journal » (et, un instant, celui qui demande à Windows les noms
à cacher, ou celui qui écrit un plantage) : il nettoie, compose et écrit, et se réveille chaque
minute pour les bilans. Les autres coupent un message trop long (64 Kio, à un espace), prennent
l'heure et déposent. La file est une liste **sous un verrou** (et non un canal de messages), pour que
le crochet de plantage puisse la vider. Deux verrous dans chaque journal, tenus le temps d'une
copie, jamais pendant une écriture : la file, les noms à cacher. Un troisième, global, ne sert qu'à
poser le crochet de plantage (§6).

## 6. Où vit l'état

Dans l'Écrivain seul : la file, les répétitions en cours, les lignes perdues, les noms à cacher.
Aucun état global : le logiciel garde son `Journal` et le donne à qui en a besoin. Il garde aussi
l'heure d'allumage du détaillé dans ses réglages, comme aujourd'hui.

**L'exception : le crochet de plantage.** Rust n'en tient qu'un pour tout le programme, et
l'appelle sans paramètre ; deux états globaux le servent, commentés `// ÉTAT GLOBAL`
(`journal/src/plantage.rs`), et ne gardent ni message ni nom :
- `UN_A_LA_FOIS`, le verrou qui le pose : deux journaux ouverts en même temps ne doivent pas se
  faire perdre l'un l'autre (prendre l'ancien crochet et poser le neuf ne se font pas d'un coup) ;
- `CE_FIL`, le rôle de chaque fil, un par fil : le crochet doit savoir si c'est le fil « journal »
  qui plante (il n'attend pas qu'il finisse) ou celui qui écrit un plantage (il n'insiste pas).

## 7. Les fichiers écrits

Dans le dossier de données du logiciel, aux noms qu'il donne (`log.txt` pour PowerPeek,
`vocalis.log` pour Vocalis : le contrat y tient).

| Fichier | Rôle | Version du format | Écrit par | Si plus récent ou abîmé |
|---|---|---|---|---|
| `<nom>` | le journal ; première ligne : « Journal de <logiciel>, format 1 » | 1 | Écrivain | autre première ligne, ou une ligne entière inconnue : mis de côté en `<nom>-ancien` (un seul : il remplace le précédent), jamais déclaré ni repris |
| ses copies (1 ou 2) | les journaux d'avant | 1 | Écrivain | la première, relue pour le rapport si elle est à nous ; sinon ignorée |
| `<nom>-detaille` | mode détaillé : 1 Mio, sans copie, 24 h au plus | 1 | Écrivain | effacé à l'extinction, et à l'ouverture si le mode est éteint ; **jamais déclaré, jamais dans un rapport** |
| `journal-sel` | le sel | 1 | Écrivain | refait au hasard (sauf tenu par un autre programme : un sel d'un jour) |
| `journal-adopte` | les copies d'avant l'adoption sont effacées | 1 | Écrivain (principal) | jamais lu : seule sa présence compte |
| `<DOSSIER>\<logiciel>.json` | la déclaration, si le logiciel en veut une ; `DOSSIER` (`tenue/declaration.rs`) est le seul endroit où le nom du dossier est écrit | `VERSION` (contrat KVMSoft) | Écrivain | remplacée d'un coup |
| le rapport | là où l'utilisateur le veut | — | Fenêtre | — |

`<nom>-ancien`, et les copies d'avant l'adoption, peuvent contenir des lignes **jamais nettoyées** :
ils restent sur le PC. `<nom>-ancien` est effacé 30 jours après sa mise de côté (à l'ouverture
suivante) ; les copies d'avant l'adoption sont effacées par le premier lancement principal. « Effacer » emporte
tout : journal, copies, `<nom>-ancien`, détaillé.

Le détaillé a **son fichier et son entrée à part** : ses lignes n'entrent ni dans le journal, ni
dans les dernières lignes. « Les lignes détaillées ne partent jamais » tient ainsi sans aucun tri.

## 8. Les erreurs

Le journal ne dérange jamais : disque plein, dossier refusé, fichier tenu → il compte les lignes
perdues, le dit dès qu'il peut, et le logiciel n'en sait rien. La fenêtre, elle, dit un refus sous
le bouton. Rien n'est fatal.

## 9. Bloc → dossier ou crate

Dans le dépôt de l'interface commune (licence MIT, déjà prise par tous les projets), qui devient un
espace de travail à quatre crates (l'interface commune et son cœur `ic-coeur`, le journal et son
cœur). Les outils communs ne conviennent pas : on les emploie comme
programmes, jamais comme dépendance.

| Bloc | Dossier ou crate | Pur (sans système) ? | Dépendances autorisées |
|---|---|---|---|
| Nettoyage, Forme, Répétitions, Tenue, Rapport | `journal/coeur` | oui (`unsafe` et disque interdits) | aucune |
| Écrivain, Bord Windows | `journal` | non | `journal/coeur`, `windows` |
| Fenêtre « Signaler » | `interface-commune` (`src/signaler.rs`) | non | egui et `windows`, déjà là ; pas `journal` |

Un programme sans fenêtre (un moteur) prend `journal` seul, sans egui. Jamais un service, ni un
programme lancé en administrateur (§2).

## 10. Le vocabulaire

| Mot | Nom dans le code | Nom à l'écran | Ce que c'est |
|---|---|---|---|
| journal | `Journal` | « journal » | ce que le logiciel tient pour noter |
| ligne | `LigneDuJournal` | — | une chose notée, sur une seule ligne |
| réglages | `ReglagesDuJournal` | — | ce que le logiciel donne à l'ouverture : son nom, sa version, le dossier, les fichiers |
| niveau | `NiveauDeLigne` | — | info, attention ou erreur |
| auteur | `auteur` | — | la partie du logiciel qui note |
| détaillé | `detaille` | « journal détaillé » | le mode qui note davantage, dans son fichier à part |
| principal | `devenir_principal` | — | le seul lancement qui a le droit de tourner et de déclarer |
| nettoyer | `nettoyer` | — | retirer le privé d'un message |
| noms à cacher | `Caches` | — | ce que le nettoyage doit remplacer |
| empreinte, sel | `empreinte`, `Sel` | — | le code à la place d'un nom, et le hasard qu'on y met |
| marque | `MARQUES`, `marques::numero`, `marques::nom` | — | ce que le nettoyage écrit à la place d'une donnée privée : `<adresse>`, `<réseau>`, `<chemin>`, `%USERPROFILE%`, `C:\…`, ou une empreinte (`#numéro-1a2b3c`, `<nom#1a2b3c>`). Reconnue, elle passe telle quelle au nettoyage suivant, sauf mêlée à autre chose dans un champ annoncé |
| tourner | `tourner` | — | commencer un fichier neuf, garder l'ancien |
| perdue | `perdues` | — | une ligne qui n'a pas pu être écrite, comptée |
| répétition | `Repetitions` | — | la même erreur, encore |
| déclaration | `declaration` | — | le fichier qui dit où est le journal (contrat KVMSoft) |
| rapport | `Rapport` | « Signaler un problème » | l'extrait que l'utilisateur relit |

## 11. Les changements types

| Changement probable | Blocs touchés | Fichiers à toucher | Essai qui le prouve |
|---|---|---|---|
| une donnée privée de plus à reconnaître | Nettoyage | sa règle : son fichier sous `journal/coeur/src/nettoyage/`, sa place dans `REGLES` (`journal/coeur/src/nettoyage.rs`), et sa marque dans `MARQUES` (`journal/coeur/src/nettoyage/marques.rs`) si elle en pose une neuve ; son tableau d'essais : son fichier sous `journal/coeur/tests/essais/`, et son `mod` dans `journal/coeur/tests/essais/main.rs` ; ses déclencheurs dans `DECLENCHEURS` (`journal/coeur/tests/essais/proprietes.rs`) | la ligne inventée (`verifier`, `journal/coeur/tests/essais/main.rs`) ; la donnée et ce qui ne doit pas en rester, dans la liste `SEULES` (`journal/coeur/tests/essais/formes.rs`), collée derrière tous les débuts ; et « rien ne survit » (les propriétés de `journal/coeur/tests/essais/proprietes.rs`). Un oubli ne passe pas en silence : une règle hors de `REGLES` ne sert à rien, le compilateur le dit ; une marque neuve non déclarée est reprise au second nettoyage, `verifier` le voit ; un fichier d'essais sans son `mod` fait échouer `chaque_fichier_d_essais_est_compile` (une garde dans chaque paquet : `journal/coeur/tests/essais/compiles.rs`, `journal/tests/essais/compiles.rs`) ; une règle (la fonction `ici` de son module) sans ses déclencheurs dans `DECLENCHEURS` (ce que le générateur `piege()` tire au hasard) fait échouer `chaque_regle_est_tiree` ; une règle sans donnée à elle dans `SEULES` fait échouer `chaque_regle_a_sa_donnee_dans_la_liste` (`journal/coeur/src/nettoyage/essais.rs`) |
| un mot de plus qui annonce un numéro (« licence : »…) | Nettoyage | `journal/coeur/src/nettoyage/numeros.rs` : une ligne de plus dans la table `ANNONCEURS`, et nulle part ailleurs ; dans `SECRETS` s'il n'annonce que dans le nom d'une option (`--token`). Sa forme y est écrite : le mot plié (un blanc y vaut un blanc, un tiret, un point, un souligné, ou rien) ; collé derrière un autre mot jamais, avec un signe seulement, ou toujours (`Colle`) ; s'il est aussi un mot ordinaire (`signe`), il n'annonce que suivi d'un signe, de `MOTS_MAX` mots puis d'un signe, ou d'un blanc et de morceaux qui ressemblent à un numéro (`ressemble_a_un_numero` : `MORCEAUX`, `MORCEAU_MIN`, `CHIFFRES_MIN`). Un chiffre collé derrière lui (`n°12345678`, `Serial7XYZ1234`) se pèse sans rien de plus, par la règle des morceaux ; une lettre collée aussi, s'il est écrit avec un signe (`N°ABC123` : `ecrit_avec_un_signe`). Un point, un tiret, un souligné ou ce qui ouvre une valeur (`SEPARE_LA_VALEUR`) valent un blanc, sans exception : un mot ordinaire y pèse sa valeur, un annonceur qui annonce toujours y cache tout (`S/N. ABCDEFGH`). Fermé par un guillemet ou une parenthèse (`FERMANTS` : `«série» : …`, `‘serial’: …`, `(série) …`), il annonce sans rien de plus, et ce qui est collé derrière le fermant se pèse comme collé au mot (`[SN]7XYZ1234`). Écrit échappé ou mal lu, il est reconnu sans rien de plus (`mot_ecrit`), s'il a au moins `MAL_LU_MIN` lettres. L'ordre compte : un mot qui en prolonge un autre passe avant lui (« seriennummer » avant « serie »). Le principe ne change pas : **un mot annonceur cache tout son champ**, jusqu'à la fin de la ligne, `;`, `|`, ce qui ferme la valeur ouverte, ou le mot annonceur suivant s'il est derrière un blanc ou annonce la ligne d'après ; on cache trop plutôt que pas assez, et une phrase ordinaire derrière lui part aussi (le prix, écrit dans `docs/SECURITE.md`) | son essai exact dans `journal/coeur/tests/essais/numeros.rs`. **Les propriétés le tirent sans rien de plus** : elles lisent la table `ANNONCEURS` elle-même (rendue visible pour cela, `journal_commun_coeur::nettoyage::ANNONCEURS`) et en font les formes (`formes`, `journal/coeur/tests/essais/proprietes.rs` : chaque écriture du mot, suivie d'un signe, d'un blanc, d'un tiret, d'un souligné ou d'un point, de mots puis d'un signe, entre guillemets ou parenthèses, fermée puis suivie d'un chiffre collé, seule au bout de sa ligne, suivie d'un chiffre collé, d'une ouverture collée s'il est un mot ordinaire, d'une lettre collée s'il est écrit avec un signe, collée derrière un mot selon sa forme), que tire `un_champ_annonce_ne_survit_pas` ; `chaque_annonceur_a_ses_formes` vérifie que chacune annonce. S'il est aussi un mot ordinaire, `un_mot_ordinaire_laisse_la_phrase` le tire de la table, lui aussi ; une phrase où il reste lisible va dans `LISIBLES`. Un oubli ne passe plus en silence : aucune liste à recopier. Reste à la main : si les valeurs tirées au hasard peuvent l'écrire, ôter une de ses lettres de `LETTRE_DE_VALEUR` (sinon la propriété échoue, son champ coupé par lui) |
| un logiciel de plus | aucun | son code seulement | ses essais |
| l'envoi en ligne, si le propriétaire le décide un jour | Fenêtre (un bouton de plus) | `src/signaler.rs`, à la racine de l'interface commune ; l'envoi lui-même dans une pièce nouvelle | aucun envoi sans clic |
| un contrat de déclaration version 2 | Tenue | un fichier : `journal/coeur/src/tenue/declaration.rs` (`VERSION`, et `DOSSIER` s'il change) ; le bord Windows (`journal/src/bord/ce_pc.rs`), le programme d'essai (`journal/programme-d-essai/scenes.rs`) et les essais prennent `DOSSIER` | l'essai croisé (`journal/coeur/tests/essais/declaration.rs`, avec le lecteur de `journal/coeur/tests/essais/lecteur_kvmsoft.rs`) |

## 12. Les doutes

| Doute | Mon avis | Qui tranche |
|---|---|---|
| Heure du fichier | **tranché** : heure locale pour tous, KVMSoft compris ; temps écoulé seulement dans le rapport | l'Atelier Master (10 déc.) |
| Noms des PC chez KVMSoft | **tranché** : un rôle (« ce PC », « l'autre PC ») plutôt qu'une empreinte, car ses deux journaux se lisent côte à côte ; lui demander quand il aura livré, il peut proposer mieux | l'Atelier Master (10 déc.) |
| Le nettoyage cache trop et gêne un dépannage | on le verra au premier projet ; une règle se resserre avec son essai | l'Atelier |

**L'ordre d'adoption**, quand KVMSoft aura livré ses journaux partagés : PowerPeek (le plus proche),
Vocalis, KVMSoft ; chacun par son Atelier. Les branches en cours sur les journaux (PowerPeek,
KVMSoft) entrent dans leur projet avant l'adoption. À prévoir chez chacun :
- **PowerPeek** : ses 24 octets bruts d'appareil, en mode normal, passent en détaillé (un numéro de
  série peut s'y trouver), sans perdre leur usage : comprendre à distance un niveau faux ; son filtre de plantage Windows écrit par le chemin du fichier.
- **Vocalis** : ses traces d'erreur tiennent sur une ligne ; les lignes de ses autres programmes
  entrent par « heure donnée » ; sa reconnaissance des anciennes lignes est reprise par la pièce.
- **KVMSoft** : sa page des journaux cherche « UTC » dans la ligne ; son service garde son journal à
  part (la pièce refuse de s'y ouvrir).
