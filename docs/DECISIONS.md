# Décisions

Les exceptions aux règles de propreté (`#[allow]`, `// VERROU`, états globaux) que `refonte` a
reçues, et pourquoi. Une branche qui en ajoute écrit ici ce qu'elle ajoute ; le compte est tenu
par `verifier-branche`.

## Le report de `main` (docs/REPORT.md)

1. **Lot 0, le journal commun**, repris tel quel (11 déc.) :
   - quatre `#[allow]` : deux dans ses programmes d'essai, où un plantage est l'échec voulu ;
     `unsafe_code` dans `bord/appels.rs`, le seul endroit qui appelle Windows ; `deprecated` sur
     `SipHasher`, le seul de la bibliothèque standard qui prend une clé (`nettoyage/caches.rs`) ;
   - deux `// VERROU` (`partage.rs`) : la file, que le crochet de plantage doit pouvoir vider, et
     les noms à cacher, ajoutés par le logiciel et lus par le fil « journal » et le crochet ;
   - trois états globaux : le verrou du crochet de plantage (`plantage.rs`), un seul pour tout le
     programme comme le crochet de Rust, et deux compteurs de son programme d'essai.
2. **Lot 2, la sonde et le thème** (11 déc.), les six états globaux de `main` ramenés à deux :
   - deux états globaux : `PARTAGE` (`bords/systeme/apparence/ecoute.rs`), la fenêtre qui reçoit
     le message de Windows et celles qui suivent le thème, sur des fils sans autre lien ; et
     `REVEILS_DE_LA_LOGIQUE` (`bords/fenetres/volet.rs`), un compteur « depuis le lancement », lu
     par une fonction publique sans poignée, comme `IMAGES_DESSINEES` ;
   - un `#[allow]` : `unsafe_code` dans `tests/theme_sur_message.rs`, qui envoie un vrai message de
     Windows à la fenêtre cachée de l'essai.
3. **Lot 7, le presse-papiers** (11 déc.) ; rien dans la bibliothèque, tout dans l'essai que seul
   GitHub lance, `tests/presse_papiers_station.rs` :
   - deux `#[allow]` : `expect_used` et `panic`, parce que cet essai n'a pas de `#[test]` où clippy
     les permet ; `unsafe_code`, parce que la station et son presse-papiers passent par Windows ;
   - un état global, `ATTENTE` (`presse_papiers_station/fournisseur.rs`) : ce que la procédure d'une
     fenêtre attend avant de répondre, et Windows l'appelle sans rien lui passer qui soit à nous.
4. **Lot 4, les autres fenêtres, I** (11 déc.) : deux `#[allow]`, dans `tests/fuite/mod.rs`, aucun
   état global ni `// VERROU` :
   - `unsafe_code` : `FindWindowW`, la seule façon de retrouver la fenêtre des Paramètres depuis
     le fil de l'essai ;
   - `dead_code` : le montage `tests/fenetre_voilee` sert aussi à d'autres essais ; ceux-ci n'en
     prennent qu'une partie.
5. **Lot 5, les autres fenêtres, II** (11 déc.) : rien de neuf ; dans `tests/fuite/mod.rs`, les
   deux `#[allow]` du lot 4 couvrent un peu plus : `unsafe_code`, un clic posté sur la croix d'une
   fenêtre de l'essai (`PostMessageW`) ; `dead_code`, tout le module, partagé par trois essais.
6. **Les noms rendus internes** (11 déc.) : aucune dérogation neuve. Les essais de la racine
   passent de 487 à 485 : les filets de `tests/compatibilite/api/` qui ne retenaient que des noms
   devenus internes (constantes, types, variantes) sont retirés, vides ; aucun essai de
   comportement ne part.

## Le socle

7. *Numéro laissé vide* : sauté le 11 décembre en numérotant ; les numéros suivants restent, d'autres
   documents les citent.

8. **Les contrôles de l'espace de travail pour `interface-commune`** (11 déc.) : la racine prend
   `[workspace.lints]` comme le journal. L'interdiction d'`unsafe`, qu'elle était seule à écrire
   dans son `Cargo.toml`, y monte et vaut pour tous les paquets. Ni état global, ni `// VERROU`.
   - Partis : les `#[allow]` d'`unwrap` et d'`expect` dans les essais de `src` (`clippy.toml` les
     permet déjà) et `unsafe_code` sur les façades `echelle`, `horloge`, `systeme` et `zone`, où il
     n'y a plus d'`unsafe`.
   - Dans `src`, une dérogation neuve : `string_slice` sur un essai de
     `bords/fenetres/essais/panique.rs`, dont une coupe ratée est le sujet.
   - Dans les exemples, `print_stdout` et `print_stderr`, fichier par fichier : les huit qui
     écrivent ce qu'ils ont fait.
   - Dans `tests/`, les mêmes, là où un essai dit qu'il est sauté ou ce qu'il mesure :
     `print_stderr` dans `boucle_relancee`, `comportements`, `entrees_fabriquees`,
     `fenetres_en_rafale`, `fuite/mod`, `polices`, `polices_windows10` et `references` ;
     `print_stdout` dans `fenetre_ouverte_sans_image`, `presse_papiers_station`,
     `repos_sans_dessin`, `repos_sans_reveil` et `volet_cache_au_repos`.
   - Dans `tests/`, `let_underscore_must_use` : `compatibilite` (des types vérifiés, rien n'est
     lancé) ; `entrees_fabriquees` et `presse_papiers_station`, que seul GitHub lance (un appel de
     Windows raté se voit à ce qui est vérifié ensuite) ; `zone_affichage` (`TranslateMessage`).

9. **Les fonctions du cœur qui ne servaient plus qu'à leurs essais** (11 déc.) : retirées
   (`SuiviDesIcones::nombre`, `clics::evenement`, `Surveillance::des_delais`, `texte_sur`,
   `Rectangle::{RIEN, taille, contient, touche}`). `ic-coeur` perd un essai, celui de `texte_sur`.
   `clics::evenement` doublait `Message::de` (`bords/icone/decodage.rs`), dont l'essai reprend les
   cas.

## Les corrections de l'audit du 12 décembre

10. **La mesure de sobriété** (A12-3, 12 déc.) : un `#[allow]` neuf, `print_stdout` et `print_stderr`
    dans `examples/mesure_sobriete.rs`, un neuvième exemple qui écrit ce qu'il mesure (comme les
    huit du point 8). Ni état global, ni `// VERROU`.

11. **Les règles venues des bords** (A12-8, 12 déc.) : les essais de la racine passent de 503
    à 489. Les quatorze qui manquent ne sont pas perdus : ils ont suivi leurs règles dans le
    cœur (`gestes::attentes`, `gestes::lancement`, `gestes::simple`, `secours`,
    `theme::marque`), réécrits à des heures inventées, avec d'autres ; l'ensemble passe de 969
    à 988. Aucune dérogation neuve.

12. **Le journal** (12 déc., A12-31 et A12-33) : aucune dérogation neuve ; deux exceptions, déjà
    là, écrites au plan :
    - les deux états globaux du crochet de plantage (`journal/src/plantage.rs`) : `UN_A_LA_FOIS`
      (déjà compté au 1) et `CE_FIL`, le rôle de chaque fil, un par fil, qui n'était ni commenté ni
      compté. Rust n'a qu'un crochet pour tout le programme et l'appelle sans paramètre : sans eux,
      deux journaux ouverts ensemble se feraient perdre l'un l'autre, et le crochet ne saurait pas
      si c'est le fil « journal » ou celui d'un plantage qui plante. `docs/ORGANIGRAMME-JOURNAL.md`
      §5 et §6 le disent ;
    - l'attente des noms lents (`noms.rs`, `Savoir::Rapides`, `Bord::noms_lents`), qui ne sert plus
      qu'aux essais depuis qu'aucun nom n'est demandé au réseau : gardée et marquée
      `JAMAIS EN PRODUCTION`, car `Bord` est public (les essais de KVMSoft et de PowerPeek
      l'implémentent : retirer `noms_lents` les casserait), et un nom lent, s'il revenait, ne
      doit pas retenir le journal. Ses deux essais restent.

13. **Les nombres qui restent dans les bords** (A12-8, 12 déc.) : les règles de l'ouverture du
    volet et du petit menu sont passées au cœur (le focus redemandé, les images de préparation et
    de mise en place, l'image bloquée, l'écart du petit menu, l'icône supposée autour de la
    souris, le coin d'arrivée sur l'écran de l'icône, la taille au pixel près, la cadence des
    fondus, l'attente bornée de la fermeture et son regard ; `docs/ORGANIGRAMME.md`, bloc D).
    Restent dans les bords, voulus : les nombres de la mécanique de Windows, qui ne décident
    rien de ce que voit l'utilisateur et que seul un essai sur Windows vérifierait :
    - les essais du presse-papiers tenu par un autre programme (`ESSAIS`, `ENTRE_DEUX_ESSAIS`,
      `src/bords/systeme/presse_papiers.rs`) ;
    - le regard du veilleur sur les boutons de la souris (`PAS_DE_VEILLE`,
      `src/bords/fenetres/volet/veille.rs`) ;
    - la pause d'une attente de Windows qui échoue (`src/bords/systeme/reveil.rs`) et celle de
      l'attente d'un verrou (`src/bords/verrou.rs`) ;
    - la borne de la file d'événements d'une zone d'icônes (`src/bords/icone/zone.rs`) ;
    - la taille d'un `DWORD` lu dans un message de Windows (`src/bords/icone/horloge/principal.rs`).
    Aucune dérogation neuve ; les essais du cœur augmentent (rien n'est retiré).

14. **Windows seulement, sauf le cœur** (12 déc.) : la racine ne compilait pas hors de Windows
    (`src/bords/unique.rs`, `src/bords/fenetres/toutes_faites.rs` prennent `windows` et
    `eframe`, qui ne sont des dépendances que sous Windows), et rien ne le contrôlait. Choix :
    `compile_error!` hors de Windows au début de `src/lib.rs`, une phrase claire avant les
    erreurs d'imports. La bibliothèque est une interface de Windows 11 : la rendre portable
    demanderait des garde-fous partout, pour aucun logiciel. Le cœur reste portable : il ne
    prend ni `windows` ni egui (`tests/etages.rs`), et compile pour Linux (`cargo check -p
    ic-coeur -p journal-commun-coeur -p journal-commun --all-targets --target
    x86_64-unknown-linux-gnu`, essayé le 12 déc.). Le programme d'essai du journal, vide hors de
    Windows comme le journal, n'y a pas de `main` (`#![cfg_attr(not(windows), no_main)]`). Ni
    dérogation, ni état global neufs.
    Suite (12 déc.) : les branches `cfg(not(windows))` de la racine, jamais compilées, sont
    retirées (`ReveilDuFil` à soi, l'alias `fenetres::Reveil`, les replis du garage, des
    fenêtres, du thème et des effets d'animation), avec les `cfg(windows)` de `src/` et des
    exemples, devenus vrais partout où la racine compile. Restent, voulus : le seul
    `cfg(not(windows))` de la racine, celui du `compile_error!` ; les sections
    `[target.'cfg(windows)']` de `Cargo.toml` (hors de Windows, `cargo` ne va pas chercher ces
    paquets et l'erreur claire arrive seule) ; le `#![cfg(windows)]` en tête de chaque essai de
    `tests/` qui ouvre des fenêtres ou lit Windows : il dit, dès la première ligne, que l'essai
    ne vaut que sous Windows, et `tests/compatibilite.rs` ne change pas.

15. **Le journal, après l'audit de suivi** (A12b-21 à A12b-33, A12-35, 12 déc.) : aucun
    `#[allow]` neuf, aucun état global neuf, aucun essai retiré.
    - **Une seule attente réelle reste dans les essais du journal** (hors l'attente d'un autre
      programme, qu'aucune horloge imitée ne commande) :
      `un_fichier_tenu_seul_un_instant_s_attend` (`journal/src/essais/vrai_disque.rs`) garde le
      vrai fichier, sans partage, 30 ms, pour que l'écriture d'à côté le trouve tenu et attende.
      C'est le vrai disque de Windows : aucun signal ne dit que l'autre a essayé et attend. Sans la
      pause, l'essai passerait encore, mais sans plus rien prouver. Toutes les autres attentes
      passent par le temps du PC imité, que l'essai arrête et avance.
    - L'état global du programme d'essai (`RATTRAPE`, `journal/programme-d-essai/scenes.rs`, déjà
      là) devient un verrou et son signal, au lieu d'un drapeau relu en boucle.
    - Des noms deviennent visibles dans le paquet (`pub(crate)`), pour les essais seulement :
      `Fil` et `ce_fil` (`plantage.rs`), `ARRET` et `RELECTURE` (`journal.rs`), `calme` et
      `savoir` (`partage.rs`).
    - `nettoyage::plantage_seul` reste publique, mais passe par les règles : aucun texte reçu ne
      devient un `Nettoye` sans elles (les comptes, écrits par le code, à part).

16. **Les nombres du dessin** (12 déc.) : une mesure du dessin qui revient (dans deux fonctions
    ou plus) ou qui recopie une valeur déjà nommée est une constante du cœur, à côté des autres
    (`ic_coeur::theme::mesures`, et `theme::tailles` pour le texte et les icônes). Restent écrits
    sur place, voulus :
    - un nombre qui ne sert qu'à un endroit et ne dit qu'une chose de cet endroit (la hauteur
      d'une ligne dans un seul dessin, une marge d'un seul cadre, la largeur d'une seule liste) :
      il se lit là où il agit, et le nommer au cœur n'en ferait pas une règle commune ;
    - un nombre répété dans une seule fonction : une constante locale ou une variable, une seule
      copie ;
    - les constantes déjà nommées d'un seul fichier (`seuils.rs`, `menu_choix.rs`,
      `pastilles.rs`, `signaler.rs`…) : une seule copie chacune ;
    - ce qui n'est pas une mesure : le trait d'un point, les mélanges de couleurs et les
      opacités, les tailles des essais, la toile de mesure des captures, les bornes techniques
      (le logo en pixels, l'échelle d'une capture).
    Aucun changement visible : les images de référence ne changent pas. Ni dérogation, ni état
    global neufs.

17. **Le relevé des dérogations** (12 déc., demandé par l'audit de suivi) : `verifier-branche`
    compte 21 `#[allow]`/`#[expect]` hors des fichiers d'essais. Chacun a sa ligne ici :
    - 9 dans les exemples, `print_stdout` et `print_stderr` : les huit du n° 8 et
      `mesure_sobriete.rs` (n° 10) ;
    - 5 dans le journal (n° 1) : `deprecated` sur `SipHasher` (trois fois,
      `nettoyage/caches.rs`), `unsafe_code` dans `bord/appels.rs`, et le programme d'essai ;
    - 7 dans `src`, venus de `main` tels quels :
      - `unsafe_code` sur le module des bords (`lib.rs`), le seul endroit qui appelle Windows,
        chaque appel commenté ;
      - `result_unit_err` dans `bords/fenetres/canal.rs` : la seule erreur possible est que plus
        personne ne peut envoyer ;
      - `too_many_arguments` sur cinq fonctions de dessin (`briques/appareil.rs`,
        `controles/base.rs`, `controles/cartes.rs`, `couleurs.rs`, `pastilles.rs`) : chaque
        argument est une donnée distincte du dessin, et celle de `couleurs.rs` est prise telle
        quelle par les logiciels.
    `main` en comptait 16 ; la hausse vient des exemples, la baisse des façades de `src` (n° 8).

## Les corrections du deuxième audit de suivi

18. **Les dernières règles du produit dans les bords** (A12-8, 12 déc.) : passent au cœur, avec
    leur essai, ce que les bords décidaient encore de ce que voit l'utilisateur :
    - Échap dans les fenêtres toutes faites (`gestes::toutes_faites::apres_echap`) et dans le
      volet et le petit menu (`gestes::ouverture::fermer_sans_choix`) ;
    - les marges de la barre de la lecture (`mesures::LECTURE_BARRE_MARGES`), la hauteur d'une
      fenêtre simple à son ouverture (`gestes::simple::HAUTEUR_A_L_OUVERTURE`), celles du volet
      et du petit menu avant leur mesure (`mesures::VOLET_HAUTEUR_AVANT_MESURE`,
      `MENU_HAUTEUR_AVANT_MESURE`) et la taille de « Signaler un problème »
      (`gestes::signaler::TAILLE`, `TAILLE_MIN`, repris à leur chemin `signaler::TAILLE`) ;
    - la coupe du message d'une panique au journal (`gestes::secours::message_de_panique`,
      `PANIQUE_SIGNES`) ;
    - le battement d'un fil qui attend ses demandes (`gestes::sonde::BATTEMENT_EN_ATTENTE`).
    Restent dans les bords, en plus de la liste du n° 13, les bornes de la mécanique de Windows
    et d'egui, qui ne décident rien de ce que voit l'utilisateur :
    - les images dessinées cachées avant de montrer une fenêtre (`autres_fenetres::IMAGES_CACHEES`,
      publique : Vocalis la prend) : ce qu'il faut à egui pour mettre en page puis dessiner ;
    - la cadence de la mesure de la mémoire d'egui (`MESURE_EGUI_TOUTES_LES`,
      `src/bords/fenetres/volet/memoire.rs`) ;
    - l'écart d'un point sous lequel la hauteur d'une fenêtre simple n'est pas redemandée à
      Windows (un arrondi, pas une mesure) ;
    - les tailles d'icône de Windows bornées (`src/bords/icone/image.rs`), la minuterie d'au moins
      une milliseconde (`src/bords/icone/horloge/principal.rs`), la file des messages du poste
      (`CAPACITE`, `src/bords/poste.rs`) et les tampons des noms de Windows
      (`src/bords/systeme/fenetre.rs`, `registre.rs`) ;
    - le logo de 32 pixels des Paramètres (`src/bords/fenetres/parametres.rs`), déjà au n° 16.
    Ni dérogation ni essai retiré ; le faux moteur des essais apprend à presser une touche
    (`TOUCHES`, dans son bloc d'état global d'essai déjà compté).
19. **Une seule réponse pour les glyphes** (A12c-15, 12 déc.) : `polices::icone_disponible` ne
    lit plus la police d'icônes elle-même ; elle pose les polices lues au démarrage dans un
    contexte d'egui à elle et demande au dessin (`dessin::polices::icone_posee`). Son état
    global change sans s'ajouter : la table des réponses retenues (`REPONSES`) devient ce
    contexte (`POSEES`, `src/bords/systeme/polices.rs`, commenté `// ÉTAT GLOBAL`).
20. **Les attentes des essais** (A12c-19, 12 déc.) : une attente d'événement dans un essai a une
    borne d'échec seulement (`BORNE` dans les essais de la sonde et du copier-coller, `GESTE` et
    `FIGE` dans ceux des verrous), jamais la durée qu'il faudrait à un PC rapide ; un essai qui passe n'attend que l'événement. Restent à délais réels, écrits :
    les essais qui ouvrent de vraies fenêtres (`tests/`, cachées ou hors de l'écran), ceux qui
    mesurent une propriété de vitesse (`disque_local_repond_vite`,
    `fenetre_bloquee_ne_retient_pas_la_fermeture`), dont trois bornes dites ici :
    `un_programme_lent_ne_fige_rien` (`b.pire` sous 500 ms : le fil de l'interface ne doit jamais
    attendre le programme lent, qui met plus de 2 s à répondre ; la borne est quatre fois plus
    courte que cette lenteur inventée) et `fermer_n_attend_pas` (la fermeture sous 500 ms, pour
    une lecture qui traîne 1,5 s), tous deux dans `src/bords/presse_papiers/essais.rs`, et la
    surveillance des fils de la sonde (`src/bords/sonde/essais.rs`, sous 5 s : les tours
    s'enchaînent sans dormir, avec des instants inventés). Leur raison : la propriété vérifiée
    est justement de ne pas attendre, donc une durée mesurée est la seule preuve ; un PC lent
    les fait échouer à tort seulement s'il perd plusieurs secondes sur un geste sans attente, ce
    qui est lui-même le défaut cherché ; et ceux qui vérifient qu'une chose *ne*
    vient *pas* en laissant passer un peu de temps (`Banc::laisser`) : un PC lent les fait
    passer à tort, jamais échouer. La création différée après une destruction
    (`autres/essais.rs`, `autres/essais/relance.rs`) dort au moins `APRES_DESTRUCTION` : une
    attente minorée, qui ne peut pas échouer par lenteur, sauf le premier tour sans création,
    qui suppose moins de `APRES_DESTRUCTION` entre trois images.

21. **Le journal après le deuxième audit de suivi** (12 déc.) :
    - **Un `#[allow(deprecated)]` de moins** : l'essai de SipHash de `nettoyage/caches.rs`
      n'appelle plus `SipHasher` lui-même, il compare `Sel::empreinte` à des valeurs écrites en
      dur. Le relevé du n° 17 en compte un de moins : deux `deprecated` dans `caches.rs`, au
      lieu de trois.
    - **`Disque::creer_sel`** : une méthode de plus au trait du disque (crée le sel s'il n'existe
      pas, jamais ne le remplace). Deux lancements qui démarrent ensemble ne gardent qu'un sel
      (`docs/SECURITE.md`, les parades du journal).
    - **`plantage::a_noter`** devient visible dans le paquet (`pub(crate)`), pour l'essai qui
      fige le choix du crochet de plantage selon le fil (`essais/plantage.rs`).
    - **Les essais ne comptent plus les lectures de l'horloge** : « au moins » tant de lectures,
      puis la conséquence ; pour attendre une fin, `BordImpose::avancer_jusqu_a` avance le temps
      arrêté d'une lecture de l'heure à l'autre, au plus mille fois (une borne, jamais un délai).
    - **Restent liés au vrai temps, voulus** : l'attente de 30 ms de `vrai_disque.rs` (n° 15) ;
      la borne de `essais/plantage.rs` (le secours a fini bien avant `LONGTEMPS`, deux minutes :
      une borne large contre un blocage, pas une mesure) ; les bornes de vitesse du cœur
      (`tests/essais/bornes.rs`, `tests/essais/noms.rs`), dont la vitesse est l'objet même ; la
      boucle du vrai PC qui attend que le temps écoulé change (`bord/ce_pc.rs`), bornée en
      nombre de lectures.
    - Ni état global neuf, ni essai retiré : le nombre d'essais monte (treize de plus dans le
      journal et son cœur).

22. **Le nettoyage du journal après sa relecture de sécurité** (12 déc.) :
    - **Une suite de paires lue une fois, prouvée par un compte** : `adresses::paires` ne repart
      plus de chaque paire d'un vidage d'octets sans lettre (`00 00 00 …`). La preuve qu'elle ne
      traîne plus est un compte, pas une durée : l'essai
      `un_vidage_d_octets_n_est_lu_que_deux_fois` (`src/nettoyage/adresses.rs`) compte les
      paires lues sur une ligne de 4 000 paires (deux fois la ligne, au lieu de huit millions).
      La borne de temps reste, en filet : le motif `00 ` dans `PIEGES` (sous le seuil commun de
      20 s) et `un_vidage_d_octets_ne_traine_pas` (`tests/essais/bornes.rs`), plus serrée.
      **Depuis le 28 déc.**, cette borne juge la croissance, plus la machine : une ligne de `n°`
      lue en 1,3 s sur un PC en prenait 2,3 sur une machine de GitHub, et l'essai échouait. Au-delà
      de 2 s (`COMPARE_DES`), la ligne est comparée au même piège quatre fois plus court : plus de
      huit fois son temps est refusé (la ligne en demande quatre, son carré seize) ; 20 s
      (`DUREE_MAX`) le sont toujours, et un refus se mesure deux fois (un gel ne dure pas). Le plafond
      était de 10 s jusqu'au 30 déc. : une machine de GitHub, près de deux fois plus lente pour toutes
      les suites, a mis 13,1 s, soit 4,5 fois le quart. Vu échouer, avant cette seconde
      mesure, avec un travail au carré (18 fois) et avec la borne de relecture retirée (`RELUES`, 14 fois).
    - **Un module d'essais dans `adresses.rs`** : le compte des paires lues a besoin des
      fonctions privées `depart_de_paires` et `suite_de_paires` ; comme pour `caches.rs`, ces
      essais sont dans le fichier, sous `#[cfg(test)]`.
    - Ni état global neuf, ni dérogation neuve, ni essai retiré.

23. **Les annonceurs après le troisième audit de suivi** (12 déc.) :
    - **La table `ANNONCEURS` devient visible** (`journal_commun_coeur::nettoyage::ANNONCEURS`,
      avec `Annonceur` et `Colle`, champs compris) : décision de l'Atelier Master, pour que les
      propriétés tirent leurs annonceurs de la table elle-même et non d'une copie. Une constante
      sans effet sur le PC : le cœur reste pur. Aucun logiciel n'a à s'en servir.
    - **Un chiffre collé n'annonce que derrière une abréviation** (la colonne `chiffre` de la
      table : « n° », « nº », « SN », « S/N », « S.N. », « Ser. No. »), et seulement si le
      morceau collé a un chiffre et au moins `MORCEAU_MIN` signes (décision de l'Atelier Master
      pour la règle ; le choix des mots, ici). Raison du choix : un chiffre ne prolonge une
      abréviation en aucun autre nom, et c'est avec elles que l'écriture collée est courante
      (« n°12345 ») ; un mot entier suivi d'un chiffre est le plus souvent un nom du code
      (`serial0`, `key1`, `Number2`). Ce qui reste est écrit dans `docs/SECURITE.md`, « Ce qui
      n'est pas couvert ».
    - **Ce choix est remplacé** (quatrième audit de suivi, décision de l'Atelier Master) : un
      chiffre collé derrière **tout** annonceur, mot entier ou abréviation, se pèse exactement
      comme derrière un mot ordinaire et un blanc, par la seule règle des morceaux (`ressemble_a_un_numero` :
      `MORCEAUX`, `MORCEAU_MIN`, `CHIFFRES_MIN`) ; la colonne `chiffre` disparaît. `n°2`,
      `serial0`, `key1` restent lisibles ; `key2048`, `serial8250` sont cachés (le prix). Un point,
      un tiret ou un souligné juste derrière l'annonceur valent un blanc (`SEPARE_LA_VALEUR`) ;
      derrière un point, même un annonceur qui annonce toujours pèse sa valeur, pour qu'une fin
      de phrase reste lisible (« la série. Ensuite »). `’` et `›` rejoignent `FERMANTS`.
    - **Remplacé** (cinquième audit de suivi, A12f-1) : l'exception du point n'était pas de
      l'Atelier Master, dont la règle disait seulement qu'un point vaut un blanc ; elle venait de
      la passe de correction. Décision de l'Atelier Master : pas d'exception (n° 25).
    - **Les fermants à part des guillemets droits** : `”`, `»`, `)`, `]` ne font que fermer un
      mot (`FERMANTS`), l'annonce continue derrière eux ; un guillemet droit ouvre aussi bien
      qu'il ferme, et garde sa règle (`GUILLEMETS`).
    - Ni état global neuf, ni dérogation neuve ; aucun essai retiré : les formes écrites à la
      main (`ANNONCES`, 43) sont remplacées par celles que la table donne (plus de mille), et
      deux essais exacts et une garde (`chaque_annonceur_a_ses_formes`) s'ajoutent.

24. **Aucune attente des essais du journal sans fin** (12 déc.) : l'essai
    `le_rapport_attend_un_instant` (`journal/src/essais/reprise.rs`) bloquait de temps en temps
    pour toujours. Son fil de rapport lisait l'heure en finissant, et l'essai le croyait fini sur
    `JoinHandle::is_finished`, qui ne devient vrai qu'un peu après : l'essai voyait la lecture,
    trouvait le fil pas encore fini, avançait le temps et attendait une lecture qui ne venait plus ;
    il échouait au bout de `LONGTEMPS`, puis l'arrêt de son journal, mesuré au temps arrêté avec
    le disque imité encore fermé, attendait sans fin. La règle, pour les outils d'essai du journal
    (`journal/src/essais/outils.rs`, `journal/src/essais/fils.rs`) et les essais qui s'en
    servent, puis, depuis le cinquième audit de suivi (A12f-4), pour les essais par la façade
    (`journal/tests/essais`) et le programme d'essai (`journal/programme-d-essai`) : aucune
    attente sans borne, sauf celles voulues, dites plus bas.
    - **Un fil d'essai se lance par `lancer`** (ou `BordImpose::lancer`, qui lit l'heure en
      finissant) et s'attend par `FilDEssai::finir` ou `FilDEssai::issue` : `LONGTEMPS` au plus,
      puis un échec qui le dit ; jamais `spawn` et `join` nus. Il se dit fini (`FilDEssai::fini`)
      **avant** sa dernière lecture de l'heure : `BordImpose::avancer_jusqu_a` ne s'arrête que
      sur une condition devenue vraie avant la lecture qui la suit.
    - **`Porte::passer`** attend `LONGTEMPS` au plus, puis échoue.
    - **`vider`** se mesure à une vraie montre, comme `attendre_le_calme` : borné même au temps
      arrêté.
    - **Le temps arrêté qui ne bouge plus depuis `LONGTEMPS`** (`Pc::pris`) : l'essai est pris.
      Qui lit l'heure échoue en le disant ; s'il échoue déjà (l'essai se déroule, et son journal
      s'arrête), le temps repart pour lui, et l'arrêt finit à son terme (`ARRET`).
    - **Un échec rattrapé se dit quand même** : celui d'une porte ou du temps pris peut tomber
      sur le fil « journal », qui rattrape ses plantages ; le banc (`Banc`, en disparaissant à la
      fin de l'essai) le dit alors, et l'essai échoue au lieu de passer avec deux minutes de
      retard.
    - Les fils des essais du vrai disque (`vrai_disque.rs`) passent aussi par `lancer` : si l'un
      plante avant leur départ commun (`Barrier`), l'essai n'attend plus sans fin les autres,
      restés bloqués. Leur point de jonction (`jonction`, `cmd /C mklink /J` ; sixième audit de
      suivi, A12g-3) s'attend comme un programme d'essai : `try_wait` jusqu'à `LONGTEMPS`, puis
      `Child::kill` par son handle et un échec qui le dit.
    - Ni état global neuf, ni dérogation neuve ; un essai de plus
      (`un_fil_d_essai_se_dit_fini_avant_de_lire_l_heure`). `Partage::vider_selon` (le vidage
      mesuré à une montre donnée) s'ajoute au paquet, pour `vider`.
    - **Les essais par la façade** (cinquième audit de suivi, A12f-4) : chaque programme
      d'essai se lance par `Dossier::demarrer` ou `Dossier::lancer`, et s'attend par
      `Lance::finir` : `LONGTEMPS` au plus (deux minutes), en regardant sa fin (`try_wait`) ;
      au-delà, il est arrêté par son handle (`Child::kill`, jamais par son nom) et l'essai échoue
      en le disant. S'il vit encore quand l'essai échoue avant (une assertion), il est arrêté de
      même (`Lance`, en disparaissant). Une réponse attendue de lui (la scène `a-la-demande`) se
      lit à part et s'attend `LONGTEMPS` au plus. Le programme d'essai attend sa scène
      `rattrape` `LONGTEMPS` au plus, puis échoue en le disant. Restent sans fin, voulues : la
      scène `sans-noms` (les noms à cacher n'arrivent jamais ; le programme finit par son
      plantage) et la scène `bloque` (elle ne finit jamais : l'essai
      `un_programme_d_essai_qui_ne_finit_pas_est_arrete` prouve l'arrêt à la borne). Un essai de
      plus, ni état global neuf, ni dérogation neuve.

25. **Les annonceurs après le cinquième audit de suivi** (13 déc.) :
    - **Pas d'exception pour le point** (A12f-1, décision de l'Atelier Master) : un point juste
      derrière l'annonceur vaut un blanc, aussi pour un annonceur qui annonce toujours, qui cache
      donc tout (`S/N. ABCDEFGH`, `S/N. 123`, `Serial. 123`). Le prix, assumé et écrit comme
      celui d'« une série de 3 essais » : « la série. Ensuite » devient « la série. #numéro-… ».
    - **Une ouverture collée vaut un blanc** (A12f-2) : un guillemet, une parenthèse ou un
      crochet qui ouvre, collé derrière un mot ordinaire de la table, vaut un blanc
      (`SEPARE_LA_VALEUR`) : `n°(12345678)`, `numéro"12345678"`, `N°«12345678»` sont cachés,
      `n°(3)` reste. `‘` et `‹` rejoignent `DERRIERE_LA_CLE`, comme les autres ouvertures.
    - **Ce qui est collé derrière un mot fermé se pèse comme collé au mot** (A12f-2) :
      `(n°)12345678`, `[SN]7XYZ1234`, `«série»12345678` sont cachés ; `(n°)2`, `«série»2`
      restent (`annonce_derriere`).
    - **Une lettre collée derrière un annonceur écrit avec un signe se pèse** (A12f-3, choix de
      la passe de correction, que le brief de l'Atelier permettait, plutôt qu'écrire la
      limite) : « S/N », « N° », « Nº », « S.N. », « Ser. No. » ne se prolongent en aucun autre
      mot, donc une lettre collée se pèse comme un chiffre collé (`N°ABC123`, `S/NABC123`
      cachés ; `N°ABC` reste ; `ecrit_avec_un_signe`). Derrière un mot fait de lettres seules,
      une lettre collée le prolonge (« SNMP », « serialize ») : ce n'est plus l'annonceur. La
      raison écrite dans `docs/SECURITE.md` (« Ce qui n'est pas couvert ») est corrigée en même
      temps.
    - **Le premier mot de la table qui annonce l'emporte** : quand deux mots sont écrits au même
      endroit (« S.N. », ou « SN » suivi d'un point), `cle_valable` essaie chacun dans l'ordre
      de la table (`apres_la_cle` les donne tous) ; `SN.7` est « SN » suivi d'un point, et il est
      caché, comme `SN 7`.
    - Ni état global neuf, ni dérogation neuve ; aucun essai retiré : trois essais exacts
      s'ajoutent, et `formes` tire les nouvelles formes.

26. **Les annonceurs après le sixième audit de suivi** (13 déc., décisions de l'Atelier Master) :
    - **`>` et `\` valent un blanc** derrière un mot ordinaire (A12g-1), et **`{`, `<`, `„`,
      `‚`** rejoignent `DERRIERE_LA_CLE` et `SEPARE_LA_VALEUR` : `<numero>12345678</numero>`,
      `<key>ABCD-1234-EFGH</key>`, `n°{12345678}`, `serial<7XYZ1234>`,
      `numéro\"12345678\"` sont cachés. La balise qui ferme (`</serial>`) n'arrête pas le
      champ (`fin_du_champ`) : sans cela, le mot de la balise qui ferme, un annonceur, finissait le
      champ, et un morceau de la balise restait collé derrière l'empreinte.
    - **Le point final d'un mot de la table vaut un point derrière l'annonceur** (A12g-2) :
      « S.N. », « Ser. No. » (et « SN. ») annoncent quoi qui les suive, sauf `;` ou `|`, qui finissent
      le champ (`finit_par_un_point`) ;
      `S.N.ABCDEFGH`, `S.N.123`, `Ser.No.ABCDEFGH` sont cachés, comme `S.N. ABCDEFGH`.
      `annonceurs_ecrits` ne tire plus ces mots avec un collé court jugé lisible.
    - Ni état global neuf, ni dérogation neuve ; aucun essai retiré : deux essais exacts
      s'ajoutent, et `formes` tire la balise (`<mot>…</mot>`) et les nouvelles ouvertures.

## Le banc d'essai des vérifications à la main

27. **Le banc d'essai et le thème sans winit** (15 déc.) :
    - **Le banc** (`examples/banc/`, lancé seulement sur GitHub par `.github/workflows/banc.yml`) :
      le lancement, l'ordre et les verdicts dans `banc.rs`, chaque vérification dans son fichier
      (`banc/`), ce qui touche Windows dans `bord/`, par sujet. Quatre `#![allow]` au haut de
      `examples/banc/main.rs`, la racine, valent pour tous ces fichiers. `expect_used`,
      `panic`, `indexing_slicing` et `too_many_lines` : un banc d'essai, que tout échec arrête.
      `let_underscore_must_use` : un appel de Windows raté se voit à ce que le banc relève
      ensuite. `print_stdout` : il écrit ses verdicts. `unsafe_code` : les gestes, le
      presse-papiers, les points de l'écran et les fils de `demo` passent par Windows. La garde
      `sans_panique`, recopiée, couvre son seul rappel de Windows. Aucun état global.
    - **Le thème de Windows n'est plus lu par winit** (C-127) : la bibliothèque le lit déjà
      elle-même, une fois par changement, sur la fenêtre cachée de l'icône. winit 0.30 le relisait
      à chaque `WM_SETTINGCHANGE` reçu par chacune de ses fenêtres, et chaque changement qu'il y
      voyait réveillait la logique du volet une fois de plus. Une sous-classe
      (`bords/systeme/theme_winit.rs`, comme `echelle` et `signe`) envoie ce message droit à la
      procédure par défaut de Windows, sur le volet, les Paramètres et les autres fenêtres.
      egui reçoit son thème de la bibliothèque (`ctx.set_theme`), la barre de titre de
      `habiller`. Essai : `bords::systeme::essais::le_theme_n_arrive_jamais_a_winit`. Ni état
      global, ni dérogation neuve.
    - **Un changement du thème, une seule image** (C-127) : la fenêtre qui suit le thème est
      réveillée avec un délai d'une milliseconde (`ecoute::UNE_IMAGE`), jamais par une demande
      immédiate, pour laquelle egui fait deux images. Mesuré sur le banc (passage 8) : 2 réveils
      par changement, 0 pour un réglage sans rapport. Essai :
      `ecoute::essais::un_changement_du_theme_ne_fait_qu_une_image`.
    - **Le filet « clic en dehors » au calme** (C-132) : il relit les boutons de la souris toutes
      les 15 ms tant qu'un bouton est tenu ou que la souris ou le clavier a servi depuis moins de
      2 s (`GetLastInputInfo`, sans crochet), toutes les 100 ms sinon
      (`ic_coeur::gestes::ouverture::pas_de_veille`). Mesuré sur le banc : ce fil prenait
      presque tout le processeur d'un volet ouvert et immobile (47 M cycles en 20 s, contre 2 M
      pour tout autre fil) ; le programme entier est passé de 0,97 s à 0,31 s en 10 min.
      Essai : `la_souris_est_relue_lentement_au_calme`. Ni état global, ni dérogation neuve.
    - **Un appui plus court que le pas du calme compte aussi** (C-132, décision de l'Atelier) :
      `GetAsyncKeyState` dit, dans son bit bas, « enfoncé depuis la lecture d'avant ». Il ne sert
      qu'au pas du calme, et jamais au premier relevé d'une surveillance : un appui d'avant elle ne
      ferme rien (`Appuis::releve`). Windows **ne garantit pas** ce bit : un autre programme a pu
      le lire avant. Il ne fait donc qu'ajouter des appuis à ceux que l'état des boutons montre ;
      perdu, l'appui court est manqué, comme avant cette règle. Au calme, la place de la souris est
      lue jusqu'à 100 ms après l'appui. Essai : `un_appui_court_au_calme_compte`.
    - **Le critère de C-131 changé après un écart** (décision de l'Atelier) : la fiche voulait
      USER, GDI et poignées revenus à leur niveau après 70 ouvertures. Aux passages 7, 9 et 10 du
      banc (vraies durées), USER est passé de 50 à 56 et les poignées de 280 à 286, avec GDI
      stable. Au passage 10, un second tour de 70 n'a rien ajouté (56→56, 286→286, mémoire +0 Ko) :
      une marche, pas une pente. Le banc fait donc deux tours : au premier, +10 au plus pour chacun
      (une mise en place, une seule fois) ; au second, +3 au plus, et aucun fil de plus ; moins de
      1,4 Mo de mémoire à chaque tour ; aucune ouverture ni fermeture ratée. **L'origine de ces +6
      n'est pas identifiée**, ni celle des trois fils sans nom apparus au même tour (passage 10) :
      la bibliothèque nomme les siens. Les passages 12, 14 et 15 (49534130978,
      celui qui fait foi), en vraies durées, tiennent ce critère.
    - **Le banc n'écarte la fenêtre du volet que voilée** : la bibliothèque la montre ainsi un
      instant pour en ouvrir une autre, et le banc pouvait la prendre pour la fenêtre neuve (ce qui
      explique les trois ouvertures dites ratées au passage 11). Sans voile, elle compterait, et l'ouverture serait
      ratée. Vu aux passages 13 et 14 (5 ouvertures chacun avec le volet voilé) et 15 (1), aucune
      ratée.

## Le masquage ne dépend pas du sel

28. **Une de nos marques à empreinte ressemble toujours à un numéro** (15 déc.), trouvé par hasard
    par `le_sel_ne_change_que_les_codes`, dans `verifier-branche` :
    - Derrière un annonceur qui se pèse (`n° …`, ou un mot collé : `s/nExemple…`), ce qui suit n'est
      caché que s'il ressemble à un numéro, donc s'il a un chiffre. Une marque posée par une règle
      d'avant (`#numéro-…`, `<nom#…>`) y comptait comme un texte ordinaire : une empreinte de six
      lettres, une sur 350 environ, laissait lisible le mot écrit devant elle. L'identifiant, lui,
      était toujours caché.
    - `marques::a_empreinte` la reconnaît, et `numeros::morceau` la compte toujours comme un
      numéro : dans le doute, on cache. Rien ne change pour les empreintes qui ont un chiffre.
    - Essai : `une_empreinte_sans_chiffre_compte_comme_les_autres` (4 000 sels par texte), vu en
      échec sans la correction. Une recherche provisoire, 12 000 textes pièges et 500 sels chacun,
      retrouve le défaut sans elle et ne trouve plus rien avec. Ni état global, ni dérogation
      neuve.

## La bascule

29. **Le numéro de version reste 0.1.0 à la bascule** (15 déc., décision de l'Atelier) : les
    logiciels prennent la bibliothèque par son `rev`, jamais par son numéro. Un autre numéro leur
    ferait changer une ligne de plus, à l'aller comme au retour, sans rien leur apprendre.

## Le clic et la vraie fenêtre du volet

30. **`tests/clic_sur_le_volet.rs`** (23 déc., A14-2) : un `#[allow]` neuf, `unsafe_code` ; l'essai pose
    lui-même le style « réduite » sur la fenêtre voilée du volet (`SetWindowLongPtrW`), comme le relevé
    chez un utilisateur, et la bibliothèque ne l'offre pas (`marquer_reduite` refuse une fenêtre
    visible). Ni état global, ni `// VERROU`. Même dérogation pour `clic_sur_le_volet/sourde.rs` (S-1 du
    suivi n° 15) : une procédure de l'essai y refuse `WM_QUERYOPEN`. Retirer le seul réveil de l'essai ne
    prouvait rien : celui de `Demandes::send` remontrait la fenêtre avant que la demande soit lue.

## Le secret d'une option

31. **Un mot annonceur dans le nom d'une option n'est pas la fin d'un nom de dossier** (28 déc., périmètre
    arrêté par l'Atelier Master) :
    - `D:\x --api-key: secret` laissait lire le secret : le mot, pris pour un morceau du chemin, n'annonçait
      qu'une valeur qui ressemble à un numéro. `numeros::option` reconnaît un nom qui commence par `-`
      derrière un blanc ou un signe de `DEVANT_UNE_OPTION` (`"`, `(`, `,`, `=`…) ; ce qui le suit,
      derrière un blanc ou un signe permis (`DERRIERE_LA_CLE`), se cache alors avec ou sans chiffre,
      hors des formes de `docs/SECURITE.md`. L'erreur derrière `D:\Clé : disque plein` ou
      `D:\x-key : introuvable` se lit comme avant.
    - `token`, `password`, `passwd`, `passphrase`, `pwd`, `secret` (`SECRETS`) n'annoncent que là. Dans
      `ANNONCEURS`, ils cacheraient « token : expiré » et « password incorrect ».
    - L'exception du nom caché (`morceau_d_un_nom`) se demande avant de lire la valeur jusqu'au bout, et ne
      regarde que `RELUES` signes : le temps croissait comme le carré d'une ligne faite de noms courts à
      mot annonceur. Le prix : une erreur de plus de 1 024 signes sans `:` ni `=`, derrière un tel nom, part.
    - Une option ne cache pas moins que le même mot sans tiret : il se lit d'abord comme lui, et
      `valeur_d_une_option` ne fait qu'ajouter. Dans l'ordre inverse, `--numero (555) 000-0000` laissait
      lire la fin. **Deux exceptions** (28 déc., audits n° 19, A19-3, et n° 20, A20-1) ; dans les deux, seul se
      lit ce qui vient après la valeur de l'option, jamais la valeur :
      - *dès le premier passage*, un groupe derrière la virgule d'une liste : il passe avant la lecture du mot
        seul (plus bas). `app "cle", (4C530001234) : zorglub` part en entier ; derrière `"--cle"`, seul le
        groupe part, et `zorglub` se lit, comme derrière `"SN"`. Avant (852a269), il partait ;
      - *au second passage*, la marque d'un autre mot de la ligne fait annoncer un mot qui n'annonçait rien au
        premier, alors que l'option a déjà pris sa valeur. `app cle number`, puis `zorglub --serial x` à la
        ligne : la marque de `--serial` fait annoncer `number`, seul au bout de sa ligne, et la seconde
        ligne part. Derrière `--cle`, ou toute option (`--token number`), `number` est la valeur, il est
        déjà caché, et `zorglub` se lit. Dans `cle "ab" zorglubserial--token`, c'est `cle` lui-même qui annonce au
        second passage. Le nettoyage ne change pas : sans l'autre mot, `zorglub` se lit des deux côtés, et
        c'est une limite écrite.
      Un essai compare les deux au hasard, hors de ces exceptions
      (`une_option_ne_cache_jamais_moins_que_le_mot`) ; deux essais fixes les montrent
      (`une_option_laisse_lire_ce_qui_suit_son_groupe`,
      `une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot`).
    - Un mot annonceur écrit dans le secret d'une option ne le coupe pas, sauf s'il annonce la ligne
      d'après : derrière un chemin,
      `morceau_d_un_nom` pourrait l'écarter, et la fin du secret se lirait
      (`D:\x --password: D:\Clé : secret`). Le prix : l'option suivante part avec le secret.
    - Un mot annonceur collé par un signe à la valeur d'un autre ne la coupe plus, option ou non
      (`clé "serial", "…"`) : la marque se collait à lui, il n'annonçait plus rien au second nettoyage, et
      garder le signe laissait lire la valeur derrière la virgule. Le prix : ce mot part avec la valeur. S'il
      annonce la ligne d'après, il coupe encore, et le signe reste.
    - Derrière un nom entre guillemets, la virgule d'une liste vaut un signe pour tout mot qui annonce toujours,
      en option ou non (`"--serial", "…"`, `"SN", "…"`). Sans guillemet, elle sépare une énumération. Une
      valeur entre guillemets finit à son guillemet, sauf si elle s'ouvre par `(` ou `[` (`"(4C53)"`) : tout
      part alors jusqu'au bout de la ligne. Un groupe (`(…)`, `[…]`, `{…}`, `Some(…)`) part en
      entier, jusqu'à ce qui le referme, morceaux entre guillemets et groupes imbriqués compris
      (`"SN", ('4C53', '0001')`, `"serial", [[52, 67], [83, 91]]`) : `groupes::bout`. Un signe fermant écrit
      entre guillemets ne le ferme pas ; ni `;`, ni `|`, ni un autre mot annonceur ne le coupent, sauf celui
      qui annonce la ligne d'après. Un groupe jamais refermé part jusqu'au bout de la ligne. Derrière une
      option, le groupe passe avant la lecture du mot seul (`"--api-key", ("4C53…", "x; …")`) : « key » est un
      mot ordinaire, et sa valeur s'arrêtait au `;`. Le prix : ce qui suit ce groupe se lit, comme derrière
      `"SN"`, alors que tout partait souvent jusqu'au bout de la ligne.
    - Ce qui suit un groupe refermé se lit si quelque chose l'en sépare : la fin de la ligne, `;`, `|`, une
      virgule qui n'ouvre pas un autre groupe, un signe ou ce qui referme la liste, puis un texte qui ne
      ressemble pas à un numéro (`: disque plein`). Sinon (`(usb) 4C53…`, `(usb) : 4C53…`, `[] …`), tout
      part jusqu'au bout de la ligne : c'est peut-être la suite du numéro. Prix de la virgule et du groupe :
      - un mot ordinaire de la même ligne, ou de la ligne d'avant, n'annonce plus par hasard au second
        passage : sa valeur sans chiffre, ou de trois signes au plus, se lit comme elle se lisait déjà seule
        (`[("x-api-key", "zorglub"), ("SN", "…")]` : seul le numéro est caché) ;
      - un numéro donné en morceaux sans groupe ne perd que le premier (`"SN", "4C53…", "4C54…"`) ;
      - l'erreur écrite derrière un groupe, sans signe entre les deux, part avec lui
        (`"SN", ('4C53') disque plein`) ;
      - un mot sans chiffre, derrière un groupe et un signe, se lit (`"serial", (usb) : zorglub`).
    - Essais : `journal/coeur/tests/essais/options.rs` et `groupes.rs`, et d'autres motifs de plus dans `chemins_sans_fin`
      (`journal/coeur/tests/essais/bornes.rs`). Ni état global, ni dérogation neuve.

## Ce qui entoure un mot annonceur

32. **Une paire de signes ferme le mot, et un `|` le sépare de sa valeur** (28 déc., chantier accordé par
    l'Atelier Master ; `journal/coeur/src/nettoyage/entourage.rs` et `numeros/derriere.rs`) :
    - *La paire* (`**Serial**: …`, `{serial}: …`, `**--token:** …`) : `}` et `*` ferment le mot, comme `)` et `]`,
      **seulement si ce qui suit annonce**. Sans cette condition, un signe qui commence la valeur (`SN **;4C53…`) la
      laissait lire.
    - *Le tableau* (`| Serial | 4C53… |`) : la valeur est la case à droite ; les suivantes restent si un blanc les en
      sépare. Des cases collées partent ensemble (`INFO|serial|port ouvert|COM3` perd toute la fin de sa ligne) : un
      signe collé entre deux lettres ou chiffres ne coupe jamais une valeur. Derrière un mot ordinaire nu
      (`| clé | … |`), ou que `}` ou `*` ferme avant son signe (`| **Clé** : | … |`), la case se cache si elle ressemble
      à un numéro ; suivi aussitôt de son signe ou en option (`| Clé : | … |`, `| --key | … |`), toujours. Lire la
      colonne sous son titre demanderait de retenir les titres d'une ligne à l'autre : c'est une limite écrite.
    - *La liste dont le nom porte son signe* (`["SN:", "…"]`) : la virgule compte derrière le signe, et la valeur
      finit à son guillemet si c'est celui du nom ; sinon (`["SN:", '4C53…', "vu"]`), tout part jusqu'à la fin du
      champ. Cette virgule n'est pas une valeur : la case collée derrière elle se cache, quel que soit le signe du nom
      (`["SN:",|4C53…`, `["SN->",|4C53…`). Un `;` finit le champ, là comme ailleurs (`["SN:",;4C53…` se lit). Un
      groupe nommé, un `>` ou un `\` entre la virgule et le `|` la laissent lire (`["SN:", Some(|4C53…`,
      `["SN:",>|4C53…` ; audit n° 23, A23-2).
    - *Les guillemets typographiques vides* (`SN: «» …`) se passent, comme les droits.
    - **L'ouvrant n'est jamais cherché devant le mot**, ni `{`, ni `*`, ni le `|` de sa case. La marque du champ d'avant
      peut l'avoir pris : le mot n'annoncerait plus au second nettoyage. Avec un `|` exigé devant, 2 lignes sur
      20 000 000 changeaient au second nettoyage ; sans lui, aucune. Le prix : le titre voisin part
      (`| Serial | Nom |`), et ce qui suit un `|` écrit pour autre chose (`app --token | grep x`). Cacher un mot de trop
      vaut mieux qu'un secret lu.
    - Entre le mot et le `|`, `<`, `>`, `/` et `\` ne passent pas pour de simples signes : une balise
      (`</SERIENNUMMER> | …`) ou un chemin (`/dev/serial/|…`) perdait la phrase qui le suit.
    - Un `|` collé dans une valeur commencée lui appartient (`S/N: -|4C53…`) : elle part en entier.
    - Essais : `journal/coeur/tests/essais/entourage.rs`, et neuf motifs de plus dans `chemins_sans_fin`
      (`journal/coeur/tests/essais/bornes.rs`). Ni état global, ni dérogation neuve.

## La réponse à « Conserver ces modifications ? »

33. **Le logiciel apprend comment la question finit** : `Reglages::confirmation_finie(issue)`, vide par défaut, avec
    `IssueConfirmation::Conservee` ou `Rendue` (types repris à la racine). Sans elle, « Conserver » n'annonçait rien et
    un retour arrivait comme un changement ordinaire : un logiciel arrêté pendant la question ne pouvait pas savoir,
    au lancement suivant, que le changement n'était pas confirmé. Usage : noter « à confirmer » en recevant le
    changement, effacer la note à l'issue.
    - Une seule issue par question, après tout ce qui est remis. Une question remplacée après son délai annonce
      `Rendue` avant le nouveau changement, pour que sa note ne soit pas effacée.
    - Un réglage remis à sa valeur d'avant ferme la question sans réponse : `Rendue`.
    - `Conservee` seulement quand « Conserver » a réellement fermé la question, jamais après le délai.
    - Restent sans signal, donc avec la note : le logiciel qui s'arrête ou abandonne les Paramètres sans les fermer,
      une panique pendant qu'il reçoit le retour, et un logiciel qui agit lui-même sur le champ public
      `Parametres::confirmation`.
    - Un changement ordinaire (ou « Annuler ») pendant la question ne la ferme pas : rien n'est annoncé.
