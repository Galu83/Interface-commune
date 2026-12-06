# État

- **Version** : 0.1.0 publiée sur `main` (dépôt privé). La branche `manques-projets` ajoute ce
  qui manquait aux projets (pas encore fusionnée, numéro de version inchangé : c'est à
  l'Atelier de le choisir).
- **Fait sur `main`** : thème Windows 11, icône près de l'horloge, volet préparé au repos,
  petit menu, squelette des Paramètres, contrôles des polices, exemple.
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
- **Fait sur `manques-kvmsoft`** (les manques vus par KVMSoft, `docs/MIGRATION.md`) : instance
  unique qui transmet ses arguments (`Reveil`, `recevoir_arguments`), fermeture des Paramètres
  refusable (`peut_fermer`), brouillon entier avec « Annuler » (`instantane`, `remettre`,
  `brouillon_modifie`) et pied de page (`dessiner_pied`), sélecteur de dossier au-dessus des
  Paramètres, `sans_fantome`, fermeture bornée à 5 s, captures PNG pour la documentation
  (`capture`). **Pas vérifié** : le refus de fermeture d'une fenêtre réduite et la
  transmission des arguments entre deux vrais processus (interdit sans fenêtre visible) ; les
  essais couvrent le crochet (faux moteur de fenêtres), le codage des arguments et la lecture
  d'un `WM_COPYDATA`.
- **Fait sur `kvmsoft-sonde`** : la sonde des fils (`src/sonde.rs`, `docs/MIGRATION.md`) pour
  trouver une icône muette. **Pas vérifié** : un vrai blocage de l'icône ou du volet (la logique
  est essayée avec des fils simulés ; les points d'appel ne l'ont pas été en fenêtres réelles).
- **Fait sur `claude/ic-double-clic`** (23 nov.) : fenêtre principale facultative
  (double-clic, « Ouvrir <logiciel> » en gras en tête du petit menu, relance, `clic_gauche`),
  roue dentée des Paramètres avec Ctrl+virgule, interrupteur écrit, explications des cartes en
  14 px, redite du dossier retirée (`docs/MIGRATION.md`). **Pas vérifié** : en vraies fenêtres
  (la relance entre deux vrais processus, le gras du menu à l'écran) ; les essais couvrent le
  calcul des gestes, le menu, l'aiguillage d'une icône, la roue et l'interrupteur sans fenêtre.
- **Fait sur `correctif/case-debranchee`** (25 nov., pour KVMSoft) : un écran débranché dans
  un choix illustré (`Case::debranche`) : case pâle (opacité 0,4), bord en tirets, lettre
  gardée ; l'emporte sur la veille (`docs/MIGRATION.md`, C-117). Deux images de référence
  nouvelles, aucune autre changée. À reporter dans `refonte` après le bloc F.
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
- **Pas vérifié** : l'affichage dans de vraies fenêtres (interdit pendant les essais
  automatiques). À essayer à la main avec l'exemple (`cargo run --example demo`, petit menu :
  « Ouvrir une fenêtre », « Fenêtre simple », « Fenêtre de lecture », Paramètres).
- **En attente** : les vérifications GitHub ne démarrent pas (limite de dépense des Actions du
  compte atteinte) ; à relancer quand c'est réglé.
- **Prochaine étape** : fusionner `manques-projets`, puis passer KVMSoft, Vocalis et PowerPeek
  (`docs/MIGRATION.md`).
