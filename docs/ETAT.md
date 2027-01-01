# État

## En bref

Bibliothèque commune d'interface. La refonte a basculé sur `main` (15 déc., 95e7116) ; `refonte` ne
reçoit plus rien. Version publique permise sur 5aebbfc4 pour Windows, Linux et Mac (audit de suivi
n° 23, à la hauteur) ; les conditions propres à chaque logiciel restent. À faire surtout : le passage
des logiciels, le lecteur d'écran et le tour des fenêtres.
L'ancien texte : `docs/HISTORIQUE.md`.

## Points ouverts

- **Passage à la bascule** : chaque logiciel doit s'y mettre (`MIGRATION.md`, « Passer à la
  refonte »), et refaire sur son commit les conditions 2 et 4 (`PLAN-REFONTE.md` §6).
  Détail : `docs/HISTORIQUE.md`, « # État ».
- **A23-1** : groupe ouvert devant `|`, derrière un nom fermé par `}` ou `*`
  (`journal/coeur/src/nettoyage/numeros/derriere.rs`, avec un essai). **A23-2** : `["SN:", Some(|zorglub`,
  `["SN:",>|zorglub`, `["SN:",\|zorglub`, à cacher ou à noter comme lisibles. Remarques R23-1
  (commentaire de `finit_par_un_point`) et R23-2 (`| Clé := > |`, `| Clé ==> |` lisibles) : à la
  prochaine branche qui touchera le nettoyage, pas de branche exprès.
  Détail : `docs/audits/2026-12-28-suivi-23.md` ; `docs/HISTORIQUE.md`, « A23-1 ».
- **Volet qui ne s'ouvrait pas** (C-146) : corrigé selon nous et fermé par l'audit ; reste KVMSoft à
  relire le journal de sa première version avec le correctif.
  Détail : `docs/HISTORIQUE.md`, « Le volet qui ne s'ouvrait plus ».
- **Tour des vraies fenêtres**, une à une (`docs/A-LA-MAIN.md`) : à faire.
- **Non prouvé** après le banc : matériel réel (carte graphique, plusieurs écrans, échelle), vrai clic
  sur l'icône, refus affiché sous les boutons (C-138), liste Win+V (C-137), origine des 6 objets
  USER, 6 poignées et trois fils sans nom et ouverture ou fermeture ratée du passage 7 (C-131),
  défaut d'origine de C-130. Détail : `docs/HISTORIQUE.md`, « Les huit vérifications ».
- **Jamais vu en vrai** : `Shell_NotifyIconW`, redémarrage de l'Explorateur (C-06), menu de secours,
  boucle de `Horloge::lancer`, C-84 (aucun essai), refus de fermer une fenêtre réduite, arguments entre
  deux processus, relance au double-clic et menu en gras, blocage réel vu par la sonde.
  Détail : `docs/HISTORIQUE.md`, « Pas vérifié ».
- **Lecteur d'écran** (C8) : activer `accesskit` d'eframe. Étape 1 faite (boutons sensibles, C-145,
  VB-46). Avant la suite : chaque logiciel prend la version jugée et marque ses contrôles
  (`MIGRATION.md`, « Les boutons sensibles »). Puis : activer ici, licences, taille de l'exe, essai
  d'un vrai lecteur (étape 4 : il doit pouvoir activer un bouton sensible ; essayer aussi « Annuler »),
  accord écrit de l'Atelier Master en fin d'étape 5. Le découpage en cinq étapes est celui de la
  proposition acceptée le 16 déc. ; l'historique, plus ancien, en compte trois.
  Détail : `docs/HISTORIQUE.md`, « le lecteur d'écran ».
- **Image « Conserver »** (I-4) : la carte dépend de l'heure réelle ; à trancher par l'Atelier Master.
  Détail : `docs/HISTORIQUE.md`, « I-4 ».
- **Noms publics que personne ne prend** (`fenetres::superviser_les_fenetres` et ses types) : gardés,
  la voie 2 du bloc J les annonce (`docs/REPORT.md` §7).
- **« Conserver ces modifications ? » : dire la réponse au logiciel** (demandé le 31 déc.) : un clic
  sur « Conserver » ne lui est pas annoncé, et un retour (clic ou délai) arrive comme un changement
  ordinaire. Prévu : une méthode de plus sur `Reglages`, vide par défaut, qui dit « confirmé » ou
  « rendu » ; à la prochaine branche de code, avec un essai par cas (clic, délai, fermeture).
- **Fenêtre refaite sous la même clé avec une autre forme** : un logiciel mesure environ 0,35 Mo
  gardés à chaque fois par le pilote graphique (pas remesuré ici) ; à voir si on touche cette partie.
- **Suite possible** (M-8) : passer le décodage de l'icône dans `ic-coeur`, retirer les
  `allow(unsafe_code)` devenus inutiles. Détail : `docs/HISTORIQUE.md`, « M-8 ».
- **Branches locales** : 15 effacées le 1er janv. 2027, toutes fusionnées ; leurs têtes et les trois
  gardées : `docs/HISTORIQUE.md`, « Branches locales effacées ».

## Limites et interdictions

- `accesskit` reste désactivé et VB-45 en place jusqu'à l'accord écrit de l'Atelier Master.
- **Aucune version publique sur 437d348** ni, sous Linux ou Mac, sur les commits d'avant
  (`docs/audits/SUIVI.md`, 27 déc.).
- Un défaut d'audit n'est fermé que par l'auditeur ; ici : « corrigé selon nous, commit X ».
- `un_chemin_sans_fin_ne_traine_pas` rouge en CI : lire les durées, une seule relance au plus.
- Une image de référence ne se refait que sur décision écrite (`COMPORTEMENTS.md`, C-115).
- Le numéro de version reste 0.1.0 : les logiciels prennent la bibliothèque par son `rev`.
- Retour arrière de la bascule : `PLAN-REFONTE.md` §7.
- Chemins d'Unix : ce qui reste lisible est écrit dans `journal/LISEZ-MOI.md`.

## Prochaine étape

Faire passer les logiciels à la version jugée, boutons sensibles marqués ; ensuite, étape suivante
du lecteur d'écran. A23-1 et A23-2 avec la prochaine branche du nettoyage.

## Sous-agents en cours

Aucun.
