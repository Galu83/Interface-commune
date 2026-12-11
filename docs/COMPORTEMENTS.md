# Comportements de l'Interface commune

Étape 0 de l'étude « code propre » (24 nov. 2026). Ce document dresse la liste de **ce qu'un
logiciel qui utilise la bibliothèque peut voir** : ce qu'elle montre, ce qu'elle fait, ce
qu'elle promet. Une refonte, quelle qu'elle soit, doit garder chacune de ces lignes, ou dire
pourquoi elle la change.

Pour chaque comportement, on donne l'essai qui le vérifie :

- **auto** : un test automatique, sous la forme `fichier::nom_du_test` (les fichiers `src/…`
  ont leurs tests dans le module `tests` du fichier ; `tests/…` sont les essais à part) ;
- **auto, GitHub** : un test qui ne tourne que sur GitHub (il ouvre de vraies fenêtres, ou
  fabrique de faux clics avec `ESSAI_SENDINPUT=oui`) ;
- **manuel** : vérifié à la main par le propriétaire ou une session, sans test qui le garde ;
- **essai manquant** : rien ne le vérifie aujourd'hui. Une refonte pourrait le casser sans
  qu'on le voie.

Le relevé a été fait sur la branche de l'étude, au commit de départ de `main`. Les tests sans
fenêtre (`--lib` et les essais `sans_fenetre`, `conserver`, `couleurs`, `palette_pastilles`,
`carte_info`, `polices`, `licences`, `zone_affichage`) passent tous : **254 tests, 0 échec**.
Les essais en vraies fenêtres n'ont pas été lancés sur le PC (aucune fenêtre chez le
propriétaire pendant les essais) ; ils tournent sur GitHub.

## Mots employés

- **Le volet** : la fenêtre qui s'ouvre au clic gauche sur l'icône, près de l'horloge.
- **Le petit menu** : le menu du clic droit sur l'icône.
- **Une brique** : une ligne toute faite du volet (interrupteur, appareil, pastille…).
- **La boucle des fenêtres** : le fil qui dessine toutes les fenêtres egui du logiciel.
- **Le menu de secours** : le menu natif de Windows, montré quand egui ne peut pas dessiner.
- **Un instantané** : la photo des réglages, prise pour pouvoir « Annuler ».

## 1. L'icône près de l'horloge et ses gestes

| N° | Comportement | Essai |
|---|---|---|
| C-01 | Clic gauche sur l'icône : le volet s'ouvre ; clic droit : le petit menu ; double-clic : les Paramètres. | auto : `clics::clic_gauche_droit_et_clavier`, `clics::double_clic_les_parametres` |
| C-02 | Au clavier (Entrée, Espace, touche menu sur l'icône sélectionnée), mêmes suites qu'à la souris. | auto : `clics::clic_gauche_droit_et_clavier` |
| C-03 | Si le logiciel a une fenêtre principale, le double-clic l'ouvre au lieu des Paramètres. | auto : `clics::suite_selon_la_fenetre_principale`, `zone::double_clic_la_fenetre_principale` |
| C-04 | Les messages de Windows sur l'icône (clics, clavier, info-bulle) sont lus de la même façon par l'icône seule (`horloge`) et par la zone à plusieurs icônes (`zone`). | auto : `horloge::messages_de_windows_au_logiciel`, `zone::messages_de_l_icone`, `zone::gestes_pour_les_clics_communs`, `zone::gestes_par_les_mecanismes_communs` |
| C-05 | L'icône ne clignote pas quand son image change (même image : rien n'est renvoyé à Windows). | auto : `horloge::icone_contre_le_clignotement` |
| C-06 | L'icône revient toute seule si l'Explorateur de Windows redémarre. | manuel |
| C-07 | L'info-bulle trop longue est raccourcie à la limite de Windows, sans couper un caractère. | auto : `zone::info_bulle_raccourcie` |
| C-08 | Une icône de la zone garde le même identifiant d'un lancement à l'autre (GUID tiré du nom), et deux noms donnent deux identifiants. | auto : `zone::guid_stable_et_unique` |
| C-09 | Si Windows refuse d'ajouter l'icône (elle existe déjà), la bibliothèque la modifie à la place. | auto : `zone::ajout_avec_repli_sur_la_modification` |
| C-10 | L'image de l'icône se fait depuis des pixels RVBA du logiciel. | auto : `zone::image_depuis_rvba` |
| C-11 | La fin de session de Windows (déconnexion, arrêt) est reçue et rendue au logiciel (`FinDeSession`). | auto : `zone::fin_de_session_decodee`, `zone::fin_de_session_recue_par_la_fenetre_cachee` |
| C-12 | Une fenêtre bloquée ne retient pas la fermeture du logiciel. | auto : `horloge::fenetre_bloquee_ne_retient_pas_la_fermeture` |
| C-13 | Le changement d'affichage (écran branché, résolution) est signalé au logiciel. | auto : `tests/zone_affichage::la_zone_signale_le_changement_d_affichage` |
| C-14 | Les messages venus d'un autre fil (`Reveil`, `Poste`) arrivent sur le fil principal, dans l'ordre. | auto : `horloge::code_pour_le_fil_principal` |

## 2. Une seule copie du logiciel

| N° | Comportement | Essai |
|---|---|---|
| C-15 | Une deuxième copie lancée ne s'ouvre pas : elle passe ses arguments à la première et s'arrête sans rien afficher. | auto : `horloge::second_lancement_sans_rien_dire`, `horloge::arguments_du_second_lancement` |
| C-16 | Les données reçues de la deuxième copie sont lues avec prudence (taille, texte valide). | auto : `horloge::copie_de_donnees_lue_avec_prudence` |
| C-17 | La première copie montre ses Paramètres (ou la page demandée) quand la deuxième arrive. | auto (en partie) : `tests/comportements::c17_la_premiere_copie_montre_ses_parametres` (verrou pris, demande « Paramètres » et page voulue) ; le message reçu par la copie déjà lancée demande une vraie icône : GitHub |
| C-18 | La copie unique vaut par session Windows (verrou `Local\…`) : deux utilisateurs connectés en même temps ont chacun la leur. | auto : `tests/comportements::c18_une_seule_copie_par_session` (nom exact `Local\<nom>-une-seule`, absent de `Global\`) |

## 3. Les notifications

| N° | Comportement | Essai |
|---|---|---|
| C-19 | Trois niveaux de notification (information, attention, erreur), avec l'icône de Windows qui va avec. | auto : `horloge::notification_a_trois_niveaux` |
| C-20 | Un clic sur une notification ouvre la page des Paramètres qu'elle nomme. | auto : `horloge::clic_sur_une_notification` |
| C-21 | Le bouton « Essayer » des notifications n'en montre une que si on le demande. | auto : `tests/sans_fenetre::notifications_essayer_seulement_si_demande` |

## 4. Le volet

| N° | Comportement | Essai |
|---|---|---|
| C-22 | Le volet est préparé au repos ; deux ouvertures ne le reconstruisent pas (une seule fenêtre, cachée puis montrée). | auto : `fenetres::deux_ouvertures_ne_reconstruisent_pas_le_volet` |
| C-23 | En-tête du volet : nom du logiciel en gros, version petite et grise à droite, roue dentée des Paramètres à l'extrême droite ; puis l'état en couleur ; puis les briques. Ni « Quitter » ni ligne du bas. | auto : `tests/sans_fenetre::volet_et_petit_menu_sans_fenetre`, captures de `tests/sans_fenetre::captures_pour_la_documentation` (images non comparées) |
| C-24 | Un titre long ne chevauche jamais la roue dentée. | auto : `tests/sans_fenetre::titre_long_ne_chevauche_pas_la_roue` |
| C-25 | Rien n'est coupé : la largeur suit les textes, jusqu'à une largeur maximale ; au-delà, les phrases passent à la ligne. | auto : `tests/sans_fenetre::volet_borne_grandit_avec_son_contenu`, `tests/comportements::c25_un_long_texte_passe_a_la_ligne` |
| C-26 | Volet de hauteur bornée : l'en-tête et l'état restent en place, les briques défilent, le pied reste fixe et la barre de défilement est visible. | auto : `tests/sans_fenetre::volet_borne_pied_fixe_et_barre_visible`, `tests/sans_fenetre::volet_borne_et_briques_avec_contexte` |
| C-27 | Le volet se place contre l'icône, du côté de la barre des tâches (bas, haut, gauche, droite, barre masquée), toujours en entier sur l'écran. | auto : `place::barre_en_bas`, `place::les_autres_cotes`, `place::barre_masquee`, `place::contre_l_icone`, `place::contre_l_icone_toujours_dans_la_zone`, `place::placement_du_volet` |
| C-28 | Un clic hors du volet le ferme ; un clic dedans ne le ferme pas. | auto : `fenetres::clic_dedans_ou_dehors`, `fenetres::appuis_de_souris` |
| C-29 | Un deuxième clic sur l'icône tout de suite après l'ouverture n'est pas pris pour une fermeture (garde des premiers instants, anti-rebond de 400 ms). | auto : `fenetres::garde_des_premiers_instants` |
| C-30 | Animation d'ouverture : fondu de 83 ms parti de 50 %, à sa place ; fermeture en fondu de 83 ms ; aucune animation si Windows les a coupées. | auto : `theme::courbe_rapide_puis_ralentie`, `theme::durees_de_windows`, `theme::ouverture_vive`, `theme::sans_effets_aucune_animation`, `volet::un_retard_ne_fait_pas_sauter_l_animation` |
| C-31 | La première image montrée est déjà dessinée (pas de fenêtre vide ou noire au premier clic) ; la fenêtre reste voilée tant qu'elle n'est pas vraiment montrée. | auto : `volet::premiere_image_montree_deja_visible`, `volet::voilee_sauf_montree_pour_de_vrai` |
| C-32 | Les fenêtres n'attendent pas la synchronisation verticale (le clic ne patiente pas derrière l'écran). | auto : `volet::fenetres_sans_synchronisation_verticale` |
| C-33 | Dans le volet, les flèches du clavier se comportent comme Tab (d'une brique à l'autre). | auto : `volet::les_fleches_deviennent_tab` |
| C-34 | Le logiciel peut observer l'ouverture et la fermeture du volet sans fenêtre (veilleur public). | auto : `volet::veilleur_public_sans_fenetre` |
| C-35 | Le temps d'ouverture du volet est écrit au journal. | auto : `fenetres::temps_d_ouverture_au_journal` |

## 5. Les briques du volet

| N° | Comportement | Essai |
|---|---|---|
| C-36 | Toutes les briques ont les hauteurs communes du volet de Windows 11. | auto : `briques::hauteurs_communes`, `pastilles::hauteurs` |
| C-37 | Une brique répond au clic, au clavier et rend son geste au logiciel. | auto : `briques::gestes`, `pastilles::gestes` |
| C-38 | La brique « appareil » montre une image et un bouton. | auto : `briques::appareil_avec_image_et_bouton` |
| C-39 | Les pastilles (plan des écrans) gardent les proportions des écrans, centrées dans leur zone, limitées par la largeur, quelle que soit l'origine des coordonnées ; refus d'un plan vide ; rangée quand il le faut ; petite case en couleur seule. | auto : `pastilles::plan_*` (10 tests) |
| C-40 | Le texte d'une pastille reste au même endroit, et sa lettre est lisible sur son fond. | auto : `pastilles::texte_au_meme_endroit`, `pastilles::plan_ne_deplace_pas_le_texte`, `pastilles::lettre_selon_le_fond` |
| C-117 | Un écran débranché garde sa place dans le choix illustré (rangée ou plan), en pâle (opacité 0,4) avec un bord en tirets, lettre gardée ; débranché l'emporte sur la veille. | auto : `pastilles::cases::debranche_l_emporte_sur_la_veille`, `tests/references` (`cases-debranchees-*`) |
| C-118 | Le bandeau du volet (`Logiciel::bandeau`) : pleine largeur entre l'état et les briques, fond et glyphe selon le ton, texte lisible en clair et en sombre, phrase qui passe à la ligne. | auto : `bandeau::tons_lisibles_en_clair_et_en_sombre`, `bandeau::pleine_largeur_et_phrase_a_la_ligne`, `tests/references` (`volet-ecrans-pas-vus-*`, `bandeaux-*`) |
| C-119 | Le badge « attention » d'une pastille : un triangle jaune sur le coin haut droit du carré, sans changer la hauteur ni le texte. | auto : `pastilles::badge_sur_le_coin_du_carre`, `pastilles::badge_dessine_sans_changer_la_hauteur`, `tests/references` (`volet-ecrans-pas-vus-*`) |
| C-120 | Une case « pas vue » (`EtatCase::PasVue`) : grise hachurée avec le logo « débranché », lisible en clair et en sombre, distincte de la case débranchée ; l'ancien `debranche: true` vaut `EtatCase::Debranche` ; les deux l'emportent sur la veille. | auto : `pastilles::cases::ancien_debranche_et_etat`, `pastilles::cases::pas_vue_se_distingue_et_l_emporte_sur_la_veille`, `pastilles::cases::pas_vue_lisible_en_clair_et_en_sombre`, `tests/references` (`volet-ecrans-pas-vus-*`) |
| C-121 | La sous-ligne d'un choix illustré prend la couleur de son ton (`ton_sous_ligne`), avec un glyphe pour « attention » et « problème » ; la largeur du choix compte le glyphe. | auto : `pastilles::ton_de_la_sous_ligne`, `tests/references` (`volet-ecrans-pas-vus-*`) |
| C-122 | Un choix à confirmer (`confirmer`) ouvre l'alerte du volet à la place des briques ; seul « confirmer » rend la clé ; Annuler (principal), Entrée et Échap la retirent sans rien rendre, volet ouvert ; ses boutons ne sont jamais sous la souris du clic qui l'ouvre et ne répondent pas pendant 0,5 s. | auto : `alerte::seul_confirmer_rend_la_cle`, `alerte::annuler_entree_et_echap`, `alerte::ouverte_par_le_logiciel_puis_choix_change`, `alerte::confirmation_par_la_cle`, `alerte::boutons_loin_de_la_souris`, `alerte::boutons_jamais_sous_la_souris`, `tests/references` (`volet-alerte-*`) |
| C-123 | `Poste::ouvrir_volet(cle)` ouvre le volet sans clic, sur l'alerte du choix `cle` ; déjà ouvert, il reste ouvert ; un clic sur l'icône montre le volet sans alerte. | auto : `horloge::volet_ouvert_par_le_logiciel`, `fenetres::ouvrir_le_volet_par_le_logiciel` ; manuel : en vraies fenêtres (pas encore fait) |
| C-124 | Une fenêtre ouverte « loin de » un point (`Ouverture::loin_de`) ne le couvre jamais (24 pixels de marge) et reste dans la zone de travail ; loin du point, la place d'avant. | auto : `place::fenetre_loin_d_un_point`, `place::fenetre_loin_d_un_point_trop_grande`, `place::loin_de_ne_couvre_jamais_le_point` |
| C-125 | Au repos (volet et petit menu cachés, aucune autre fenêtre), la fenêtre du volet ne fait aucune image complète (ni dessin, ni OpenGL, ni échange des tampons), même réveillée sans cesse par le logiciel, la sonde ou l'apparence : elle est marquée réduite (`systeme::marquer_reduite`) ; le volet, le petit menu et les Paramètres s'ouvrent encore ensuite. Compteur : `volet::images_dessinees`. | auto : `tests/repos_sans_dessin` (0 image en 3 s de repos réveillé toutes les 50 ms, après la préparation, le volet, le petit menu et les Paramètres ; sans la marque : 24, 20, 20, 13) |
| C-128 | Au repos, la logique de la fenêtre du volet n'est plus réveillée du tout, ni par la sonde (C-126) ni par le thème (C-127) : seuls un geste, une demande du logiciel ou un vrai changement du thème de Windows la réveillent. Compteur : `volet::reveils_de_la_logique`. | auto : `tests/repos_sans_reveil` (0 réveil de la logique et 0 image en 30 s réelles de repos, après une ouverture et une fermeture du volet, la sonde passant toutes les 100 ms ; sans le repos de la sonde : 270 réveils) |
| C-129 | Dès la préparation finie, la fenêtre du volet est cachée pour Windows (`IsWindowVisible` faux ; un autre programme ne la trouve pas par `Process.MainWindowHandle`), et pas seulement voilée et transparente : eframe la montre d'office après sa première image, et seule une image suivante la cachait. Elle est au repos (marquée réduite, C-125) et le premier clic, sans fermeture avant, l'ouvre comme d'habitude ; le temps d'ouverture ne change pas. | auto : `tests/volet_cache_au_repos` (l'image d'après la préparation retenue par le logiciel : `IsWindowVisible` faux, vrai sans la correction ; puis 0 image en 3 s de repos et le premier clic ouvre le volet : 1 image de mise en place, 8 montrées) ; `examples/mesure_ouverture` (mêmes temps avant et après) |
| C-130 | Une demande d'ouverture (volet ou petit menu) ne se perd plus en silence : pas lue plus de 3 s, elle est notée au clic suivant (une fois), et la sonde dit le fil des fenêtres bloqué s'il ne la lit pas ; lue en retard, notée ; pour la surface déjà montrée, la mise en place est relancée (encore en route) ou la surface rouverte (cachée pour Windows), sinon notée en double ; une ouverture annulée par un clic avant d'apparaître est notée. Après les Paramètres ouverts puis fermés, chaque clic ouvre encore sa surface. | auto : `tests/demande_pas_lue` (un fil des fenêtres au repos qui ne lit pas : dit bloqué avec sa dernière étape, puis « pas lue(s) » une fois ; avant : aucune ligne), `tests/volet_apres_parametres` (petit menu, volet puis Paramètres, fermés, 4 clics alternés : chacun ouvre ; demande pour le volet déjà montré notée), `fenetres::demande_pour_la_surface_deja_montree`, `fenetres::demandes_pas_lues`, `fenetres::le_canal_compte_les_demandes_pas_lues`, `sonde::un_fil_au_repos_attendu_est_de_nouveau_surveille` ; manuel : en vraies fenêtres (pas fait : le défaut lui-même n'a pas été reproduit) |
| C-41 | Les briques reçoivent le contexte du logiciel (`briques_avec_contexte`) et un pied (`briques_du_pied`). | auto : `tests/sans_fenetre::volet_borne_et_briques_avec_contexte` |

## 6. Le petit menu

| N° | Comportement | Essai |
|---|---|---|
| C-42 | Toujours le même ordre : actions du logiciel (la sienne « Ouvrir » en tête), Paramètres (E713), Rechercher une mise à jour (E895), lignes en plus (Ouvrir le journal…), Quitter. | auto : `menu::ordre_du_petit_menu`, `menu::ouvrir_le_logiciel_en_tete` |
| C-43 | Le petit menu prend les mesures des menus de Windows 11. | auto : `tests/sans_fenetre::petit_menu_aux_mesures_communes` |
| C-44 | Il s'ouvre au point du clic, toujours en entier sur l'écran. | auto : `place::petit_menu_au_point`, `place::petit_menu_toujours_dans_la_zone` |
| C-45 | Sans OpenGL (pilote absent ou cassé), le petit menu passe au menu de secours de Windows, avec les mêmes lignes numérotées. | auto : `fenetres::sans_opengl_le_menu_de_secours`, `zone::menu_windows_numerote_les_choix` |
| C-46 | Les raccourcis s'écrivent en toutes lettres (« Ctrl + Maj + K »). | auto : `tests/sans_fenetre::raccourcis_en_toutes_lettres`, `touches::*` (8 tests) |

## 7. La boucle des fenêtres et ses secours

| N° | Comportement | Essai |
|---|---|---|
| C-47 | Le volet, le petit menu, les Paramètres et les fenêtres du logiciel sont dessinés par une seule boucle ; on peut les ouvrir depuis n'importe quel fil. | auto : `fenetres::suite_des_demandes`, `fenetres::parametres_ouverts_dans_la_boucle`, `autres_fenetres::plusieurs_fenetres_et_croix` ; dans la boucle du logiciel (façon 2, vue du dehors) : `compatibilite::powerpeek::les_parametres_s_ouvrent_dans_la_boucle_sans_fenetre` |
| C-48 | Un clic sur l'icône pendant que les Paramètres sont ouverts fait ce qu'il doit (volet devant, puis retour). | auto : `fenetres::clic_avec_les_parametres_ouverts`, `fenetres::surface_devant_les_parametres_puis_retour` |
| C-49 | La fenêtre principale perdue (fermée par Windows, plantage d'egui) est refaite, et le clic qui l'a révélé ouvre quand même. | auto : `fenetres::fenetre_perdue_recreee_et_le_clic_ouvre_quand_meme` |
| C-50 | Après 3 pertes en 60 s, la bibliothèque arrête de refaire la fenêtre et passe au menu de secours ; elle réessaie au clic suivant. | auto : `fenetres::pertes_en_rafale_menu_de_secours_puis_recreee_au_clic_suivant`, `fenetres::supervision_rafale_puis_reprise_au_clic_suivant`, `fenetres::supervision_reprise_apres_rafale`, `fenetres::supervision_pertes_espacees_toujours_recreees`, `fenetres::supervision_echec_premier_tour_ou_passager` ; vue du dehors, avec une horloge inventée : `compatibilite::powerpeek::la_supervision_vue_du_dehors` |
| C-51 | Si le fil des fenêtres s'arrête, le petit menu passe au menu de secours. | auto : `fenetres::fil_des_fenetres_arrete_menu_de_secours` |
| C-52 | Quitter arrête la boucle proprement ; rien n'est préparé après « Quitter ». | auto : `fenetres::supervision_quitter`, `fenetres::rien_n_est_prepare_apres_quitter`, `compatibilite::powerpeek::la_supervision_vue_du_dehors` |
| C-53 | Une fenêtre perdue par une panique est refaite sur le même fil. | auto, GitHub : `tests/recreation_apres_panique` |
| C-54 | Les Paramètres s'ouvrent au premier essai, juste après le démarrage. | auto, GitHub : `tests/premiere_creation` |
| C-55 | Des fenêtres ouvertes et fermées sans pause ne bloquent jamais la boucle. | auto, GitHub : `tests/fenetres_en_rafale` |
| C-56 | Les fenêtres répondent aux vrais clics et au vrai clavier de Windows. | auto, GitHub : `tests/entrees_fabriquees` (seulement avec `ESSAI_SENDINPUT=oui`) |
| C-57 | Seules les fenêtres de winit du fil sont reprises par la bibliothèque, jamais celles d'un autre. | auto : `systeme::fenetre_du_fil_ne_rend_que_les_fenetres_de_winit_pas_prises` |

## 8. Les autres fenêtres du logiciel (`autres_fenetres`)

| N° | Comportement | Essai |
|---|---|---|
| C-58 | Plusieurs fenêtres à la fois, chacune avec sa croix ; la croix ferme la bonne. | auto : `autres_fenetres::plusieurs_fenetres_et_croix` |
| C-59 | Le logiciel peut refuser une fermeture (crochet de fermeture). | auto : `autres_fenetres::crochet_de_fermeture_avec_refus` |
| C-60 | Une création ratée ne fait pas planter ; un nouvel essai suit. | auto : `autres_fenetres::creation_ratee_sans_panique_puis_nouvel_essai` |
| C-61 | Une fenêtre peut être créée cachée, puis montrée plus tard ; un contenu pas prêt garde sa fenêtre cachée. | auto : `autres_fenetres::creation_differee_jamais_montree_puis_reveillee`, `autres_fenetres::un_contenu_pas_pret_garde_sa_fenetre_cachee`, `autres_fenetres::attendre_ou_dessiner` |
| C-62 | Une panique dans le contenu d'une fenêtre ne tue pas les autres. | auto : `autres_fenetres::panique_du_contenu_suit_son_cours` |
| C-63 | Une fenêtre peut en ouvrir une autre ; une fenêtre peut être ouverte et fermée dans la même image ; recréée après destruction. | auto : `autres_fenetres::un_contenu_ouvre_une_autre_fenetre`, `autres_fenetres::deuxieme_fenetre_ouverte_puis_fermee_dans_la_meme_boucle`, `autres_fenetres::creation_apres_destruction` |
| C-64 | Une fenêtre glissée d'un écran à l'autre d'échelle différente (125 %, 150 %) suit la souris sans sauter ni revenir. | auto (calcul) : `place::glisser_vers_l_ecran_du_haut`, `place::glisser_vers_le_portable`, `place::changement_d_echelle_*` ; manuel pour le vrai glisser (`echelle`) |
| C-131 | Une autre fenêtre (fenêtre du logiciel, Paramètres) ouverte puis fermée sans cesse ne fait plus monter la mémoire : fermée, sa fenêtre de Windows est cachée et gardée (4 au plus, la plus ancienne détruite), puis reprise à l'ouverture suivante de la même clé et de la même forme (cadre, focus, barre des tâches, « toujours devant », redimensionnement, taille minimale, icône) ; d'une autre forme, réduite ou agrandie, elle est détruite comme avant. Avant : chaque fenêtre d'eframe créée puis détruite laissait au pilote OpenGL de 85 à 190 Ko de mémoire privée, jamais rendus (hors des tas de Windows et de Rust). Compteurs : `AutresFenetres::gardees`, `systeme::ressources`. | auto : `tests/fuite_autres_fenetres` (une seule fenêtre de Windows pour 50 ouvertures de la fenêtre vide et pour 20 des Paramètres ; avant : une par ouverture ; une autre forme en crée une neuve et détruit l'ancienne ; 4 gardées au plus), `autres_fenetres::fenetre_gardee_reprise_seulement_de_la_meme_forme` ; long, hors de la suite : `tests/fuite_autres_fenetres_endurance` (après la mise en route, pente de la mémoire privée sous 20 Ko par ouverture ; mesuré sur 150 ouvertures : +187 Ko avant, plat après) ; manuel : en vraies fenêtres montrées (pas fait) |
| C-133 | Les fonctions d'`AutresFenetres` (ouvrir, ouverte, fermer, devant, tout_fermer, redessiner, a_faire, cles) répondent toujours tout de suite, de n'importe quel fil, pendant qu'une fenêtre dessine, et depuis le contenu d'une fenêtre, sur elle-même aussi (dessin, `peut_fermer`, `fermee`). Avant, elles pouvaient figer le logiciel. Une ouverture arrivée après `AutresFenetres::fermer` n'est jamais perdue : elle garde la fenêtre ouverte, ou en fait une neuve (fermée autrement : C-134). Un réveil perdu est refait par la sonde en 5 s. | auto : `autres_fenetres::un_contenu_agit_sur_sa_propre_fenetre`, `autres_fenetres::un_autre_fil_agit_pendant_le_dessin`, `autres_fenetres::une_ouverture_pendant_la_fermeture_n_est_pas_perdue`, `autres_fenetres::la_fenetre_gardee_pendant_l_ouverture_est_reprise`, `tests/fuite_autres_fenetres` (rouverte pendant sa fermeture), `tests/demande_pas_lue` (réveil) |
| C-134 | Une ouverture demandée pendant qu'une fenêtre de la même clé se ferme n'est jamais perdue en silence. Fermée par sa `Poignee`, elle n'est plus ouverte tout de suite : `ouvrir_simple` et `ouvrir_lecture` rendent la poignée de la neuve (`None` pour une fenêtre ouverte que sa poignée n'a pas fermée) ; l'ancienne reçoit « Fermee » une fois, avant le premier dessin de la neuve, et son ancienne poignée ne peut plus rien sur la neuve. Fermée par sa croix ou par son contenu : jusqu'à la fin de l'image qui la ferme, `ouvrir` répond encore « déjà ouverte », mais la neuve s'ouvre, avec le nouveau contenu. `ouvrir_simple` et `ouvrir_lecture`, elles, n'ouvrent jamais une fenêtre sans en rendre la poignée : `None`, et elle ne s'ouvre pas, même si l'autre se ferme au même moment. Une ouverture refusée parce que la fenêtre reste ouverte n'est pas gardée : son contenu est lâché à l'image suivante, sur le fil des fenêtres. Avant : « déjà ouverte », puis plus rien à l'écran. | auto : `autres_fenetres::une_fenetre_qui_se_ferme_se_rouvre`, `autres_fenetres::retiree_et_rouverte_pendant_son_dessin`, `autres_fenetres::une_ouverture_refusee_ne_revient_pas_plus_tard`, `toutes_faites::rouverte_aussitot_apres_sa_poignee`, `toutes_faites::fenetre_simple_remplacee`, `toutes_faites::refusee_pendant_la_croix_elle_ne_s_ouvre_pas`, `tests/fuite_autres_fenetres` (croix, poignée, deux remplacements de suite : la même fenêtre de Windows reprise) |
| C-135 | La boucle des fenêtres perdue (une panique dans un dessin, la fenêtre du volet fermée par Windows) puis relancée : chaque fenêtre ouverte est recréée, montrée, à la place et à la taille de son ouverture, avec son contenu et son titre en cours (`Cadre::image` recommence à 1) ; elle reprend le focus (sauf ouverte `sans_focus`), et une fenêtre réduite revient ouverte ; les fenêtres gardées cachées (C-131), mortes avec l'ancienne boucle, sont oubliées. Avant : la fenêtre recréée restait cachée, et le contenu tenait le numéro d'une fenêtre morte. Vaut aussi pour un logiciel qui tient sa propre boucle (`superviser_les_fenetres`). | auto : `tests/boucle_relancee` (vraie panique, vraie boucle ; la fenêtre est hors des écrans et voilée) |
| C-141 | `Poignee::montree_depuis` (fenêtre simple, fenêtre de lecture) : depuis quand la fenêtre est vraiment à l'écran, pour refuser un clic qui visait autre chose. Rien tant qu'elle n'est que demandée (création retardée, dessinée cachée, ordre de montrer pas encore exécuté) ; repart de zéro quand elle passe devant, est réduite, ou se refait (C-135) ; rien une fois fermée. Se lit de n'importe quel fil et pendant un rappel. **Ne voit pas** : une fenêtre d'un autre programme qui la couvre ; un clic fait pendant un gel du fil des fenêtres commencé juste après l'affichage (traité au dégel, il paraît assez tardif ; accepté par le Master). | auto : `toutes_faites::montree_depuis_son_arrivee_a_l_ecran`, `toutes_faites::fermee_par_sa_croix_elle_n_est_plus_montree` |
| C-142 | Copier, couper et coller marchent entre nos champs et les autres logiciels, aux raccourcis de Windows (Ctrl+C, X, V ; Ctrl+Inser, Maj+Inser, Maj+Suppr ; clavier sans nos lettres : la touche à leur place). Texte seul, 100 000 unités au plus, fins de ligne simples. Le presse-papiers n'est touché que par un fil à part, une demande à la fois : un programme lent ne fige aucune fenêtre. Rien n'est collé après 2 s, ni si la fenêtre ou le champ a changé, ni sans champ choisi ; fermer le logiciel n'attend pas. Un mot de passe ne se copie pas. Avant : rien n'entrait ni ne sortait de nos champs. **Défaut connu** : un programme figé pendant qu'on lit son texte tient le presse-papiers fermé à tout le PC, jusqu'à ce qu'il réponde ; d'ici là, nos champs ne copient ni ne collent plus, sans le dire à l'utilisateur. Celui que Windows voit déjà figé n'est pas lu. | auto : `presse_papiers::essais::*` (presse-papiers imité) ; sur GitHub, `tests/presse_papiers_station` (un vrai, dans une station de fenêtres à part) et `tests/entrees_fabriquees` (au clavier, dans une vraie fenêtre) |

## 9. Les Paramètres

| N° | Comportement | Essai |
|---|---|---|
| C-65 | Fenêtre « Paramètres de <logiciel> » : en-tête avec le vrai logo, le nom et « Version x.y.z » ; navigation à gauche (lignes de 38 points) ; dessin de PowerPeek. | auto : `tests/sans_fenetre::entete_et_navigation_comme_powerpeek`, `tests/sans_fenetre::parametres_sans_fenetre` |
| C-66 | Ordre des pages : celles du logiciel, puis Général, Mise à jour, À propos. | auto : `parametres::modele::ordre_des_pages` |
| C-67 | Une page arrivée après l'ouverture apparaît dans la navigation. | auto : `tests/sans_fenetre::pages_arrivees_apres_l_ouverture` |
| C-68 | Recherche dès 7 pages, sans tenir compte des accents ; elle ouvre la section trouvée. | auto : `parametres::modele::recherche_sans_accents`, `parametres::modele::section_ouverte_par_la_recherche` |
| C-69 | Point d'alerte dans la navigation quand une page le demande. | auto : `tests/sans_fenetre::point_d_alerte_dans_la_navigation` |
| C-70 | Effet immédiat : un réglage change tout de suite ; la bulle « Annuler » reste 6 s, puis le changement est gardé ; deux changements de suite gardent l'« avant » du premier. | auto : `parametres::modele::effet_immediat_et_annuler`, `parametres::modele::deux_changements_gardent_l_avant_du_premier`, `tests/sans_fenetre::effet_immediat_et_annuler_vers_le_logiciel` |
| C-71 | « Conserver ces changements ? » : compte à rebours ; Entrée, Échap, clic, délai écoulé et fermeture des Paramètres font revenir ou garder comme il faut. | auto : `tests/conserver::*` (8 tests), `parametres::modele::conserver_*`, `parametres::modele::revenir_rend_la_valeur_d_avant`, `parametres::modele::delai_ecoule_retour_automatique` |
| C-72 | Brouillon à confirmer : une page entière modifiée puis validée ou annulée d'un coup ; pied de page et fermeture qui demandent. | auto : `parametres::modele::brouillon_a_confirmer`, `parametres::modele::annuler_un_brouillon_entier`, `tests/sans_fenetre::brouillon_entier_pied_de_page_et_fermeture` |
| C-73 | `--parametres <page>` sur la ligne de commande ouvre la page nommée. | auto : `parametres::modele::ligne_de_commande` |
| C-74 | Page Général : démarrage avec Windows (grisé si interdit), « Rétablir » du logiciel, carte propre au logiciel, dossier fixe. | auto : `tests/sans_fenetre::demarrage_grise_et_retablir_du_logiciel`, `tests/sans_fenetre::carte_propre_dans_general_et_dossier_fixe` |
| C-75 | Journal détaillé, et « Effacer » avec confirmation. | auto : `tests/sans_fenetre::journal_detaille_et_effacer_avec_confirmation` |
| C-76 | Page Mise à jour : recherches, dossier automatique ; une seule icône selon l'état ; titre et couleurs selon l'état, dans les deux langues ; ligne grise avec la version et la dernière recherche ; pas de redite du dossier. | auto : `tests/sans_fenetre::mise_a_jour_recherches_et_dossier_automatique`, `parametres::*` (5 tests du fichier) |
| C-77 | Page À propos : licences, crédits, groupe. | auto : `tests/sans_fenetre::a_propos_licences_credits_et_groupe` |
| C-78 | Bandeau « Redémarrer maintenant » quand un réglage le demande. | auto : `tests/comportements::c78_bandeau_redemarrer` ; dessin : images de référence (`tests/references`) |
| C-79 | Taille et place de la fenêtre retenues d'une ouverture à l'autre, toujours en entier sur un écran ; retenues aussi 1 s après un déplacement ; jamais celles d'une fenêtre réduite ou agrandie. | auto : `place::place_des_parametres`, `place::place_retenue_*` (3 tests), `place::trop_grand_rapetisse`, `place::toujours_dans_la_zone`, `place::valeurs_absurdes`, `tests/comportements::c79_place_des_parametres` (ouverture et fermeture) ; le suivi 1 s après un déplacement demande une vraie fenêtre : GitHub |
| C-80 | La colonne de navigation s'élargit pour un long nom de page. | auto : `tests/comportements::c80_la_navigation_s_elargit` |
| C-81 | Les choix illustrés (images sous les choix) sont alignés. | auto : `tests/sans_fenetre::choix_illustres_alignes` |
| C-82 | Les Paramètres s'utilisent seuls, sans l'icône ni le volet (trait `Reglages`), y compris en anglais. | auto : `tests/sans_fenetre::parametres_seuls_en_anglais` ; Chat PDC s'en sert |
| C-83 | La carte d'information reste dans la largeur donnée et n'est pas plus haute qu'il faut. | auto : `tests/carte_info::*` |
| C-84 | Coins arrondis et barre de titre sombre par Windows ; aucune animation à nous dans les Paramètres. | manuel |

## 10. Les fenêtres toutes faites (`toutes_faites`)

| N° | Comportement | Essai |
|---|---|---|
| C-85 | La fenêtre simple : texte, barre d'avancement, champ, choix, boutons, confirmation. | auto : `toutes_faites::boutons_champ_choix_et_confirmation` |
| C-86 | Sa hauteur suit le contenu. | auto : `toutes_faites::la_hauteur_suit_le_contenu` |
| C-87 | La fenêtre « version prête » (mise à jour) toute faite. | auto : `toutes_faites::version_prete_toute_faite` |
| C-88 | La fenêtre de lecture : le mot lu est surligné et suivi ; un clic entre deux mots ou sur un mot le rend au logiciel. | auto : `toutes_faites::mots_et_clic_entre_deux_mots`, `toutes_faites::mot_surligne_suivi_et_clique` |
| C-89 | Ces fenêtres tournent dans la boucle commune. | auto : `toutes_faites::fenetres_toutes_faites_dans_la_boucle` |
| C-136 | « Signaler un problème » (`signaler::ouvrir`) : deux écrans. Le premier demande ce qui s'est passé (4 000 caractères au plus, rien n'est obligatoire) ; le second montre le rapport en entier, modifiable. Le logiciel prépare le rapport sur un fil à part : jamais de gel ; s'il échoue ou plante, la fenêtre le dit sous ses boutons et garde ce qui était écrit. Une seule fenêtre à la fois ; rien n'est envoyé, aucune page ouverte. | auto : `signaler::essais::de_la_description_au_rapport`, `signaler::essais::une_description_vide_suffit`, `signaler::essais::quatre_mille_caracteres_au_plus`, `signaler::essais::l_echec_du_logiciel_se_dit_et_se_reessaie`, `signaler::essais::un_fil_refuse_se_dit`, `signaler::essais::un_long_rapport_se_montre`, `signaler::essais::une_seule_fenetre_a_la_fois` |
| C-137 | Dans cette fenêtre, toute copie (« Copier », Ctrl+C, Ctrl+X, dans les deux écrans) porte les trois marques qui l'excluent de l'historique du presse-papiers et du presse-papiers en ligne, posées avant le texte, en un seul passage ; une marque refusée : rien n'est copié, et la fenêtre le dit. Jamais par la copie ordinaire d'egui. Un Ctrl+X refusé rend le morceau coupé. | auto, presse-papiers imité : `signaler::essais::la_copie_porte_ses_trois_marques`, `signaler::essais::une_marque_refusee_et_rien_n_est_copie`, `signaler::essais::ctrl_c_ne_passe_jamais_par_egui`, `signaler::essais::un_morceau_coupe_n_est_jamais_perdu`, `signaler::essais::la_derniere_copie_gagne`, `signaler::essais::le_bouton_copie_le_rapport_de_l_ecran` ; le vrai presse-papiers (Win+V n'a rien gardé) : manuel (pas fait) |
| C-138 | « Enregistrer… » écrit le rapport tel qu'à l'écran (UTF-8 avec BOM, lignes de Windows) là où la boîte « Enregistrer sous » le dit, sous le nom proposé « Signalement <logiciel>.txt », dans les Téléchargements tant que l'utilisateur n'a pas choisi un autre dossier (la boîte garde le dernier) ; un refus se dit sous les boutons, annuler ne dit rien ; la boîte et l'écriture sont hors du fil des fenêtres. | auto, boîte imitée : `signaler::essais::le_fichier_enregistre_octet_par_octet`, `signaler::essais::un_refus_se_dit_et_annuler_ne_dit_rien`, `signaler::essais::le_nom_propose_est_un_nom_de_fichier`, `systeme::enregistrer_sous::essais::la_boite_propose_les_telechargements` ; la vraie boîte : manuel (pas fait) |
| C-139 | Au clavier : Entrée écrit une ligne dans le texte et ne valide que sur un bouton ; Tab va du texte aux boutons, dans leur ordre ; Échap ferme, sans rien demander (dans le rapport, il quitte d'abord le texte). Fermée, la fenêtre ne laisse rien du texte dans la mémoire d'egui (Ctrl+Z, à l'ouverture suivante, ne le rend pas). | auto : `signaler::essais::entree_ecrit_une_ligne_et_tab_mene_aux_boutons`, `signaler::essais::annuler_ou_echap_ferment_sans_rien_demander`, `signaler::essais::echap_quitte_d_abord_le_texte_du_rapport`, `signaler::essais::rien_ne_reste_a_la_fermeture` |
| C-140 | Rien n'est coupé, en français comme en anglais, jusqu'à un texte deux fois plus grand ; les boutons ne bougent pas sous la souris quand un avis vient ou s'en va. | auto : `signaler::essais::rien_n_est_coupe_quand_le_texte_est_agrandi`, `signaler::essais::les_boutons_sont_a_droite_et_ne_bougent_pas`, `tests/references` (8 images `signaler-*`) |

## 11. Le thème, les polices, les couleurs

| N° | Comportement | Essai |
|---|---|---|
| C-90 | Clair ou sombre comme Windows, et l'accent de Windows, appliqués dès qu'ils changent : relus sur un message de Windows quand une fenêtre l'écoute (C-127), sinon toutes les 2 s. | auto : `theme::la_palette_de_windows_est_suivie`, `tests/comportements::c90_le_theme_de_windows_est_relu` |
| C-91 | Les contrastes des couleurs du thème sont suffisants. | auto : `theme::contrastes_suffisants` |
| C-92 | Segoe UI Variable (repli Segoe UI / Semibold) et Segoe Fluent Icons (repli Segoe MDL2 Assets), lues sur le PC une seule fois, jamais livrées. | auto : `tests/polices::chaque_icone_existe`, `tests/polices::chaque_caractere_existe`, `verification::*`, `tests/polices_windows10::c92_repli_des_polices_de_windows_10` |
| C-93 | Chaque icône commune existe dans les deux polices d'icônes ; un glyphe absent redonne la lettre. | auto : `tests/polices::chaque_icone_existe`, `verification::glyphe_absent_redonne_la_lettre` |
| C-94 | La palette des pastilles : couleurs distinctes et lisibles (ΔE 2000), les six premiers rangs ne changent jamais. | auto : `tests/palette_pastilles::*` (4 tests) |
| C-95 | Le choix de couleur (carte) : même palette que les pastilles, clic, clavier, colonnes selon la place, « Annuler » remet l'ancienne. | auto : `tests/couleurs::*` (10 tests) |
| C-96 | Le nuancier : cases de 32 points, un clic donne la couleur, nom lu par les lecteurs d'écran. | auto : `nuancier::*` (4 tests) |
| C-97 | Tout ce qu'écrit la bibliothèque existe en français et en anglais, rempli dans l'ordre ; la langue change en direct. | auto : `textes::deux_langues_completes`, `textes::remplir_dans_l_ordre`, `tests/sans_fenetre::la_langue_change_en_direct` |
| C-127 | Le thème est relu quand Windows prévient d'un changement de réglage (`WM_SETTINGCHANGE`, `WM_THEMECHANGED`, `WM_SYSCOLORCHANGE`, `WM_DWMCOLORIZATIONCOLORCHANGED`), reçu par la fenêtre cachée de l'icône ou d'une `Zone` (de premier niveau, pas « message-only ») : jamais à heure fixe, aucune image demandée pour cela ; s'il a changé, chaque fenêtre qui le suit est réveillée et l'applique ; un réglage qui ne change pas le thème ne réveille rien. Sans fenêtre qui écoute (ni `Horloge` ni `Zone`), l'ancienne relecture toutes les 2 s reste. | auto : `tests/theme_sur_message`, `apparence::messages_du_theme`, `apparence::l_inscription_est_rendue` ; manuel : un vrai changement du thème dans Windows (pas fait : on ne touche pas aux réglages du propriétaire) |
| C-98 | Les nombres ont une espace insécable avant leur unité. | auto (avec écarts connus) : `seuils::les_nombres_ont_une_espace_insecable`, `tests/comportements::c98_espace_insecable_avant_l_unite` ; **écarts connus**, à corriger par la refonte : `conserver_retour` (« {} s », français et anglais) et le pourcentage des appareils du volet (`briques`, « {} % ») |

## 12. Les contrôles communs

| N° | Comportement | Essai |
|---|---|---|
| C-99 | La roue dentée en haut à droite ; Ctrl + virgule ouvre les Paramètres. | auto : `dessin::roue_en_haut_a_droite_et_ctrl_virgule` |
| C-100 | L'interrupteur écrit à gauche (texte puis interrupteur). | auto : `dessin::interrupteur_ecrit_a_gauche` |
| C-101 | Le champ de raccourci saisit une combinaison et l'écrit lisiblement. | auto : `dessin::saisie_d_un_raccourci`, `touches::ce_que_saisit_le_champ_de_raccourci_se_lit_bien` |
| C-102 | Le menu de choix : flèches qui font le tour, lignes grisées sautées, Début/Fin, Entrée, Échap, clic à côté qui ferme ; ouvert sous la case ou au-dessus selon la place, jamais hors de la fenêtre ; largeur bornée ; nom pour le lecteur d'écran. | auto : `menu_choix::*` (19 tests) |
| C-103 | La barre des seuils : poignées glissées ou au clavier, limites entre leurs voisines, rien ne bouge sans focus. | auto : `seuils::*` (10 tests) |
| C-104 | La mise au point (focus) visible au clavier sur chaque contrôle. | auto : `tests/comportements::c104_le_focus_se_voit` (bouton, bouton accent, bouton icône, interrupteur, ligne de menu ; clair et sombre) |

## 13. Captures, sonde et journal

| N° | Comportement | Essai |
|---|---|---|
| C-105 | Capture sans fenêtre : le rendu logiciel d'egui en PNG, découpe respectée, sans superposition. | auto : `capture::*` (3 tests) |
| C-106 | Les captures de la documentation se refont par un test. | auto : `tests/sans_fenetre::captures_pour_la_documentation` (images refaites, jamais comparées à une référence) |
| C-107 | La sonde écrit une ligne quand un fil est bloqué, puis une ligne de reprise ; un fil qui avance n'écrit rien ; la veille du PC n'est pas un blocage. | auto : `sonde::*` (19 tests), `tests/repos_sans_reveil` (le vrai fil des fenêtres pris dans une image : dit bloqué, puis reparti) |
| C-108 | Une création de fenêtre longue donne une ligne au journal. | auto : `sonde::creation_longue_donne_une_ligne`, `sonde::le_chien_ecrit_la_creation_qui_dure` |
| C-109 | Le lieu d'une panique est noté sans le chemin du PC. | auto : `sonde::lieu_de_panique_sans_le_chemin_du_pc` |
| C-110 | Le journal du logiciel est branché sur celui de la bibliothèque (`brancher_le_journal`). | auto : `tests/comportements::c110_le_journal_est_branche` |
| C-144 | Le journal ne reçoit d'une panique que son lieu, l'étape, et son message s'il est fixe (écrit d'avance dans le code). Composé pendant la marche, il peut contenir un texte de l'utilisateur : « message non noté ». Vaut pour les fenêtres perdues ou impossibles à ouvrir, et pour le journal commun. | auto : `tests/panique_message_compose`, `tests/boucle_relancee` (une vraie fenêtre), `journal/tests/essais/plantages` |
| C-126 | La sonde ne réveille pas un fil au repos : la boucle de l'icône (avant `GetMessageW`) et la fenêtre du volet au repos le disent (`sonde::au_repos`) ; un fil au repos n'est ni réveillé ni dit bloqué ; dès qu'il repart puis reste pris, il est réveillé à chaque tour et dit bloqué après le délai ; un message envoyé par un autre fil et traité pendant l'attente est surveillé ; un fil qui ne dit jamais son repos est réveillé comme avant. | auto : `sonde::un_fil_au_repos_n_est_ni_reveille_ni_dit_bloque`, `sonde::le_repos_apres_un_blocage_et_les_fils_d_avant`, `sonde::un_message_traite_pendant_l_attente_est_surveille`, `tests/repos_sans_reveil` ; la boucle de l'icône en vrai : manuel (pas fait : `Horloge` pose une icône visible) |
| C-132 | Une fenêtre ouverte et immobile (une fenêtre du logiciel, les Paramètres, le volet) ne fait aucune image : la sonde demande son signe de vie au fil des fenêtres par un message vide (`WM_NULL`, `crate::signe`), plus par une image à chaque passage (toutes les 5 s : deux images, la fenêtre et la fenêtre principale cachée). Le fil pris dans un dessin est toujours dit bloqué ; une demande pas lue (C-130) ne compte pas comme un signe de vie, et la sonde réveille alors par une image, comme avant. | auto : `tests/fenetre_ouverte_sans_image` (une fenêtre ouverte 10 s, la sonde passant toutes les 100 ms : 0 image, jamais dit bloqué ; puis pris dans un dessin : dit bloqué et reparti ; un clic ouvre le volet ; fermée : retour au repos), `sonde::un_signe_de_vie_ne_change_pas_le_repos_et_ne_cache_pas_un_travail_en_attente` ; manuel : la mémoire en vrai, une fenêtre laissée ouverte (pas fait) |

## 14. Le système

| N° | Comportement | Essai |
|---|---|---|
| C-111 | Un disque réseau ou redirigé n'est jamais pris pour un disque local ; la réponse est rapide. | auto : `systeme::chemins_reseau_reconnus`, `systeme::redirection_jamais_locale`, `systeme::disque_local_repond_vite` |
| C-112 | L'écran autour d'un point, la position de la souris, les effets d'animation de Windows. | auto : `place::ecran_d_un_rectangle`, `place::ecran_a_gauche_en_4k`, `tests/comportements::c112_ce_que_la_bibliotheque_lit_dans_windows` |
| C-113 | Le réglage d'échelle (DPI) du processus est posé au démarrage. | auto : `tests/comportements::c113_reglage_d_echelle_par_ecran` |

## 15. Promesses de l'API

| N° | Comportement | Essai |
|---|---|---|
| C-114 | Un logiciel compile en changeant seulement le `rev` de la bibliothèque dans son `Cargo.toml` (tant qu'aucun changement n'est annoncé dans `MIGRATION.md`). | auto : `tests/compatibilite` (un module par logiciel : ses imports, ses méthodes de traits, ses signatures) |
| C-115 | Le rendu ne change pas sans être annoncé : volet, petit menu, Paramètres gardent leurs mesures (`mesures`). | auto : `tests/references` (48 images comparées, à 6 près par couleur et 1 pixel sur 5 000 ; sautées si les polices du PC diffèrent de celles des références) |
| C-116 | Les licences des dépendances sont à jour dans l'avis MIT. | auto : `tests/licences::avis_mit_a_jour` |

## Bilan

- **134 comportements** relevés.
- **128 vérifiés par un test automatique** qui tourne sur le PC (C-64 en partie à la main ;
  C-17 et C-79 en partie, le reste sur GitHub).
- **4 vérifiés seulement sur GitHub** (vraies fenêtres ou faux clics).
- **2 vérifiés seulement à la main** (C-06, C-84).
- **0 sans essai.** Les 15 qui n'en avaient pas (C-17, C-18, C-25, C-78, C-79, C-80, C-90,
  C-92, C-98, C-104, C-110, C-112, C-113, C-114, C-115) ont reçu leurs essais le 25 nov. 2026
  (filets de la refonte, `tests/comportements.rs`, `tests/polices_windows10.rs`,
  `tests/compatibilite.rs`, `tests/references.rs`).
- **Écarts connus** (un essai les liste, la refonte les corrige) : C-98, une espace normale
  avant « s » dans `conserver_retour` (français et anglais) et avant « % » dans le
  pourcentage des appareils du volet.

Les deux promesses faites à PowerPeek et KVMSoft sont gardées : **C-114** (l'API ne bouge pas,
`tests/compatibilite`) et **C-115** (le rendu ne bouge pas, `tests/references`). Une image de
référence ne se refait que sur décision écrite : `REFERENCES=refaire cargo test --test
references`, puis regarder chaque image changée avant de la committer. Une surface nouvelle :
`REFERENCES=ajouter` n'écrit que les images qui manquent.
