# Carte

| Où | Quoi |
|---|---|
| `src/lib.rs` | les traits `Reglages` (les Paramètres) et `Logiciel` (l'icône, le volet, le menu), `Identite`, `Etat`, `Communs`, les clés communes |
| `src/textes.rs` | les mots écrits par la bibliothèque, en français et en anglais |
| `src/theme.rs`, `apparence.rs`, `polices.rs` | couleurs Windows 11, clair/sombre, accent (relus sur les messages de Windows : `apparence::message_de_windows`), `Ton` (normal, bon, en cours, attention, problème : couleur, glyphe, fond de bandeau), durées d'animation, polices Segoe |
| `src/horloge.rs` | l'icône près de l'horloge, une seule copie, `Horloge::lancer`, `Poste` (dont `ouvrir_volet`, sur une alerte ou seul) |
| `src/zone.rs` | plusieurs icônes à la fois pour un logiciel qui garde sa boucle de messages : `Zone` (poser, retirer, notifier sur une icône, clic avec l'icône et sa place, menu gris de Windows avec cases et sous-menus) ; `FenetresCommunes` et `Aiguilleur` : le volet, le petit menu et les Paramètres communs pour ces icônes |
| `src/sonde.rs` | la sonde des fils : clics de l'icône, boucles imbriquées, chien de garde (un compteur de battements et une « dernière étape » par fil ; un fil au repos n'est ni réveillé ni dit bloqué), tout au journal du logiciel |
| `src/fenetres.rs`, `volet.rs`, `surface.rs` | le fil des fenêtres, l'aiguillage d'un clic d'icône (`envoyer_le_clic`), la fenêtre unique du volet et du petit menu (la fenêtre principale de la boucle), leur contenu (hauteur bornée : `dessiner_borne`) ; la supervision d'une boucle de fenêtres tenue par le logiciel (`superviser_les_fenetres`) |
| `src/autres_fenetres.rs` | les autres fenêtres de la boucle (Paramètres, fenêtres du logiciel) |
| `src/reprise.rs` | le dessin des fenêtres attend la fin d'un réveil de Windows (veille, écran éteint, 2 s après la reprise) ; lu avant toute image OpenGL |
| `src/briques.rs`, `mesures.rs` | les briques du volet ; les mesures communes du volet, du menu et des Paramètres |
| `src/pastilles.rs`, `pastilles/cases.rs` | les pastilles (avec leur badge « attention ») et les choix illustrés (sous-ligne colorée par son ton) ; les cases d'écran : plan des écrans, veille, débranchée, « pas vue » (hachurée, logo « débranché ») |
| `src/bandeau.rs` | le bandeau du volet (`Logiciel::bandeau`) : une bande pleine largeur selon son ton, titre et phrase |
| `src/alerte.rs` | l'alerte du volet : un choix illustré à confirmer montre titre, phrase et deux boutons à la place des briques ; seul « confirmer » rend la clé ; boutons jamais sous la souris |
| `src/toutes_faites.rs` | la fenêtre simple et la fenêtre de lecture |
| `src/signaler.rs` et `src/signaler/` | la fenêtre « Signaler un problème » : `signaler.rs` l'ouvre et fait le lien avec le logiciel et Windows (trait `Bord`) ; `page.rs` dessine ses deux écrans ; `sortie.rs` (pur) : les octets du fichier et du presse-papiers, les marques « ni historique ni en ligne » ; `essais.rs` |
| `src/presse_papiers.rs` | copier, couper et coller dans les champs : un greffon d'egui reconnaît les raccourcis et confie tout à un fil à part ; la réponse n'est collée qu'à temps, dans la même fenêtre et le même champ |
| `src/systeme/` | `presse_papiers.rs` (le vrai presse-papiers) et `enregistrer_sous.rs` (la boîte de Windows), pour `signaler` et `src/presse_papiers.rs` ; jamais sur le fil des fenêtres |
| `src/menu.rs` | l'ordre du petit menu |
| `src/parametres/` | les Paramètres : modèle (pages, Annuler, « Conserver ces modifications ? »), dessin, fenêtre |
| `src/nuancier.rs` | le nuancier : pastille de couleur, grille, bouton qui ouvre la grille (choisir une couleur sans taper de code) |
| `src/couleurs.rs` | les couleurs dans les Paramètres, aux couleurs du volet : `pastille_de_carte` (la pastille d'un appareil dans une carte), `choisir_couleur` (rangée de pastilles rondes : flèches, Entrée ou Espace, contour de focus ; sur des lignes égales si elle ne tient pas, `colonnes`), `carte_couleur` (la carte, avec « Annuler » en option), `palette()` = `apparence::couleurs_pastilles()` (10 couleurs, les 6 premiers rangs inchangés) |
| `src/seuils.rs` | la barre à seuils : une barre de 0 à 100 coupée en zones colorées, dont on règle les limites en glissant les poignées (ou au clavier) |
| `src/dessin.rs`, `icones.rs` | cartes, interrupteurs, bandeau, boutons, champ de raccourci ; les icônes communes |
| `src/place.rs`, `clics.rs`, `systeme.rs` | placement près de la barre des tâches, fenêtre loin d'un point (`loin_de`), clics de l'icône, appels à Windows (dont le sélecteur de dossier et les fenêtres sans fantôme) |
| `src/capture.rs` | captures PNG du volet (ouvert sur une alerte compris : `volet_alerte`), du petit menu et des Paramètres pour la documentation, sans fenêtre |
| `src/menu_choix.rs` | le menu flottant de choix (logique pure : touches, placement, nom pour le lecteur d'écran ; puis le dessin dans une `Area`) |
| `src/verification.rs` | contrôles des polices, pour les tests des logiciels |
| `journal/coeur/src/` | le cœur du journal commun (paquet à part, sans dépendance ; `docs/ORGANIGRAMME-JOURNAL.md`) : `nettoyage.rs` et `nettoyage/` (une règle par fichier : `appareils`, `reseau`, `chemins`, `adresses`, `numeros`, `noms` ; `caches` : ce qu'il faut cacher, et le sel ; `marques` : ce qui est posé à la place ; `plantage`), `forme.rs`, `repetitions.rs`, `tenue.rs` (`tenue/declaration.rs`), `rapport.rs` (`rapport/horaires.rs`), `texte.rs` (lire un texte lettre à lettre ; `texte/mal_lu.rs` : les accents mal lus) |
| `journal/coeur/tests/essais/` | les essais du cœur, un fichier par règle ; `intact.rs` : ce que le nettoyage ne doit pas prendre ; `proprietes.rs` : des messages au hasard ; `lecteur_kvmsoft.rs` : le lecteur de KVMSoft, recopié pour l'essai croisé |
| `journal/src/` | le journal commun (paquet à part : le cœur et Windows, sans egui) : `journal.rs` (`Journal`, ce que voit un logiciel), `reglages.rs`, `partage.rs` (la file et les deux verrous), `ecrivain.rs` (le fil « journal »), `noms.rs` (le fil passager qui demande les noms à cacher), `relecture.rs` (les dernières lignes, pour le rapport), `plume.rs` (la seule chose qui écrit une ligne), `disque.rs` et `disque/vrai.rs` (la seule porte vers les fichiers), `plantage.rs` (le crochet), `bord.rs` (`Bord`, ce que le PC dit) et `bord/` (`ce_pc`, `appels` à Windows), `sel.rs`, `fil.rs` |
| `journal/src/essais/`, `journal/tests/essais/` | ses essais : disque et PC imités, vrai disque ; puis par la façade, avec un second processus (`journal/programme-d-essai/`) |
| `tests/` | volet, menu et Paramètres sans fenêtre ; polices ; avis de licence à jour ; `palette_pastilles.rs` : les couleurs des pastilles (ΔE2000 d'au moins 12, lisibles, rangs gardés) |
| `docs/LICENCES.md` | avis MIT des crates publiées sans fichier de licence (egui…) |
| `docs/MIGRATION.md`, `ETAT.md` | ce que chaque projet change ; où en est la bibliothèque |
| `examples/demo.rs` | un logiciel d'exemple, avec une fenêtre principale (double-clic, « Ouvrir Exemple » en gras, roue dentée, interrupteur écrit), un bandeau, un choix à confirmer, « Revoir l'alerte » (`ouvrir_volet`), une fenêtre ouverte loin de la souris et « Signaler un problème » (rapport inventé) |
| `examples/conserver.rs` | « Conserver ces modifications ? » : un réglage à confirmer, deux captures sans fenêtre |
| `examples/couleurs.rs` | la pastille et le choix de couleur dans une carte, « Annuler » compris : quatre captures sans fenêtre (clair, sombre, avant et après un choix) |
| `examples/menu_choix.rs` | le menu flottant de choix et les logos des pastilles : cinq captures sans fenêtre (clair, sombre, 150 %, menu au-dessus) |
| `examples/section_repliable.rs` | une section repliable dans une page des Paramètres, repliée puis ouverte par la recherche : deux captures sans fenêtre |
| `examples/mesure_ouverture.rs` | mesure l'ouverture du volet et du petit menu, image par image, fenêtre voilée (rien à l'écran) |

Tests : `cargo test -q` ; avant un envoi : `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo deny check`.
