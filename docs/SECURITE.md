# Sécurité de l'interface commune

Ce document tient l'analyse des menaces de la bibliothèque (paquets `interface-commune`, `ic-coeur`,
`journal-commun`, `journal-commun-coeur`), ses parades et la trace de ses relectures de sécurité.
On le relit à chaque grande fonction nouvelle, et à chaque changement dans une zone sensible
(liste plus bas).

## Ce qu'on protège, contre qui

La bibliothèque tourne **dans le processus du logiciel qui la prend**, avec les droits de
l'utilisateur, sur son PC. Elle n'a ni réseau, ni mise à jour, ni droits élevés, ni secret.

On protège :

- **les données privées de l'utilisateur** : ce qu'il tape dans les champs, ce qu'il copie, ses
  noms (compte, PC, domaine), ses dossiers, ses numéros de matériel ; ils ne doivent jamais finir
  dans le journal, un rapport « Signaler un problème » ou l'historique du presse-papiers sans qu'il
  l'ait voulu ;
- **le logiciel lui-même** : une donnée venue d'ailleurs (un autre programme, le presse-papiers,
  le registre, un fichier) ne doit ni le faire planter, ni lui faire lancer quoi que ce soit ;
- **les fichiers de l'utilisateur** : le journal n'écrit, ne renomme et n'efface que ses propres
  fichiers, dans son propre dossier, jamais à travers un lien.

Contre qui :

- **un autre programme de la même session, aux droits plus faibles** (une page web dans un
  navigateur bac à sable, un programme en « intégrité basse ») : il ne doit pas pouvoir piloter
  le logiciel ;
- **un autre programme ordinaire de la même session**, qui écrit dans le presse-papiers, poste des
  messages Windows, lance une seconde copie du logiciel avec des arguments de son choix, ou pose
  des liens dans un dossier : il ne doit pas pouvoir faire planter le logiciel par des données
  malformées, ni lui faire écrire ailleurs que prévu ;
- **une personne qui lit le journal ou un rapport** envoyé pour un dépannage : elle ne doit pas y
  trouver de quoi remonter à l'utilisateur ou à son PC.

## Les parades retenues, et l'essai qui vérifie chacune

### Arguments reçus d'une seconde copie (instance unique)

| Parade | Code | Essai |
|---|---|---|
| Un seul logiciel par session : verrou dans `Local\` (jamais `Global\`), qu'un second lancement ne garde pas vivant | `src/bords/unique.rs:98`, nom : `crates/ic-coeur/src/gestes/lancement.rs:29` | `src/bords/unique/essais.rs:91` (`verrou_dans_la_session`), `crates/ic-coeur/src/gestes/lancement/essais.rs:56` (`noms_du_rendez_vous`) |
| Bornes : 16 arguments, 4 096 octets en tout, aucun zéro dedans ; hors bornes, rien ne part | `crates/ic-coeur/src/gestes/lancement.rs:15`, `:17`, `:41` (`coder_arguments`) | `crates/ic-coeur/src/gestes/lancement/essais.rs:12`, `:33` (`bornes_exactes`), au hasard `:163` |
| À l'arrivée, rien n'est lu sans la marque `ICAR`, ni au-delà de 4 096 octets, ni à une adresse nulle ; la taille est vérifiée **avant** de toucher aux octets | `src/bords/unique.rs:171`, `crates/ic-coeur/src/gestes/lancement.rs:79` (`copie_a_lire`) | `crates/ic-coeur/src/gestes/lancement/essais.rs:129`, `src/bords/unique/essais.rs:40`, au hasard `src/bords/unique/essais.rs:118` |
| Des octets quelconques ne font jamais planter le décodage ; ce qui est accepté se recode à l'identique (UTF-8 vérifié, zéro final exigé) | `crates/ic-coeur/src/gestes/lancement.rs:58` (`decoder_arguments`) | au hasard : `crates/ic-coeur/src/gestes/lancement/essais.rs:148`, `:163` |
| Le journal ne note qu'une raison nommée, jamais les arguments | `crates/ic-coeur/src/gestes/lancement.rs:165` (`ligne_du_journal`) | `crates/ic-coeur/src/gestes/lancement/essais.rs:84` (`traduction_pour_l_api`), `:110` (`les_erreurs_se_disent`) |
| Les messages internes de la fenêtre cachée (commande, menu de secours) exigent un jeton tiré au hasard au lancement : posté par un autre programme, ils sont ignorés | `src/bords/icone/decodage.rs:38`, `:52` | `src/bords/icone/decodage/essais.rs:159`, au hasard `:180` |
| Le filtre des messages de Windows n'est jamais baissé : un programme aux droits plus faibles ne peut pas envoyer `WM_COPYDATA` ni les messages de la fenêtre cachée | (aucun appel à `ChangeWindowMessageFilter…`) | `tests/securite.rs:55` |

### Presse-papiers

| Parade | Code | Essai |
|---|---|---|
| Le texte lu est borné à 100 000 unités, coupé au premier zéro, sans moitié de caractère ; une suite mal formée devient « � », jamais une panique | `crates/ic-coeur/src/gestes/presse_papiers.rs:115`, `src/bords/systeme/presse_papiers.rs:65` | `crates/ic-coeur/src/gestes/presse_papiers.rs:225`, `:236`, au hasard `:254` |
| Le presse-papiers n'est touché que par un fil à part ; un programme figé n'est pas lu ; rien n'est collé après 2 s, ni dans une autre fenêtre, ni dans un autre champ | `src/bords/presse_papiers.rs:110`, `:211` | `src/bords/presse_papiers/essais.rs:192`, `:224`, `:233`, `:244` ; sur GitHub, `tests/presse_papiers_station.rs` (un vrai presse-papiers, dans une station de fenêtres à part) |
| Le texte copié ou collé n'est jamais écrit au journal | `src/bords/presse_papiers.rs:48` | `src/bords/presse_papiers/essais.rs:192` |
| Un champ de mot de passe ne laisse rien copier | egui | `src/bords/presse_papiers/essais.rs:276` |
| Ce que copie « Signaler un problème » porte les trois marques « ni historique, ni presse-papiers en ligne » ; une marque refusée, rien n'est copié ; jamais par la copie ordinaire | `crates/ic-coeur/src/gestes/signaler/sortie.rs:92` | `crates/ic-coeur/src/gestes/signaler/essais.rs:216`, `:237`, `:269` ; `src/bords/fenetres/signaler/essais.rs:222` ; `src/bords/presse_papiers/essais.rs:295` |

### Fichiers écrits par « Signaler un problème »

| Parade | Code | Essai |
|---|---|---|
| Le rapport n'est écrit qu'à l'endroit choisi par l'utilisateur dans la boîte de Windows, qui demande avant de remplacer un fichier ; il n'entre pas dans les documents récents | `src/bords/systeme/enregistrer_sous.rs:58` | `src/bords/systeme/enregistrer_sous.rs:105` (la boîte se prépare) ; `src/bords/fenetres/signaler/essais.rs:313`, `:336` |
| Le nom proposé ne porte ni date ni nom de personne, ni caractère que Windows refuse | `crates/ic-coeur/src/gestes/signaler/sortie.rs:36` | `crates/ic-coeur/src/gestes/signaler/essais.rs:315` |
| L'utilisateur relit le rapport à l'écran avant de le copier ou de l'enregistrer ; le fichier est exactement ce qu'il a vu (UTF-8, sans zéro) | `crates/ic-coeur/src/gestes/signaler/sortie.rs:19` | `crates/ic-coeur/src/gestes/signaler/essais.rs:305` |

Les captures (`interface_commune::capture`) ne servent qu'à la documentation : elles sont
écrites là où le programmeur le dit, jamais pendant la marche du logiciel.

### Dossier choisi

| Parade | Code | Essai |
|---|---|---|
| Le sélecteur ne part que d'un dossier d'un disque fixe de ce PC, jamais d'un partage, d'un lecteur réseau ou amovible, ni à travers un lien ou une jonction | `src/bords/systeme/dossier.rs:79`, `:99`, `:116` | `src/bords/systeme/essais.rs:178`, `:207`, `:252` |
| Un dossier de départ quelconque (réglage modifiable à la main) ne fait jamais planter, et ne donne une racine que pour `X:\…` | `src/bords/systeme/dossier.rs:134` | au hasard : `src/bords/systeme/essais.rs:266` |
| Seulement des dossiers du disque (`FOS_FORCEFILESYSTEM`), pas d'emplacement virtuel | `src/bords/systeme/dossier.rs:41` | — (relu ; l'essai demanderait d'ouvrir la boîte) |

### Journal

| Parade | Code | Essai |
|---|---|---|
| Une ligne non nettoyée ne peut pas s'écrire : le type `Nettoye` ne se fabrique que dans le nettoyage | `journal/coeur/src/nettoyage.rs:42` | `journal/coeur/src/nettoyage.rs:38` (essai `compile_fail`) |
| Le nettoyage retire noms (compte, PC, domaine, ceux du logiciel), chemins du profil, adresses, numéros de série ; il ne plante sur aucun texte ; une entrée est bornée à `ENTREE_MAX` octets, un message à `MESSAGE_MAX` caractères | `journal/coeur/src/nettoyage.rs` (`ENTREE_MAX`, `MESSAGE_MAX`) | au hasard : `journal/coeur/tests/essais/proprietes.rs:172` à `:278` ; `journal/coeur/tests/essais/bornes.rs:132` |
| **Un mot annonceur cache tout son champ** (décision de sécurité de l'Atelier Master, 12 déc.) : derrière « série », « serial », « SN », « S/N » (et « clé », « key », « numéro », « number » suivis d'un signe `:` `=` `#` `→` `->`, ou d'un blanc et d'un premier morceau, jusqu'au blanc suivant, qui ressemble à un numéro : un chiffre et au moins `MORCEAU_MIN` signes, lettres, chiffres ou `-` ; « clé WXYZ-1234-ABCD », « numéro 4C4C-4544 » sont cachés, « la clé USB », « le numéro 3 sur 12 » restent lisibles : la raison : ces quatre mots sont aussi des mots ordinaires ; un numéro de clé ou de matériel a presque toujours un chiffre et quatre signes, un mot ordinaire qui les suit rarement), tout ce qui suit part, jusqu'à la fin du champ, quoi qu'il contienne (lettres, chiffres, blancs de toutes sortes, signes) : on ne cherche plus où finit le numéro. La fin du champ : la fin de la ligne ; `;` ou `|` ; ce qui ferme la valeur si elle s'est ouverte (`"…"`, `«…»`, `(…)`, `[…]`) ; le mot annonceur suivant. Un signe collé entre deux lettres ou chiffres (`AB12;34`, `"AB12"34`) ne la finit pas. Une valeur annoncée de loin (« série du casque : X ») part avec les mots d'entre deux. Une empreinte déjà posée seule dans son champ reste ; suivie d'autre chose, le tout est refait, et la forme du résultat (le nombre de codes) ne dépend pas du sel. **Le prix, accepté** : une phrase ordinaire derrière un mot annonceur est cachée aussi (« une série de 3 essais » devient « une série #numéro-… ») ; au doute, on cache trop plutôt que pas assez. Seuls les numéros que rien n'annonce (un compte `S-1-…`, une suite hexadécimale d'au moins `HEXA_MIN` chiffres, un identifiant unique `8-4-4-4-12` caché en entier) se reconnaissent à leur forme | `journal/coeur/src/nettoyage/numeros.rs:86` (`annonce`), `:95` (`valeur_annoncee`), `:121` (`ressemble_a_un_numero`), `:151` (`fin_du_champ`), `:172` (`apres_la_cle`), `:59` (`hexadecimal`), `:193` (`guid`) | `journal/coeur/tests/essais/numeros.rs:51`, `:91`, `:126`, `:147`, `:169`, `:180` (le prix), `:192`, `:256` (l'identifiant unique) ; au hasard `journal/coeur/tests/essais/proprietes.rs:296` (`un_champ_annonce_ne_survit_pas` : une valeur tirée au hasard, rien n'en survit, et ce qui suit le champ reste intact ; lancée avec `PROPTEST_CASES=20000`), `:322` (`un_mot_ordinaire_laisse_la_phrase` : sans ces conditions, la phrase reste), `:265`, `:280`, `:408` |
| Une donnée coupée par un autre blanc que l'espace, ou par plusieurs, se cache comme coupée par une espace. « Un blanc » : tout blanc d'Unicode qui ne finit pas la ligne (`blanc_de_ligne` : l'espace, la tabulation, l'insécable, U+2000 à U+200A, U+202F, U+205F, U+3000…), jamais `\n` ni `\r`. Un numéro annoncé (`série\u{a0}:\u{a0}AB12\t3456` : son champ, ci-dessus) ; un nom en plusieurs mots (`Hélène  Inventée`, `Hélène - Inventée`, mal lu compris) ; un nom de dossier (`Documents\Mon\u{a0}dossier\…`, une clé du registre) ; une adresse matérielle en paires (`AA\tBB\t…`, `AA  BB  …`) | `journal/coeur/src/texte.rs:82` (`blanc_de_ligne`), `:193` et `:216` (une jointure, seule ou plusieurs, dans les modèles), `:241` (`tel_quel`) ; `journal/coeur/src/texte/mal_lu.rs:84` (`avancer`) ; `journal/coeur/src/nettoyage/numeros.rs:129` (`valeur`), `:151` (`fin_du_champ`) ; `journal/coeur/src/nettoyage/chemins.rs:233`, `:240` ; `journal/coeur/src/nettoyage/adresses.rs:157` (`paires`) | `journal/coeur/tests/essais/numeros.rs:51`, `journal/coeur/tests/essais/noms.rs:305`, `journal/coeur/tests/essais/chemins.rs:358`, `journal/coeur/tests/essais/adresses.rs:134` ; au hasard, des blancs tirés un à un et mêlés : `journal/coeur/tests/essais/proprietes.rs:296`, `:335`, `:348`, `:362` (lancées avec `PROPTEST_CASES=20000`) |
| Un nom reste caché quand une lettre illisible (`�`, ou le `?` que Windows met pour une lettre que sa page de code n'a pas) s'y glisse en plus, ou un signe qui ne s'affiche pas (les « ignorables » d'Unicode : U+200B, U+FE0F, U+3164…), ou un signe posé sur une lettre | `journal/coeur/src/texte/mal_lu.rs:47`, `:122`, `:124` ; `journal/coeur/src/texte.rs:25`, `:39` | `journal/coeur/tests/essais/noms.rs:47`, `:96` à `:105` ; au hasard `journal/coeur/tests/essais/proprietes.rs:374` |
| `\\?\UNC` seul (sans serveur derrière) n'est ni un chemin réseau ni un appareil : il reste tel quel | `journal/coeur/src/nettoyage/appareils.rs:49`, `journal/coeur/src/nettoyage/reseau.rs:43` | `journal/coeur/tests/essais/chemins.rs:105` ; au hasard `journal/coeur/tests/essais/proprietes.rs:395` |
| Chaque règle du nettoyage est tirée au hasard par les propriétés : une règle de `REGLES` sans ses déclencheurs fait échouer l'essai | `journal/coeur/tests/essais/proprietes.rs:14` (`DECLENCHEURS`), `:64` (`piege`) | `journal/coeur/tests/essais/proprietes.rs:132` (`chaque_regle_est_tiree`) |
| Rien n'est écrit tant que les noms à cacher ne sont pas connus, pas même un plantage ; aucun chemin ne laisse passer une donnée privée | `journal/src/ecrivain.rs:194` | `journal/src/essais/prive.rs:45`, `:88`, `:122`, `:157` |
| Un plantage n'écrit son message que s'il est tout entier dans le code (sinon, fichier et ligne seulement) | `journal/src/plantage.rs:1` | `journal/coeur/tests/essais/plantage.rs` ; `journal/tests/essais/plantages.rs` |
| Les noms sont remplacés par un code (SipHash-2-4 à clé, la clé tirée par Windows et gardée dans `journal-sel`) ; un sel abîmé est refait ; deux lancements qui le créent en même temps n'en gardent qu'un, et s'en servent tous deux (le fichier est créé, jamais remplacé, et tenu seul le temps de l'écrire) | `journal/coeur/src/nettoyage/caches.rs:75`, `journal/src/sel.rs:22`, `journal/src/ecrivain.rs:136`, `journal/src/disque/vrai.rs:177` | `journal/coeur/src/nettoyage/caches.rs:217` (la valeur des auteurs de SipHash, écrite en dur) ; `journal/src/essais/sel.rs:9`, `:54`, `:74` ; `journal/src/essais/vrai_disque.rs:320` ; `journal/src/essais/fichiers.rs:291` |
| Le journal ne touche qu'à ses noms de fichiers, dans son dossier : de simples noms (ni `..`, ni `:`, ni nom réservé), le dossier absolu | `journal/src/reglages.rs:181`, `journal/src/disque/vrai.rs:67` | `journal/src/reglages.rs:207` ; `journal/src/essais/vrai_disque.rs:199` |
| Jamais à travers un lien : le dossier et chaque fichier sont refusés s'ils sont un point de redirection ; le fichier est ouvert sans suivre le lien, puis contrôlé une fois ouvert ; un remplacement passe par un fichier neuf (`create_new`) renommé | `journal/src/disque/vrai.rs:240`, `:259`, `:360` | `journal/src/essais/vrai_disque.rs:218`, `:246`, `:265` |
| Fichiers bornés : 2 Mio pour un journal (plus, il n'est pas à nous), 64 octets pour le sel, 4 Kio pour la déclaration ; rotation à 1 Mio | `journal/src/disque/vrai.rs:26`, `:28`, `:313` ; `journal/coeur/src/tenue.rs:12` | `journal/src/essais/vrai_disque.rs:355` ; `journal/src/essais/fichiers.rs:35`, `:57` |
| Plusieurs processus du même logiciel : chaque ligne entière, aucune perdue, une seule première ligne ; seul le lancement principal fait tourner et déclare | `journal/src/disque/vrai.rs:127` | `journal/tests/essais/a_plusieurs.rs:15`, `:41`, `:69` ; `journal/src/essais/vrai_disque.rs:109`, `:320` |
| Le journal détaillé est à part, et s'éteint seul | `journal/src/ecrivain.rs:239` | `journal/src/essais/detaille.rs:8`, `:31`, `:49` |
| Aucun journal pour un programme lancé en administrateur ni pour un service | `journal/src/reglages.rs:144` | `journal/src/essais/prive.rs:322` |
| La déclaration (le fichier qui dit où est le journal) ne se pose que si toutes ses lignes ont été nettoyées ; une déclaration quelconque déjà là ne fait pas planter | `journal/coeur/src/tenue/declaration.rs` | `journal/coeur/tests/essais/declaration.rs:55`, `:70`, au hasard `:137`, `:145` |

### Autres données venues d'ailleurs

| Parade | Code | Essai |
|---|---|---|
| Le thème lu dans le registre de l'utilisateur : des valeurs quelconques ne font jamais planter ; la palette n'est prise que complète ; le tampon de lecture est borné | `crates/ic-coeur/src/theme/registre.rs:18`, `src/bords/systeme/registre.rs:30` | `crates/ic-coeur/src/theme/registre.rs:80`, au hasard `:105` |
| Le code livré ne lance aucun programme, n'ouvre aucune adresse, ne charge aucune bibliothèque par son nom, ne demande aucune élévation | — | `tests/securite.rs:55` |
| Aucune crate qui ouvrirait une adresse ou le réseau (`webbrowser`, `open`, `tokio`, `mio`…) : un lien d'egui reste sans effet ; `tokio`, tiré par winit pour le web seulement, n'est permis que sans autre dépendance que `pin-project-lite` (`CRATES_PERMISES`) | `Cargo.toml` (eframe sans ses options) | `tests/securite.rs`, `aucune_crate_n_ouvre_d_adresse_ni_de_connexion` |
| Une police à laquelle manque un caractère dessine un carré, jamais une panique (réglage d'egui par défaut, jamais changé) | — | relu (aucun `MissingGlyphPolicy` dans le code) |

### Code sûr par défaut

- `unsafe` interdit dans tout l'espace de travail, autorisé seulement dans les bords, chaque bloc
  commenté (`[workspace.lints]` de `Cargo.toml`, `undocumented_unsafe_blocks`) ; le cœur et le
  dessin n'appellent jamais Windows (`tests/etages.rs`).
- `unwrap`, `expect`, `panic`, l'indexation et le découpage de chaînes sans contrôle sont refusés
  hors des essais (clippy, `-D warnings`, sur GitHub à chaque envoi).

## Ce qui n'est pas couvert

Dit franchement :

- **Un programme malveillant qui tourne déjà avec les droits de l'utilisateur peut presque
  tout faire** : lire et modifier les fichiers du logiciel, son journal et son sel, son registre,
  ses réglages ; arrêter le logiciel ; injecter du code dans son processus. Aucune parade ici ne
  vise ce cas.
- **Prise du verrou à l'avance** : un programme de la session qui crée `Local\<nom>-une-seule`
  avant le logiciel l'empêche de démarrer (déni de service), et une fenêtre de classe
  `<nom>-principal` à lui recevrait les arguments des seconds lancements. Les arguments ne doivent
  donc jamais porter de secret.
- **Les arguments transmis sont du texte non fiable** : la bibliothèque les borne et les vérifie,
  mais c'est le logiciel qui les interprète (`Horloge::recevoir_arguments`) ; il doit les traiter
  comme une ligne de commande tapée par n'importe qui (liste de ce qui est permis, aucun chemin
  ni commande exécutés tels quels). Un `WM_COPYDATA` capturé peut être rejoué : il n'est ni signé
  ni daté.
- **Un plantage dans le code du logiciel appelé par la fenêtre cachée arrêtait tout le
  processus** (relecture du 12 décembre 2026, constat 1) : corrigé, et toutes les procédures
  que Windows appelle sont désormais gardées (voir plus bas).
- **Un `WM_POWERBROADCAST` fabriqué** par un programme de la même session, avec une adresse
  fausse, ferait lire une adresse invalide (`src/bords/icone/horloge/principal.rs:44`) : le
  logiciel s'arrêterait. Windows ne le permet pas à un programme aux droits plus faibles ; un
  programme aux mêmes droits peut de toute façon arrêter le logiciel.
- **Le sel est rangé à côté du journal** : qui lit le dossier peut essayer un nom deviné et voir
  s'il donne le même code (6 chiffres hexadécimaux). Le sel protège le journal ou le rapport qui
  part sans lui (dépannage), pas le dossier lui-même.
- **La déclaration du journal** contient le chemin complet du journal (donc le dossier du
  profil). Elle reste sur le PC ; le programme qui la lit (aujourd'hui KVMSoft) doit vérifier que
  le chemin déclaré est bien un journal attendu avant de le lire ou de l'envoyer ailleurs.
- **Un nom écrit avec un signe visible au milieu** n'est pas reconnu : une espace insécable
  (`Hél ène`), un saut de paragraphe (U+2028), un signe braille vide (U+2800). Ils s'affichent
  (ou coupent la ligne) : ce n'est plus le même mot à l'écran, comme `Hél-ène`. Seuls les signes
  qu'Unicode dit « à ignorer », et ceux d'annotation (U+FFF9 à U+FFFB), sont sautés.
- **Le rapport enregistré** : entre le choix du fichier et son écriture, un programme de la
  session pourrait remplacer le fichier choisi par un lien ; l'écriture suivrait ce lien. Même
  cas que le premier point.
- **Une copie ordinaire depuis un champ** (Ctrl+C) entre dans l'historique du presse-papiers de
  Windows, comme dans tout logiciel, et l'ancien contenu n'est pas remis : c'est ce que demande
  l'utilisateur (C-142). Un champ qui montre un secret doit être un champ de mot de passe, que
  egui refuse de copier ; c'est au logiciel de le choisir.
- **Les polices** sont lues dans le dossier de Windows (retrouvé par `WINDIR`) et analysées par
  egui et skrifa, sans essai au hasard de notre part.
- **Les bibliothèques système** chargées par les dépendances (OpenGL) suivent l'ordre de recherche
  de Windows : le logiciel doit être installé dans un dossier où l'utilisateur ordinaire ne peut
  pas écrire (règle de l'installateur, hors de cette bibliothèque).
- Les essais du verrou et des fenêtres cachées tournent sur ce PC ; l'essai du vrai presse-papiers
  et celui des vraies fenêtres ne tournent que sur GitHub.

## Les zones sensibles

| Zone | Fichiers | Pourquoi |
|---|---|---|
| Arguments d'un autre programme | `src/bords/unique.rs`, `crates/ic-coeur/src/gestes/lancement.rs` (bornes, décodage, ce qui se dit), `src/bords/icone/horloge/principal.rs` (réception), `src/bords/icone/decodage.rs` (jeton) | donnée d'un autre processus, lue à une adresse donnée par Windows (`unsafe`) |
| Messages Windows de la fenêtre cachée | `src/bords/icone/zone.rs`, `src/bords/icone/horloge/principal.rs` | n'importe quel programme de la session peut poster ou envoyer un message |
| Presse-papiers | `src/bords/presse_papiers.rs`, `src/bords/systeme/presse_papiers.rs`, `crates/ic-coeur/src/gestes/presse_papiers.rs`, `crates/ic-coeur/src/gestes/signaler/sortie.rs` | contenu écrit par n'importe quel logiciel (aussi celui d'un autre PC, par un KVM) ; texte privé qui sort |
| Fichiers écrits | `src/bords/fenetres/signaler/sortie.rs`, `src/bords/systeme/enregistrer_sous.rs`, `src/dessin/capture.rs` | écriture sur le disque |
| Dossier choisi | `src/bords/systeme/dossier.rs` | chemin venu des réglages et de l'utilisateur |
| Journal | `journal/` (tout) ; surtout `journal/src/disque/vrai.rs`, `journal/src/sel.rs`, `journal/src/ecrivain.rs`, `journal/src/plantage.rs`, `journal/coeur/src/nettoyage/` | données privées, fichiers partagés entre processus, liens |
| Registre | `src/bords/systeme/registre.rs`, `crates/ic-coeur/src/theme/registre.rs`, `journal/src/bord/appels.rs` | valeurs modifiables par l'utilisateur |

**Zones de très haute sensibilité (règles de sécurité, point 17) : aucune aujourd'hui.** La
bibliothèque ne tourne jamais avec des droits élevés (le journal refuse même d'écrire pour un
programme administrateur ou un service), ne reçoit rien du réseau ni d'un autre PC (le
presse-papiers rempli par un KVM est lu comme n'importe quel presse-papiers, borné et vérifié),
ne télécharge ni n'installe rien, et ne manipule aucun secret (le sel du journal n'ouvre aucun
compte). Cela change dès qu'une de ces quatre choses entre dans la bibliothèque.

## Les briques à surveiller

Dépendances du code livré (`Cargo.toml`, versions figées par `Cargo.lock`) :

| Brique | Pourquoi la surveiller |
|---|---|
| `egui`, `epaint`, `eframe`, `egui-winit`, `egui_glow` 0.37 | tout le texte affiché, les champs (collage), les polices ; un lien d'egui ne doit jamais ouvrir d'adresse (option `links` coupée) |
| `winit` 0.30, `raw-window-handle` 0.6 | les fenêtres et leurs messages |
| `windows` 0.62 | toutes les fonctions de Windows appelées (`unsafe`) |
| `skrifa` 0.44 | lit les fichiers de polices du PC |
| `image` 0.25 (PNG seulement) | n'écrit que les captures de documentation ; ne lit aucune image venue d'ailleurs |
| `std::hash::SipHasher` (dans Rust) | marqué « déprécié » ; le calcul des codes du journal en dépend (`journal/coeur/src/nettoyage/caches.rs:10`) |

Essais seulement : `proptest`.

Contrôle automatique (`deny.toml`, lancé sur GitHub à chaque envoi) : toute faille connue et toute
version retirée bloquent ; crates.io seulement (ni Git ni autre registre) ; licences de la liste
verte seulement ; versions jokers refusées.

Projets d'inspiration à surveiller : aucun pour l'instant.

## Relectures

### 12 décembre 2026 — relecture de sécurité de la refonte (audit A12-2)

- **Par** : Claude Opus, dans une session qui n'a pas écrit ce code (relecture « attaquant »).
- **Relu** : `src/bords/unique.rs`, `src/bords/unique/codage.rs` et ses essais ;
  `src/bords/icone/decodage.rs`, `src/bords/icone/zone.rs` (procédure de la fenêtre cachée),
  `src/bords/icone/horloge/principal.rs` (réception des messages) ; `src/bords/presse_papiers.rs`,
  `src/bords/systeme/presse_papiers.rs`, `crates/ic-coeur/src/gestes/presse_papiers.rs`,
  `crates/ic-coeur/src/gestes/signaler/sortie.rs` ; `src/bords/fenetres/signaler/sortie.rs`,
  `src/bords/systeme/enregistrer_sous.rs`, `src/dessin/capture.rs` ;
  `src/bords/systeme/dossier.rs` ; `src/bords/systeme/registre.rs`,
  `crates/ic-coeur/src/theme/registre.rs`, `src/bords/systeme/polices.rs` ; `journal/src/sel.rs`,
  `journal/src/disque/vrai.rs`, `journal/src/ecrivain.rs` (chemin d'écriture),
  `journal/src/plantage.rs` (début), `journal/src/reglages.rs` (noms permis),
  `journal/src/bord/ce_pc.rs`, `journal/coeur/src/nettoyage.rs`,
  `journal/coeur/src/nettoyage/caches.rs` (le code des noms),
  `journal/coeur/src/tenue/declaration.rs` (début) ; la liste des essais du journal ; `Cargo.toml`,
  `Cargo.lock` (recherche d'une crate qui ouvrirait une adresse), `deny.toml`. Recherche dans tout
  le code livré : lancement de programme, ouverture d'adresse, chargement de bibliothèque,
  écriture de fichier, lecture du registre et de l'environnement.
- **Trouvé** (aucun défaut élevé : rien ne donne la main sur le PC, rien de privé ne fuit, aucune
  donnée extérieure ne fait planter le code de la bibliothèque) :
  1. *Moyen.* Les fonctions du logiciel appelées depuis la procédure de la fenêtre cachée
     (`Horloge::recevoir_arguments`, `src/bords/icone/horloge/principal.rs:138` ; de même les
     messages transmis au logiciel) ne sont pas protégées contre une panique. La procédure est une
     fonction `extern "system"` (`src/bords/icone/zone.rs:291`) : une panique qui la traverse
     arrête tout le processus. Des arguments hostiles qui font paniquer le code du logiciel
     arrêtent donc le logiciel entier. Correction proposée : appeler `f(args)` sous
     `catch_unwind(AssertUnwindSafe(…))`, répondre 0 et noter l'échec au journal (comme la boucle
     des fenêtres le fait déjà, `src/bords/fenetres/boucle.rs:138`) ; de même pour le récepteur
     des messages. Pas corrigé ici (hors des fichiers de cette relecture, et pas élevé).
  2. *Faible.* La prise du verrou par un autre programme, et la fenêtre de même classe qui
     recevrait les arguments (voir « Ce qui n'est pas couvert »). Gardé tel quel : le nom du
     verrou est une promesse entre deux versions.
  3. *Faible.* Un `WM_POWERBROADCAST` fabriqué fait lire une adresse fausse
     (`src/bords/icone/horloge/principal.rs:44`). Windows ne laisse pas un programme aux droits plus
     faibles l'envoyer ; gardé tel quel.
  4. *Faible.* Le sel est à côté du journal (voir « Ce qui n'est pas couvert »).
  5. *Aucun essai* ne vérifiait le jeton des messages internes, ni un essai au hasard sur les
     arguments reçus, le texte du presse-papiers, le dossier de départ et les valeurs du registre.
- **Corrigé** : aucun défaut du code. Ajoutés, les essais qui manquaient :
  `src/bords/icone/decodage/essais.rs:159` et `:180` (jeton) ; `src/bords/unique/essais.rs:212`,
  `:227`, `:246` (au hasard) ; `crates/ic-coeur/src/gestes/presse_papiers.rs:254` (au hasard) ;
  `src/bords/systeme/essais.rs:266` (au hasard) ; `crates/ic-coeur/src/theme/registre.rs:105` (au
  hasard) ; `tests/securite.rs` (ni programme lancé, ni adresse ouverte, ni filtre des messages
  baissé). Ce document est créé.
- **Depuis** : le code relu de `src/bords/unique/codage.rs` et ses essais sont passés sans
  changement de logique dans `crates/ic-coeur/src/gestes/lancement.rs` et `lancement/essais.rs` (`99fc771`, les
  règles du second lancement au cœur ; `44527ba`, `Decision` renommé `QueDire`). Mêmes bornes,
  même `copie_a_lire`, même `decoder_arguments` : l'audit de suivi du 12 déc. a relu ce
  déplacement et n'y voit pas de nouvelle relecture à faire. Les renvois du tableau des parades
  pointent sur la nouvelle place ; les essais au hasard ajoutés alors (`src/bords/unique/essais.rs:212`,
  `:227`, `:246`) sont aujourd'hui `crates/ic-coeur/src/gestes/lancement/essais.rs:148`, `:163` et
  `src/bords/unique/essais.rs:118`.
- **Reste à faire** : le constat 1 (corrigé plus bas) ; l'essai manuel « Win+V n'a rien gardé » de C-137
  (`docs/COMPORTEMENTS.md`).

### 12 décembre 2026 — correction du constat 1 (une panique du logiciel)

- **Par** : Claude Opus, dans une autre session que la relecture.
- **Corrigé** (commit « Sécurité : une panique du logiciel ne traverse plus la procédure de la
  fenêtre cachée ») : dans `src/bords/icone/zone.rs`, l'appel au code du logiciel (récepteur des
  messages, `recevoir_arguments`), sa fonction de fin de session et toute la procédure
  `extern "system"` passent sous `catch_unwind` ; une panique est notée au journal, Windows
  reçoit 0, et le code du logiciel reste en place pour les messages suivants.
- **Essai** : `un_recepteur_qui_panique_ne_fait_pas_tomber_la_procedure`.
- **Vu en même temps, pas un défaut** : une liste d'arguments vide (`cbData = 0`) arrive bien
  (l'adresse envoyée n'est jamais nulle), essayé entre deux processus.
- **Reste à faire** : d'autres procédures `extern "system"` (`src/bords/signe.rs`,
  `src/bords/systeme/echelle.rs`) n'ont pas cette garde ; elles n'appellent pas le code du
  logiciel, à revoir à la prochaine relecture (fait : voir plus bas).

### 12 décembre 2026 — toutes les procédures que Windows appelle sont gardées

- **Par** : Claude Opus, dans la session de l'audit de suivi (racine).
- **Corrigé** : une seule garde, `sans_panique` (`src/bords/garde.rs`), pour les procédures
  `extern "system"` qui ne l'avaient pas : la sous-classe du signe de vie
  (`src/bords/signe.rs`), celle du changement d'échelle (`src/bords/systeme/echelle.rs`) et la
  recherche d'une fenêtre par son titre (`src/bords/systeme/fenetre.rs`, `fenetre_du_fil`). Une
  panique y est notée au journal de la sonde ; Windows reçoit une réponse sûre : 0 (message
  traité) pour les deux sous-classes, « arrêter » pour la recherche (rien trouvé).
- **Relu** : la procédure de la fenêtre cachée (`src/bords/icone/zone.rs`), sa procédure de
  plus et sa fonction de fin de session passent aussi par `sans_panique` (le code du logiciel
  reste en place) ; de même les procédures des essais (`src/bords/systeme/essais.rs`).
- **Essai** : `une_panique_ne_traverse_pas_la_garde` (`src/bords/garde.rs`) ;
  `chaque_procedure_de_windows_passe_par_la_garde` (`tests/etages.rs`) exige la garde dans
  chaque `extern "system" fn` de `src/`.
