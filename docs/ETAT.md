# État

- **Version** : 0.1.0 publiée sur `main` (dépôt privé). La branche `manques-projets` ajoute ce
  qui manquait aux projets (pas encore fusionnée, numéro de version inchangé : c'est à
  l'Atelier de le choisir).
- **Fait sur `main`** : thème Windows 11, icône près de l'horloge, volet préparé au repos,
  petit menu, squelette des Paramètres, contrôles des polices, exemple.
- Plus ancien (`manques-kvmsoft`, `kvmsoft-sonde`, `claude/ic-double-clic`,
  `correctif/case-debranchee`) : `docs/HISTORIQUE.md`.
- **Fait sur `manques-projets`** :
  - plusieurs fenêtres dans la seule boucle de la bibliothèque (`autres_fenetres`), les
    Paramètres compris ;
  - les Paramètres au dessin de PowerPeek, en français ou en anglais (`textes`), et seuls
    (trait `Reglages`) ;
  - les fenêtres toutes faites (`toutes_faites`) : fenêtre simple et fenêtre de lecture ;
  - les petits manques de Vocalis : cartes propres dans Général, « Choisir… » masquable,
    point d'alerte, champ de raccourci, notification qui rend une action, icône sans variable
    globale ;
  - les avis MIT des crates sans fichier de licence (`docs/LICENCES.md`) ;
  - le même volet et le même petit menu pour tous : briques toutes faites, mesures communes
    (`mesures`) ;
  - les manques de KVMSoft : messages Windows sur la boucle commune, notifications à trois
    niveaux, icône selon l'état, pages communes plus complètes (cartes propres partout,
    démarrage grisé, recherches coupées, « Automatique », licences, « Annuler » en groupe),
    fenêtre « est prête » toute faite.
  - tests, clippy, cargo deny verts sur le PC, sans aucune fenêtre ouverte.
- **Fait sur `ecrans-pas-vus`** (4 déc., demandé par KVMSoft) : un PC qui ne voit pas ses
  écrans : bandeau du volet (`Logiciel::bandeau`), badge « attention » d'une pastille, case
  « pas vue » hachurée (`EtatCase`, `Case::debranche` gardé), sous-ligne colorée
  (`ton_sous_ligne`), confirmation dans le volet (`confirmer`, `alerte.rs`),
  `Poste::ouvrir_volet`, `Ouverture::loin_de` (`docs/MIGRATION.md`, C-118 à C-124). Six images de
  référence nouvelles, aucune autre changée. Travail fait par un sous-agent sur sa branche.
  **Pas vérifié : en vraies fenêtres** (le volet ouvert par `ouvrir_volet` avec son alerte, le
  clic dehors qui ferme le volet sur l'alerte, la fenêtre loin de la souris sur un vrai écran ;
  à essayer avec `cargo run --example demo`). Les essais couvrent l'alerte au clic, au clavier et
  ouverte par le logiciel dans un contexte egui sans fenêtre, l'aiguillage de `ouvrir_volet` et
  le calcul de `loin_de`.
- **Fait sur `fuite-fenetre-cachee`** (6 déc., critique, signalé par KVMSoft) : au repos, la
  fenêtre cachée du volet ne fait plus aucune image (marquée réduite, `systeme::marquer_reduite`) :
  plus de fuite de mémoire du pilote OpenGL (C-125, `tests/repos_sans_dessin`). La mémoire
  elle-même est mesurée dans KVMSoft (essai d'endurance de son côté).
- **Fait sur `theme-sonde-sans-reveil`** (6 déc., demandé par l'Atelier Master) : au repos, ni la
  sonde ni le thème ne réveillent plus la logique (0 réveil en 30 s réelles, 270 avant ;
  `tests/repos_sans_reveil`) ; thème relu sur les messages de Windows (C-126 à C-128,
  `docs/MIGRATION.md`). **Pas vérifié** : un vrai changement de thème dans Windows (à voir chez le
  propriétaire avec la première version de KVMSoft qui épingle ce commit) ; la boucle de l'icône
  en vrai (essais unitaires de la sonde seulement). **À reporter dans `refonte`**, avec ce point :
  l'état global neuf (5 `static` d'`apparence`, `REVEILS_DE_LA_LOGIQUE` du volet) et les anciens
  compteurs du volet, à faire entrer dans les 4 familles d'`IDEAL.md` § 7 ou à justifier.
- **Volet caché au repos** (6 déc., accordé par l'Atelier Master ; b329ebe) : la fenêtre
  préparée est cachée pour Windows dès la fin de la préparation (C-129, `tests/volet_cache_au_repos`) ;
  temps d'ouverture inchangé. Intégré dans `main` ; le Master prévient les projets d'épingler
  b329ebe (sans urgence). À reporter dans `refonte`. La fenêtre vue par PowerPeek n'était pas le
  volet : `MainWindowHandle` désigne « Winit Thread Event Target », la fenêtre de messages de winit
  (16×16, WS_VISIBLE, en couches, transparente : invisible, traversée par les clics). Un relevé
  énumère les fenêtres et teste visibilité, taille, opacité et voile. Second correctif abandonné.
- **C-130, intégré dans `main` (8ceed3b)** (9 déc., signalé par KVMSoft, accordé par le Master ; sous-agent) :
  après les Paramètres ouverts puis fermés, plus aucun clic n'ouvrait rien, sans un mot au
  journal. Cause **non reproduite** sans vraie fenêtre (la même suite en fenêtre voilée ouvre
  à chaque clic) ; chaque perte silencieuse d'une demande est maintenant notée, et deux se
  rattrapent (C-130, `tests/demande_pas_lue`, `tests/volet_apres_parametres`). b329ebe (C-129)
  ne change rien à ce chemin. **Pas vérifié en vraie fenêtre** : le défaut lui-même, la
  relance d'une mise en place restée en route, la réouverture d'une surface cachée pour
  Windows ; à revoir avec le journal de KVMSoft quand il aura épinglé ce commit.
  À reporter dans `refonte`, avec la remarque du Master : à l'envoi, `attendre_le_fil` est
  appelé même si le récepteur n'existe plus ; un fil des fenêtres resté inscrit après sa
  sortie serait dit « ne répond plus » à tort (ne pas l'appeler sur échec, ou désinscrire).
- **C-131, intégré dans `main` (e157648)** (9 déc., signalé par KVMSoft, accordé par le Master ; sous-agent) :
  chaque ouverture-fermeture d'une autre fenêtre (fenêtre vide, Paramètres) laissait de 85 à
  190 Ko de mémoire privée au pilote OpenGL, jamais rendus (hors des tas de Windows et de Rust ;
  le tas de Rust, egui, les objets USER et GDI ne bougent pas) : chaque fenêtre d'eframe créée
  puis détruite. Une fenêtre WGL nue créée puis détruite ne fuit pas : le déclencheur exact dans
  eframe, glutin ou winit n'est pas trouvé. Corrigé par conception : la fenêtre fermée est gardée
  cachée et reprise (même clé, même forme ; 4 au plus) (C-131, `tests/fuite_autres_fenetres` ;
  long : `tests/fuite_autres_fenetres_endurance`, 1 min 30, `--ignored`). Fenêtre vide : avant,
  +187 Ko par ouverture sans fin (150 ouvertures, 150 fenêtres de Windows) ; après, 1 seule
  fenêtre, plat après une mise en route du pilote (environ 9 Mo sur les 65 premières), puis
  -1 Ko par ouverture sur 80. Paramètres : avant, +185 Ko par ouverture sans fin (100
  ouvertures) ; après, 1 seule fenêtre, -2 Ko par ouverture sur 60 après 40. Les deux essais
  échouent sans le garage (`GARAGE_MAX` à 0, vérifié). Une fenêtre gardée est marquée réduite
  comme le volet au repos (sans quoi la fenêtre principale redessinait au repos, C-125).
  Nouveau : `systeme::ressources`, `AutresFenetres::gardees`, `Ouverture::meme_forme`,
  `GARAGE_MAX` ; dans `Cargo.toml`, la fonctionnalité `Win32_System_ProcessStatus` de `windows`
  (aucune dépendance ni version nouvelle, `Cargo.lock` inchangé) (`docs/MIGRATION.md`).
  **Pas vérifié en vraie fenêtre** : les essais gardent les fenêtres cachées (jamais montrées) ;
  à voir dans KVMSoft (son essai d'endurance) : la fenêtre reprise se remontre à sa place et à sa
  taille, sans éclair, avec son titre, son thème et le focus attendus, et la mémoire reste plate.
  À reporter dans `refonte` ; au report, corriger le commentaire de l’étape 3 de
  `tests/fuite_autres_fenetres.rs` (« avec le focus » : le code prend `hors_barre_des_taches`).
- **C-132, intégré dans `main` (9b13dd4)** (10 déc., accordé par le Master, signalé par KVMSoft : environ 130 Mo
  perdus en 17 min, une petite fenêtre ouverte) : la sonde demandait une image au fil des
  fenêtres toutes les 5 s dès qu'une fenêtre était ouverte. Elle poste maintenant un message vide
  (C-132, `src/signe.rs`, `tests/fenetre_ouverte_sans_image`). Le lien avec la perte de mémoire
  n'est pas prouvé : à confirmer par KVMSoft en vrai. Pas retenu : ne plus dessiner la fenêtre
  principale quand une autre est ouverte (c'est son image qui dessine les autres : elles se
  figeraient). À reporter dans `refonte`.
- **C-133, intégré dans `main` (b7a1473)** (10 déc., demandé par le Master) : les autres fenêtres
  ne peuvent plus figer le logiciel (C-133). Le verrou d'un contenu est tenu pendant tout son
  dessin ; `ouvrir`, `ouverte`, `fermer`, `devant` le prenaient aussi, en tenant le registre.
  Elles ne lisent et n'écrivent plus que des marques, hors de ce verrou. Avec lui : une ouverture
  après `AutresFenetres::fermer` n'est plus perdue, et `AutresFenetres::reveiller` dit à la sonde que du
  travail attend (le filet perdu avec C-132). À reporter dans `refonte`, avec C-130 à C-132.
  Un projet qui ouvre sa propre boîte bloquante (message, sélecteur) sur le fil des fenêtres la
  déclare par `sonde::imbriquee`, sinon elle peut être dite « ne répond plus ».
- **C-134, C-135 et la sonde sans heure, intégrés dans `main` (9c870ba)** (10 déc., accordés par le
  Master ; trouvés par la relecture de C-133 ; sous-agent) :
  une fenêtre rouverte pendant qu'elle se ferme (croix, contenu, `Poignee`) n'est plus perdue
  (C-134, `docs/MIGRATION.md`). À reporter dans `refonte`, les trois, avec C-130 à C-133. **Pas vérifié** : en vraies fenêtres
  montrées. Reste : les Paramètres redemandés dans l'instant où leur croix est cliquée (avant
  l'image qui les ferme) passent par `devant`, pas par `ouvrir` : pas couverts, à peine possible
  à la main. Et, la boucle des fenêtres perdue puis relancée (panique), les fenêtres ouvertes
  sont remontrées et les gardées oubliées (C-135, `tests/boucle_relancee`) ; elles reviennent à
  la place de leur ouverture, pas à celle où l'utilisateur les avait glissées. La sonde n'écrit
  plus d'heure UTC (à côté de l'heure locale du journal, elle disait le fuseau).
- **À faire, remarque du Master sur C-135** (pas bloquant) : une fenêtre dont le dessin panique à
  chaque fois revient montrée et prend le focus, jusqu'à la limite des pertes en rafale, puis à
  chaque clic. Fermer la fenêtre dont le dessin a fait perdre la boucle deux fois de suite, et le
  dire au journal.
- **C-134 complété, intégré (1042ff2)** (10 déc., signalé par KVMSoft, accordé par le Master) : une
  fenêtre toute faite qui s'ouvre a toujours sa poignée ; un contenu refusé est lâché hors des
  verrous. À reporter dans `refonte`. Pas essayé en vraies fenêtres.
- **C-141, intégré** (10 déc., demandé par KVMSoft pour l'association, accordé par le Master) :
  `Poignee::montree_depuis`. À reporter dans `refonte`. L'essai en vraie fenêtre se fait chez
  KVMSoft.
- **Journal commun et « Signaler un problème », intégrés** (10 déc., accordés par le Master) :
  `journal/`, `src/signaler.rs` ; relus deux fois pour la sécurité. **Pas essayé en vrai** :
  fenêtre, « Enregistrer sous », presse-papiers, programme élevé, domaine. PowerPeek l'adopte en
  premier et fait ces essais avant de livrer (`journal/LISEZ-MOI.md`) ; puis Vocalis et KVMSoft. Le
  service de KVMSoft reste sans. À revoir avant tout envoi en ligne : les lignes brutes d'une
  ancienne version relancée seule.
- **Journal commun, plus aucune DLL du réseau** (11 déc., signalé par Vocalis, dont le contrôle de
  livraison les refuse) : le nom complet de l'utilisateur était demandé à Windows par `netapi32` et
  `secur32`, peut-être jusqu'au domaine ; il vient maintenant du registre du PC (l'écran de
  connexion). Essai : `imports::aucune_dll_du_reseau`. À reporter dans `refonte`.
- **Journal commun, plantage rattrapé, intégré** (11 déc., signalé par PowerPeek, accordé par le
  Master) : le crochet ne vide plus la file tant qu'on ne sait pas quoi cacher, ni au-delà d'un
  ordre ; un nom ou un numéro de six signes se cache, même derrière « # ».
- **Journal commun, la marque d'un numéro, intégrée** (11 déc., remarque du Master, règle n° 1) :
  « série : #481516 » restait en clair, pris pour notre propre empreinte ; elle s'écrit maintenant
  `#numéro-…`. Limite connue, laissée : un appareil avec VID et PID écrit au milieu d'un chemin de
  fichier coupe ce chemin en deux (le « : » de `VID:PID`) ; aucun vrai logiciel n'écrit cela.
- **Journal commun, une attente écourtée, corrigée** (11 déc., trouvé par un essai qui rougissait
  parfois) : après le plantage d'un fil qui tenait la file, vider et arrêter le journal cessaient
  d'attendre trop tôt.
- **Le message d'un plantage** (C-144, 11 déc., signalé par Vocalis, complété par le Master ; vie
  privée) : noté seulement s'il est écrit d'avance dans le code ; composé pendant la marche, il
  pouvait contenir un texte de l'utilisateur. Dans le journal commun et dans les lignes des
  fenêtres perdues (`cause_de_panique`).
- **Copier et coller dans nos champs, intégré** (C-142, 10 déc., accordé par le Master) : notre
  propre lecture, sur un fil à part, sans `arboard` ; essayé sur GitHub, avec un vrai
  presse-papiers (station de fenêtres à part) et au clavier dans une vraie fenêtre. Avant sa
  livraison, KVMSoft essaie en vrai son propre texte promis (`docs/MIGRATION.md`).
- **`main` ne reçoit plus que des corrections, jusqu'à la bascule de `refonte`** (décision du
  Master, 11 déc. ; condition 6 de son `PLAN-REFONTE.md`) : chacune est reportée aussitôt dans
  `refonte` et inscrite à son `docs/REPORT.md` ; une exception passe par le Master. Les 106 refus
  de seuils sont réglés ici (9c8a656 : raisons, `SAFETY`, plafonds `.seuils-acquis`, aucune ligne
  de code) ; le reste du socle et les découpes se font dans `refonte`.
- **À faire après la bascule de `refonte` : le lecteur d'écran** (C8, demandé par le Master
  le 10 déc., venu de KVMSoft ; pas urgent) : activer la fonction `accesskit` d'eframe (le pont
  vers UI Automation), pour que les lecteurs d'écran lisent les fenêtres. Risque : avec UI
  Automation, tout programme de la session peut « invoquer » un bouton sans clic, et nos gardes
  contre les clics simulés (GARDE, 250 ms) ne voient pas ces actions. Dans cet ordre :
  1. une garde commune : un bouton marqué « sensible » refuse l'action « clic » venue d'AccessKit
     (ou ne l'expose pas) et la note au journal, sans donnée privée ; essais : un « clic »
     AccessKit sur un bouton sensible ne fait rien, sur un bouton ordinaire il marche ;
  2. alors seulement, la fonction activée ici ; cargo deny et licences vérifiés
     (`accesskit_winit`, `accesskit_windows`), taille de l'exe mesurée avant et après ;
  3. une relecture de sécurité (Opus), puis l'accord du Master.
  **D'ici là, aucun projet n'active `accesskit`** : Cargo l'allumerait pour tout l'espace.
- **Pas vérifié** : l'affichage dans de vraies fenêtres (interdit pendant les essais
  automatiques). À essayer à la main avec l'exemple (`cargo run --example demo`, petit menu :
  « Ouvrir une fenêtre », « Fenêtre simple », « Fenêtre de lecture », Paramètres).
- **GitHub** : les vérifications tournent. Rouges du 6 au 10 déc., mises à tort sur le compte de
  la limite de dépense de novembre : un essai mesurait egui trop tôt, et cargo s'arrêtait là (les
  essais d'après n'y tournaient plus). Un rouge se lit, il ne s'attribue pas à une vieille cause.
- **Prochaine étape** : fusionner `manques-projets`, puis passer KVMSoft, Vocalis et PowerPeek
  (`docs/MIGRATION.md`).
