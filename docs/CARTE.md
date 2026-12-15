# Carte

La bibliothèque est rangée en trois étages (`docs/ORGANIGRAMME.md`), contrôlés par
`tests/etages.rs` : **le cœur** (`crates/ic-coeur/`, du calcul pur), **les bords**
(`src/bords/`, Windows, egui et winit : le seul étage où `unsafe` et l'état global sont permis)
et **le dessin** (`src/dessin.rs`, `src/dessin/`, egui seul). Les fichiers à la racine de `src/`
ne sont plus que des **façades** : ils reprennent le travail des étages à leur ancien chemin, pour
que les logiciels n'aient rien à changer.

| Où | Quoi |
|---|---|
| `Cargo.toml` | l'espace de travail : `interface-commune` (ici, celle que prennent les logiciels) et `crates/ic-coeur` ; à part, le journal commun (`journal/` et `journal/coeur/`), sans lien entre les deux |

## Le cœur : `crates/ic-coeur/` (sans egui, sans Windows, sans `unsafe`)

| Où | Quoi |
|---|---|
| `src/lib.rs` | les six modules du cœur, pour les cinq blocs de la refonte, A à E (`docs/PLAN-REFONTE.md`) : un par bloc, deux pour le bloc D (`gestes` et `placement`) |
| `src/contrat.rs`, `contrat/` | le contrat (bloc A) : `Identite`, `Etat`, `Communs`, `Valeur`, `Page`, `Instantane`, `Reveil`, `Niveau`, les clés communes (`cles`) ; essais dans `contrat/essais.rs` |
| `src/textes.rs`, `textes/` | les mots écrits par la bibliothèque, en français et en anglais (bloc B) : `catalogue.rs`, `raccourcis.rs` (les raccourcis en toutes lettres, `lisible`), les espaces insécables ; essais dans `textes/essais.rs` |
| `src/theme.rs`, `theme/` | le thème et les mesures (bloc C) : `couleurs`, `tailles`, `formes`, `animation`, `mesures` (volet, menu, Paramètres, cartes, contrôles communs), `icones` (les icônes communes), `ton.rs` (le ton d'un bandeau ou d'un statut), `marque.rs` (la marque d'une pastille : son logo si la police l'a, sinon sa lettre ; le texte lisible sur une zone colorée, bloc F), `registre.rs` (ce que veulent dire les valeurs du registre de Windows : clair/sombre, accent, `choix_du_registre`), `polices.rs` (quel fichier pour quelle police, ses replis, sa graisse et sa taille optique, `plan`, `FAMILLES`, bloc L), `relecture` ; essais dans `essais.rs` et `essais_pastilles.rs` (couleurs des pastilles : ΔE2000 d'au moins 12, lisibles, rangs gardés) |
| `src/gestes.rs`, `gestes/` | les gestes et les secours (bloc D) : `clics` (geste reconnu et sa suite), `aiguilleur` (suivi par icône et ordre unique, pour l'icône seule et pour la zone), `ouverture` (décision d'un clic, anti-rebond, garde, clic en dehors), `secours` (pertes de fenêtres, rafale, reprise, fenêtre fautive, C-143, la fermeture bornée), `attentes` (avant une création, après une destruction, après un réveil de Windows), `simple` (la fenêtre simple), `lancement` (le second lancement, bloc N), `icone` (info-bulle, copie dans le tampon de Windows, délai contre le clignotement), `menu` (lignes et `Action` du petit menu), `choix` (les touches du menu de choix, sa ligne initiale, son nom pour le lecteur d'écran, bloc F), `seuils` (les bornes et le pas des poignées de la barre à seuils, bloc F), `clavier` (les flèches comme Tab, C-33), `alerte` (l'alerte du volet : place des boutons, délai, réponse à un geste, C-122), `demandes` (les demandes d'ouverture pas lues, et les lignes du journal, C-130), `garage` (quelle fenêtre fermée garder, reprendre, détruire, C-131), `rouverture` (une fenêtre rouverte pendant qu'elle se ferme, C-134), `presse_papiers` (copier, couper, coller : raccourcis, deux secondes, texte borné, C-142), `signaler` (« Signaler un problème » ; `signaler/sortie.rs` : le fichier et la copie, octet par octet, C-136 à C-140) ; l'instant arrive par le trait `Horodatage` (`temps.rs`) |
| `src/gestes/sonde.rs` | la sonde en calcul pur (bloc O) : la décision « bloqué » et la reprise, le repos d'un fil et son signe de vie, les images au repos du volet par cause, la veille du PC, les créations de fenêtre longues, le texte de chaque ligne du journal, le lieu court d'une panique ; essais à fausse horloge dans `gestes/sonde/essais.rs` |
| `src/placement.rs`, `placement/` | le placement (bloc D) : volet contre la barre des tâches, petit menu, Paramètres, écrans et changement d'échelle (essais dans `placement/essais.rs` et `essais_bords.rs`) ; `pixels.rs` : `Limites` (gauche, haut, droite, bas) et `Emplacement` (gauche, haut, largeur, hauteur), deux types que le compilateur distingue, la seule règle de surface, le seul calcul du centre, et leurs conversions vers les tableaux de Windows et de l'API publique (`Rect` et `Place` ne vivent que dans la façade, `src/place.rs`) ; les nombres du placement que lisent les bords (`ECART_MENU`, `icone_de_repli`, `coin_d_arrivee`, `a_sa_taille`) ; `plan.rs` : `Rectangle` (même calcul qu'egui), le plan des écrans des pastilles, la place du menu de choix ; `surface.rs` : la mise en page du volet et du petit menu |
| `src/parametres.rs`, `parametres/` | le modèle des Paramètres (bloc E) : `pages` (ordre de la navigation, page demandée, page gardée quand les pages changent), `recherche` (sans accents, section ouverte), `colonne` (lignes montrées, champ de recherche, largeur de la colonne), `annuler` (la bulle « Annuler »), `conserver` (« Conserver ces modifications ? »), `envois` (ce que chaque geste rend au logiciel, dans l'ordre ; bandeau « Redémarrer »), `mise_a_jour` (icône, titre, couleurs, ligne grise, bouton et carte du dossier) ; essais dans `essais.rs`, `essais_gestes.rs`, `essais_mise_a_jour.rs` |

## Les bords : `src/bords/` (Windows ; `unsafe` permis, chaque appel commenté)

| Où | Quoi |
|---|---|
| `mod.rs` | la liste des bords |
| `verrou.rs` | le seul mécanisme de verrou de la bibliothèque (ORGANIGRAMME §6) : `verrou`, `lecture`, `ecriture`, `sans_poison` ; un verrou empoisonné par un fil qui a paniqué est repris tel quel, jamais par `unwrap`. Les boucles des fenêtres, le guichet, la sonde, les polices et la reprise passent tous par lui |
| `ignorer.rs` | `ignorer` : le résultat d'un appel volontairement lâché, avec sa raison |
| `reprise.rs` | l'état du réveil de Windows (veille, écran éteint) et l'heure ; la règle (2 s après la reprise, la cause de l'attente) est dans le cœur (`ic_coeur::gestes::attentes::ReveilDeWindows`) ; lu avant toute image OpenGL |
| `signe.rs` | le signe de vie du fil des fenêtres (C-132) : un message vide posté à sa fenêtre, sans image |
| `presse_papiers.rs`, `presse_papiers/` | le copier-coller des champs (C-142) : le greffon d'egui et le fil à part ; essais (`presse_papiers/essais.rs`) avec un faux presse-papiers |
| `poste.rs`, `poste/` | le guichet (bloc K) : `Poste`, `AuClic`, la boîte bornée du fil de l'icône et son réveil ; essais (`poste/essais.rs`) : rafales de plusieurs fils avec un faux réveil, sans fenêtre |
| `unique.rs`, `unique/` | l'instance unique (bloc N) : le verrou `Local\<nom>-une-seule`, le second lancement qui prévient la première copie ; sa partie pure est dans le cœur (`ic_coeur::gestes::lancement` : noms, arguments bornés et marqués, décisions, erreurs nommées) ; ses essais (`unique/essais.rs`, sans fenêtre) |
| `systeme.rs`, `systeme/` | les appels au système (bloc L) : `fenetre` (habillage DWM, place, opacité, fenêtre du fil), `ecran` (écrans, souris, effets d'animation, double-clic), `reveil`, `dossier` (sélecteur, disque local), `registre` (lecture du thème), `cachee` (la fabrique unique de fenêtre cachée, pour l'icône et la zone), `echelle` (changement d'échelle, `reglage_dpi`), `apparence` (le thème suivi ; `apparence/ecoute.rs` : sur message de Windows), `enregistrer_sous` (la boîte de Windows), `presse_papiers` (lire, copier), `ressources` (mémoire et poignées du processus, diagnostic), `polices` (lecture des polices) ; essais Windows (`systeme/essais.rs`), fenêtres toujours cachées |
| `verification.rs` | les contrôles des polices, pour les tests des logiciels |
| `icone.rs`, `icone/` | les icônes près de l'horloge (bloc M) : `zone.rs`, le seul moteur des icônes : `Zone` (une fenêtre cachée de `systeme::cachee` et ses messages, une procédure de plus pour l'icône seule ; `zone/icones.rs` : les appels à `Shell_NotifyIconW`, la remise après le redémarrage de l'Explorateur ; `zone/menu.rs` : le menu gris de secours) ; `horloge.rs`, `Horloge` : une zone à une seule icône (numéro 1, sans GUID), ce que le logiciel règle et lance ; `horloge/principal.rs` : le fil principal, ses messages (commandes, veille, thème, instance unique) et sa boucle ; `communes.rs`, `FenetresCommunes` et `Aiguilleur` (pour un logiciel qui garde sa boucle) ; `fil.rs`, le fil des fenêtres et son secours ; `image.rs`, l'image depuis des pixels (`ImageIcone`) ; `decodage.rs`, le décodage pur (messages, rappels, fin de session, destinataire, lignes du menu) ; essais : `zone/essais.rs` (appels à Windows notés au lieu d'être faits : aucune icône montrée), `decodage/essais.rs`, `communes/essais.rs` et `essais_horloge.rs` |
| `sonde.rs`, `sonde/` | la sonde des fils (bloc O) : clics de l'icône, boucles imbriquées, chien de garde (un compteur de battements et une « dernière étape » par fil), tout au journal du logiciel ; `sonde.rs` : fils, journal, délais ; `sonde/chien.rs` : la surveillance et le chien des créations ; `sonde/panique.rs` : le lieu d'une panique ; `sonde/repos.rs` : le fil au repos, le fil que du travail attend ; essais dans `sonde/essais.rs` et `sonde/essais/` ; la décision reste dans le cœur (`gestes/sonde.rs`) |
| `fenetres.rs`, `fenetres/` | les boucles des fenêtres (bloc J ; Windows, egui et winit) : `boucle.rs` (la boucle de la bibliothèque, `boucle_des_fenetres`, `Ouvreur`, découpée en état et pas), `liens.rs` (les demandes de l'icône, l'aiguillage d'un clic `envoyer_le_clic`, les `Liens` partagés), `canal.rs` (l'envoi et la réception des demandes, le réveil), `surveillance.rs` (le fil des fenêtres inscrit à la sonde), `supervision.rs` (façon 2 : `superviser_les_fenetres`, `Supervise`), `volet.rs` et `volet/` (la fenêtre du volet et du petit menu : `veille` le veilleur, `fenetre` la fenêtre et ses étapes, `app` son `eframe::App`, `demandes` ce qu'elle fait des demandes reçues, `repos` son repos sans image, `memoire` la mémoire tenue par egui), `autres.rs` et `autres/` (les autres fenêtres : `ouverture` pour `Ouverture`, `Contenu`, `Cadre` ; `fenetre` une fenêtre, `image` une image de toutes, `registre` les fenêtres ouvertes, `garage` les fenêtres fermées gardées cachées, `relance` la boucle perdue puis relancée, `reveil` le réveil de la fenêtre principale, `delais` pour les attentes avant une création ; essais dans `autres/essais.rs` et `autres/essais/`), `signaler.rs` et `signaler/sortie.rs` (« Signaler un problème » : la fenêtre, ses fils, ce qu'elle demande à Windows), `parametres.rs` (la fenêtre des Paramètres, ses trois façons de s'ouvrir), `toutes_faites.rs` ; essais dans `essais.rs` et `essais/` sur un faux moteur (`faux_moteur.rs` : fausse boucle, faux egui des autres fenêtres), sans fenêtre ; la décision d'un clic et d'une perte reste dans le cœur (`ic_coeur::gestes`) : après une perte, `boucle.rs` et `supervision.rs` appellent tous deux `secours::decider_la_reprise`, la seule copie de la règle de reprise, et reçoivent l'heure en paramètre (`horloge`) ; `essais/reprise.rs` vérifie qu'elles suivent la même décision |

## Le dessin : `src/dessin.rs`, `src/dessin/` (egui seul : ni Windows, ni `unsafe`, ni état global)

| Où | Quoi |
|---|---|
| `dessin.rs` | les contrôles, repris à leur ancien chemin (`dessin::carte`, `interrupteur`…) |
| `controles/` | `base` (contour de focus, icône, lignes du volet et du petit menu, boutons), `interrupteur` (interrupteur, interrupteur écrit, roue dentée), `raccourci` (champ de raccourci), `cartes` (titres, cartes, bandeau et état des Paramètres) |
| `polices.rs` | la police de chaque usage (`texte`, `semibold`, `titre`, `icones`) et `icone_posee` : la police d'icônes a-t-elle ce glyphe ? Le dessin ne lit aucun fichier : les bords lisent les polices de Windows et les posent dans egui, le dessin les y trouve |
| `essais.rs` | ce qui sert aux essais du dessin : poser sur egui les polices du PC, comme le font les fenêtres |
| `couleur.rs`, `apparence.rs` | de `Rgb` à la couleur d'egui ; la palette, les styles de texte et les espacements donnés à egui (bloc L ; repris par `Apparence::appliquer`) |
| `traits.rs` | les traits `Reglages` (les Paramètres) et `Logiciel` (l'icône, le volet, le menu), repris à la racine |
| `briques.rs`, `briques/` | les briques du volet ; l'appareil dans `briques/appareil.rs` ; essais dans `briques/essais.rs` |
| `pastilles.rs`, `pastilles/` | les pastilles et le choix illustré, ses cases (`pastilles/cases.rs`) ; essais dans `pastilles/essais.rs` et `pastilles/cases/` |
| `bandeau.rs` | le bandeau de couleur en haut du volet (C-118) |
| `alerte.rs` | l'alerte du volet, à la place des briques (C-122) ; essais dans `alerte/essais.rs` |
| `signaler.rs` | les deux écrans de « Signaler un problème » ; essais dans `signaler/essais.rs` |
| `couleurs.rs` | les couleurs dans les Paramètres, aux couleurs du volet : `pastille_de_carte`, `choisir_couleur` (rangée de pastilles rondes : flèches, Entrée ou Espace, contour de focus ; sur des lignes égales si elle ne tient pas, `colonnes`), `carte_couleur` (« Annuler » en option), `palette()` = `apparence::couleurs_pastilles()` (10 couleurs, les 6 premiers rangs inchangés) |
| `menu_choix.rs`, `menu_choix/` | le menu flottant de choix : le dessin dans une `Area`, une ligne dans `menu_choix/ligne.rs`, essais dans `menu_choix/essais.rs` (les touches et le nom pour le lecteur d'écran sont dans le cœur, `ic_coeur::gestes::choix`) |
| `seuils.rs` | la barre à seuils : une barre de 0 à 100 coupée en zones colorées, dont on règle les limites en glissant les poignées (ou au clavier) ; les bornes et le pas sont calculés dans le cœur |
| `nuancier.rs`, `touches.rs` | pastille de couleur, grille, bouton qui l'ouvre ; la saisie d'un raccourci |
| `surface.rs`, `volet.rs`, `volet/` | le contenu du volet et du petit menu (bloc G) : `surface.rs` (largeur, hauteur bornée `dessiner_borne`, petit menu, séparateur), `volet.rs` (en-tête et état fixes, briques qui défilent, pied), `volet/entete.rs` (titre, version, roue), `volet/clavier.rs` (flèches comme Tab, C-33) ; la mise en page se décide dans le cœur (`ic_coeur::placement::surface`), l'icône et la couleur d'un état aussi (`GenreEtat::icone_et_couleur`), le gras du menu (`gestes::menu::en_gras`) et les flèches (`ic_coeur::gestes::clavier`) |
| `parametres.rs`, `parametres/` | le squelette des Paramètres (bloc H) : `navigation`, `contexte`, `gestes`, `bulles` (« Annuler », « Conserver ? », « Redémarrer »), puis `general`, `mise_a_jour`, `a_propos` |
| `toutes_faites.rs`, `toutes_faites/` | les fenêtres toutes faites (bloc H) : `simple`, `prete`, `lecture` ; aides des essais dans `essais.rs` |
| `capture.rs`, `capture/toile.rs` | les captures sans fenêtre (bloc I) : `OptionsCapture`, `ImageCapture`, le volet, le petit menu, les Paramètres, tout dessin, la mise en page par egui ; `toile.rs` : le rendu logiciel des triangles et des textures ; elles font aussi les images de référence (`tests/references.rs`) |

## Les façades : la racine de `src/`

| Où | Quoi |
|---|---|
| `lib.rs` | les modules publics et leurs reprises (`alerte`, `bandeau`, `briques`, `seuils`, `menu_choix`, `pastilles`, `nuancier`, `couleurs`, `touches`, `surface` reprennent `dessin::…` à leur ancien chemin), `Identite`, `Etat`, `Communs`, les clés communes (`cles`) |
| `textes.rs`, `theme.rs`, `mesures.rs`, `icones.rs`, `menu.rs`, `place.rs`, `clics.rs` | reprennent le cœur (`ic_coeur::textes`, `theme`, `theme::mesures`, `theme::icones`, `gestes::menu`, `placement`, `gestes::clics`) ; `place.rs` garde les tableaux `Rect` et `Place` de l'API publique et les convertit en `Limites` et `Emplacement` pour le cœur, et les rectangles egui ↔ cœur |
| `apparence.rs`, `polices.rs`, `echelle.rs`, `systeme.rs`, `verification.rs` | reprennent `bords::systeme::…` et `bords::verification` (bloc L) ; `polices.rs` reprend aussi la police de chaque usage, de `dessin::polices` |
| `horloge.rs`, `zone.rs` | l'icône près de l'horloge (`Horloge::lancer` ; `horloge::{Poste, AuClic}` ; l'instance unique : `horloge::{instance_unique, instance_unique_avec, Unique}` ; leurs limites, `ARGUMENTS_MAX` et `ARGUMENTS_OCTETS_MAX`, sont dans le cœur (`ic_coeur::gestes::lancement`), pas à l'API) et plusieurs icônes pour un logiciel qui garde sa boucle (`Zone`, `FenetresCommunes`, `Aiguilleur`) ; reprennent `bords::icone` (bloc M) |
| `fenetres.rs`, `volet.rs`, `autres_fenetres.rs`, `toutes_faites.rs` | reprennent `bords::fenetres` (bloc J) : l'aiguillage d'un clic d'icône, la fenêtre unique du volet et du petit menu, la supervision d'une boucle tenue par le logiciel (`superviser_les_fenetres`), les autres fenêtres de la boucle, les fenêtres toutes faites (leur dessin vient de `dessin::toutes_faites`) |
| `sonde.rs` | reprend `bords::sonde` à `interface_commune::sonde` (bloc O) |
| `signaler.rs`, `presse_papiers.rs` | « Signaler un problème » (`bords::fenetres::signaler`, sa page `dessin::signaler`) ; le copier-coller des champs (`bords::presse_papiers`) |
| `parametres/` | un module mince (`mod.rs` reprend `Parametres` et `Contexte` de `dessin::parametres` et lit les « effets d'animation » avant de dessiner) ; `fenetre.rs` reprend `bords::fenetres::parametres` ; `modele.rs` reprend `ic_coeur::parametres` |
| `capture.rs`, `dessin.rs` | les captures (`dessin::capture`) ; l'entrée du dessin |

## Le reste

| Où | Quoi |
|---|---|
| `tests/` | `etages.rs` (le cœur ne dépend de rien ; le dessin n'appelle pas Windows ; `unsafe` seulement dans les bords) ; volet et menu sans fenêtre (`sans_fenetre.rs` ; la hauteur du volet dans `sans_fenetre/hauteur_bornee.rs`), Paramètres sans fenêtre (`sans_fenetre_parametres.rs` ; la navigation et les pages communes dans `sans_fenetre_parametres/`) ; une fenêtre posée loin d'un point (`fenetre_loin_d_un_point.rs`) ; polices ; avis de licence à jour ; images de référence ; compatibilité avec les logiciels qui prennent la bibliothèque (`compatibilite.rs`, un fichier par logiciel dans `compatibilite/`, et toute l'API de `main`, nom par nom, dans `compatibilite/api/`) ; `comportements.rs` (`docs/COMPORTEMENTS.md`) |
| `journal/`, `journal/coeur/` | le journal commun des logiciels, repris tel quel de `main` : `journal/LISEZ-MOI.md`, `docs/ORGANIGRAMME-JOURNAL.md` ; aucun lien avec l'interface |
| `docs/LICENCES.md` | avis MIT des crates publiées sans fichier de licence (egui…) |
| `docs/MIGRATION.md`, `ETAT.md`, `ORGANIGRAMME.md`, `PLAN-REFONTE.md` | ce que chaque projet change ; où en est la bibliothèque ; les règles de rangement ; le plan de la refonte |
| `docs/REPORT.md`, `DECISIONS.md` | ce que `main` a reçu et qui est entré dans la refonte ; les exceptions aux règles de propreté, et pourquoi |
| `examples/demo.rs` | un logiciel d'exemple, avec une fenêtre principale (double-clic, « Ouvrir Exemple » en gras, roue dentée, interrupteur écrit) |
| `examples/conserver.rs` | « Conserver ces modifications ? » : un réglage à confirmer, deux captures sans fenêtre |
| `examples/couleurs.rs` | la pastille et le choix de couleur dans une carte, « Annuler » compris : quatre captures sans fenêtre (clair, sombre, avant et après un choix) |
| `examples/menu_choix.rs` | le menu flottant de choix et les logos des pastilles : cinq captures sans fenêtre (clair, sombre, 150 %, menu au-dessus) |
| `examples/section_repliable.rs` | une section repliable dans une page des Paramètres, repliée puis ouverte par la recherche : deux captures sans fenêtre |
| `examples/mise_a_jour.rs` | la page « Mise à jour » dans trois états : captures sans fenêtre |
| `examples/volet_pastilles.rs`, `volet_qui_grandit.rs` | le volet en captures sans fenêtre : pastilles, écrans pas vus, bandeau, alerte ; le volet qui grandit jusqu'à sa hauteur maximale |
| `examples/mesure_ouverture.rs` | mesure l'ouverture du volet et du petit menu, image par image, fenêtre voilée (rien à l'écran) |
| `examples/mesure_sobriete.rs` | mesure la sobriété (mémoire, images au repos, ouverture) contre l'ancienne version, sur GitHub seulement (`ESSAI_SOBRIETE`, workflow `sobriete.yml`, `docs/SOBRIETE.md`) |
| `examples/banc/` | le banc des huit vérifications en vraies fenêtres (`docs/A-LA-MAIN.md`), sur GitHub seulement (workflow `banc.yml`) : `banc.rs` (lancement, ordre, verdicts), `banc/` (une vérification ou un groupe par fichier, les compteurs, les fenêtres), `bord.rs` et `bord/` (ce qu'il demande à Windows, par sujet), `boite.rs` (la boîte « Enregistrer sous ») |

Tests (toutes les crates, journal compris) : `cargo test --workspace -q` ; avant un envoi : `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, et la documentation
sans avertissement (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace`).
