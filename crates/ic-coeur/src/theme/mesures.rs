//! Les mesures communes du volet, du petit menu et des Paramètres (points), écrites une seule
//! fois : tous les logiciels ont le même dessin (règles : interface Windows 11, points 6 et
//! 7). Le petit menu prend celles des menus de Windows 11 ; les Paramètres, celles de
//! PowerPeek ; le volet, celles du volet réseau de Windows 11.

use super::{TAILLE_ICONE, TAILLE_PETIT};

// ---- Le dessin commun (fenêtres, Paramètres, volet) ------------------------------------

/// L'écart qu'egui laisse entre deux éléments, en largeur comme en hauteur.
pub const ESPACEMENT: f32 = 8.0;
/// L'écart serré entre un titre et la phrase dessous (bandeau, en-tête d'une fenêtre simple).
pub const ECART_TITRE_PHRASE: f32 = 2.0;
/// Le petit écart entre deux morceaux d'une même ligne : un petit glyphe et son texte, un nom et
/// sa mention.
pub const ECART_PETIT: f32 = 4.0;
/// La place d'un petit glyphe (à la taille du texte secondaire) et de son écart, dans une ligne.
pub const PLACE_PETIT_GLYPHE: f32 = TAILLE_PETIT + ECART_PETIT;
/// La largeur de la place de l'icône d'un état, devant son texte.
pub const ETAT_ICONE: f32 = 18.0;
/// La hauteur de la place d'une icône devant une ligne de texte courant (celle de la ligne).
pub const PLACE_ICONE_HAUTEUR: f32 = 20.0;
/// L'épaisseur du contour de focus (clavier), comme Windows.
pub const FOCUS_TRAIT: f32 = 2.0;
/// L'écart entre un élément et son contour de focus.
pub const FOCUS_ECART: f32 = 1.0;
/// La piste d'un interrupteur de Windows 11 : largeur.
pub const INTERRUPTEUR_LARGEUR: f32 = 40.0;
/// La piste d'un interrupteur de Windows 11 : hauteur.
pub const INTERRUPTEUR_HAUTEUR: f32 = 20.0;
/// L'arrondi de la barre d'accent qui marque l'élément choisi (page de la navigation, choix
/// illustré actif).
pub const BARRE_ACCENT_ARRONDI: u8 = 2;
/// L'épaisseur de la barre d'avancement ; aussi le plus petit morceau rempli (un rond).
pub const BARRE_AVANCEMENT: f32 = 6.0;

// ---- Le petit menu (menus de Windows 11) ---------------------------------------------

/// Hauteur d'une ligne du petit menu.
pub const MENU_LIGNE: f32 = 32.0;
/// Écart entre deux lignes du petit menu.
pub const MENU_ECART: f32 = 2.0;
/// Marge autour des lignes du petit menu.
pub const MENU_MARGE: f32 = 4.0;
/// Largeur du petit menu, au moins.
pub const MENU_LARGEUR: f32 = 240.0;

// ---- Les lignes (petit menu et briques du volet) --------------------------------------

/// Centre de l'icône d'une ligne, depuis son bord gauche.
pub const LIGNE_ICONE_X: f32 = 20.0;
/// Taille de l'icône d'une ligne.
pub const LIGNE_ICONE: f32 = TAILLE_ICONE;
/// Où commence le texte d'une ligne, depuis son bord gauche.
pub const LIGNE_TEXTE_X: f32 = 42.0;
/// Marge à droite du contenu d'une ligne.
pub const LIGNE_MARGE_DROITE: f32 = 12.0;
/// Écart minimal entre le texte d'une ligne et l'aide de droite (un raccourci, un pourcentage).
pub const LIGNE_ECART: f32 = 16.0;
/// Arrondi du fond survolé d'une ligne.
pub const LIGNE_ARRONDI: u8 = 4;
/// Hauteur d'un séparateur (un trait d'un point au milieu).
pub const SEPARATEUR: f32 = 9.0;

// ---- Le volet (volet réseau de Windows 11) --------------------------------------------

/// Largeur du volet, au moins.
pub const VOLET_LARGEUR: f32 = 320.0;
/// La hauteur du volet avant que son contenu ne soit mesuré (sa fenêtre, cachée, est créée à
/// cette taille) ; il prend ensuite la hauteur de son contenu.
pub const VOLET_HAUTEUR_AVANT_MESURE: f32 = 300.0;
/// La hauteur du petit menu avant que ses lignes ne soient mesurées, comme
/// [`VOLET_HAUTEUR_AVANT_MESURE`].
pub const MENU_HAUTEUR_AVANT_MESURE: f32 = 200.0;
/// Largeur du volet et du petit menu, au plus.
pub const LARGEUR_MAX: f32 = 400.0;
/// Marge autour du contenu du volet.
pub(crate) const VOLET_MARGE: f32 = 6.0;
/// Marge à gauche et à droite du bloc de l'état, en haut du volet.
pub const VOLET_MARGE_ETAT: f32 = 14.0;
/// Hauteur d'une brique du volet (interrupteur, choix, appareil, action).
pub const VOLET_LIGNE: f32 = 36.0;
/// Hauteur d'un choix segmenté.
pub const VOLET_SEGMENTS: f32 = 32.0;
/// Écart entre deux briques.
pub const VOLET_ECART: f32 = 2.0;
/// Hauteur d'un titre de section.
pub const VOLET_SECTION: f32 = 28.0;
/// Hauteur d'une ligne de la liste des raccourcis.
pub const VOLET_RACCOURCI: f32 = 24.0;
/// Hauteur de la barre d'un appareil.
pub const VOLET_BARRE: f32 = 4.0;
/// Hauteur de la sous-ligne d'un appareil.
pub const VOLET_SOUS_LIGNE: f32 = 18.0;
/// Côté de la tuile de l'image d'un appareil (son icône dessinée par le logiciel).
pub const VOLET_TUILE: f32 = 44.0;
/// Hauteur du petit bouton dans la sous-ligne d'un appareil (« Oublier »).
pub const VOLET_BOUTON: f32 = 22.0;
/// Ce que ce petit bouton ajoute à son texte, à gauche et à droite ensemble.
pub const VOLET_BOUTON_MARGES: f32 = 20.0;
/// La sous-ligne d'un appareil remonte de tant vers son nom ; avec un bouton, elle reste à sa
/// place et la brique grandit d'autant.
pub const VOLET_SOUS_LIGNE_REMONTE: f32 = 4.0;
/// Marge à gauche de la tuile d'un appareil.
pub const VOLET_TUILE_MARGE: f32 = 8.0;
/// Écart entre la tuile d'un appareil et son texte.
pub const VOLET_TUILE_ECART: f32 = 12.0;
/// Largeur du carré coloré d'une pastille d'appareil (rangée « Ordinateurs »).
pub const PASTILLE_LARGEUR: f32 = 26.0;
/// Hauteur du carré coloré d'une pastille d'appareil.
pub const PASTILLE_HAUTEUR: f32 = 20.0;
/// L'arrondi du carré coloré d'une pastille (aussi celui d'une ligne du menu de choix).
pub const PASTILLE_ARRONDI: u8 = 4;
/// L'écart entre le nom d'une pastille (ou sa mention) et son glyphe.
pub const PASTILLE_ECART_GLYPHE: f32 = 6.0;
/// Un logo dans un carré coloré est dessiné plus grand que la lettre de tant : les glyphes de
/// Segoe Fluent Icons paraissent plus petits qu'une lettre de même taille.
pub const LOGO_EN_PLUS: f32 = 4.0;
/// Hauteur d'un choix illustré (deux lignes).
pub const ILLUSTRE_LIGNE: f32 = 52.0;
/// Largeur d'une case d'écran, dans l'illustration d'un choix illustré.
pub const ILLUSTRE_CASE_L: f32 = 24.0;
/// Hauteur d'une case d'écran, dans l'illustration d'un choix illustré.
pub const ILLUSTRE_CASE_H: f32 = 18.0;
/// Écart entre deux cases d'écran d'une illustration.
pub const ILLUSTRE_CASE_ECART: f32 = 3.0;
/// Nombre de cases d'écran d'une illustration, au plus.
pub const ILLUSTRE_CASES_MAX: usize = 4;
/// Largeur fixe de l'illustration d'un choix illustré : le texte commence au même endroit d'une ligne à l'autre.
pub const ILLUSTRE_LARGEUR: f32 =
    ILLUSTRE_CASES_MAX as f32 * ILLUSTRE_CASE_L + (ILLUSTRE_CASES_MAX - 1) as f32 * ILLUSTRE_CASE_ECART;
/// La barre d'accent à gauche d'un choix illustré actif : largeur et hauteur.
pub const ILLUSTRE_BARRE: [f32; 2] = [3.0, 18.0];
/// La plus petite hauteur d'une case du plan des écrans qui porte encore sa lettre ou sa lune ;
/// en dessous, la case n'est que sa couleur ([`super::genre_du_plan`]).
pub const PLAN_CASE_H_MIN: f32 = 12.0;

/// Côté du bouton carré de la roue dentée des Paramètres, en haut à droite du volet, sur la
/// ligne du titre.
pub const VOLET_ROUE: f32 = 36.0;
/// Marge à droite de la ligne du titre du volet.
pub const VOLET_ENTETE_DROITE: f32 = 6.0;
/// Écart minimal entre le titre (ou la version) et la roue.
pub(crate) const VOLET_ENTETE_ECART: f32 = 8.0;

// ---- Les Paramètres (PowerPeek) -------------------------------------------------------

/// Taille de la fenêtre des Paramètres au premier lancement (largeur, hauteur).
pub const PARAMETRES_TAILLE: [f32; 2] = [920.0, 680.0];
/// Taille minimale de la fenêtre des Paramètres (largeur, hauteur).
pub const PARAMETRES_TAILLE_MIN: [f32; 2] = [700.0, 500.0];
/// Largeur de la navigation, au moins.
pub const NAVIGATION_LARGEUR_MIN: f32 = 250.0;
/// Largeur de la navigation, au plus.
pub const NAVIGATION_LARGEUR_MAX: f32 = 340.0;
/// Les marges de la navigation (gauche, droite, haut, bas).
pub const NAVIGATION_MARGES: [i8; 4] = [10, 6, 18, 12];
/// Les marges des fenêtres simples et de « Signaler un problème » (gauche et droite, haut et
/// bas).
pub const FENETRE_MARGES: [i8; 2] = [24, 20];
/// Les marges de la barre que le logiciel dessine au-dessus du texte de la fenêtre de lecture
/// (gauche et droite, haut et bas).
pub const LECTURE_BARRE_MARGES: [i8; 2] = [12, 8];
/// Hauteur d'un bouton ; aussi la largeur d'un bouton sans texte (carré).
pub const BOUTON_HAUTEUR: f32 = 32.0;
/// Largeur minimale d'un bouton qui a un texte.
pub const BOUTON_LARGEUR_MIN: f32 = 80.0;
/// Ce qu'un bouton ajoute à son texte, à gauche et à droite ensemble.
pub const BOUTON_MARGES: f32 = 28.0;
/// La place de l'icône d'un bouton, devant son texte (icône et écart).
pub const BOUTON_PLACE_ICONE: f32 = 24.0;
/// Hauteur d'une ligne de la navigation.
pub const NAVIGATION_LIGNE: f32 = 38.0;
/// L'arrondi du fond d'une ligne de la navigation (survolée ou choisie), et de son focus.
pub const NAVIGATION_ARRONDI: u8 = 5;
/// La barre d'accent à gauche de la page choisie : largeur et hauteur.
pub const NAVIGATION_BARRE: [f32; 2] = [3.0, 16.0];
/// Centre de l'icône d'une ligne de la navigation, depuis son bord gauche.
pub const NAVIGATION_ICONE_X: f32 = 24.0;
/// Où commence le texte d'une ligne de la navigation, depuis son bord gauche.
pub const NAVIGATION_TEXTE_X: f32 = 46.0;
/// Place gardée à droite d'une ligne de la navigation.
pub(crate) const NAVIGATION_DROITE: f32 = 32.0;
/// Rayon du point d'alerte d'une ligne de la navigation.
pub const RAYON_ALERTE: f32 = 4.0;
/// Centre du point d'alerte, depuis le bord droit de la ligne.
pub const NAVIGATION_ALERTE_DROITE: f32 = 16.0;
/// Côté du logo, en haut de la navigation.
pub const TAILLE_LOGO: f32 = 32.0;
/// Taille du nom du logiciel, à côté du logo.
pub const TAILLE_NOM: f32 = 16.0;
/// L'espace entre les pages du logiciel et les trois pages communes.
pub const ESPACE_COMMUNES: f32 = 6.0;

/// L'espace ajouté entre deux blocs d'une page des Paramètres (sous le titre de la page, avant
/// un titre de section, sous un bandeau ou une bulle), en plus de [`ESPACEMENT`].
pub const ESPACE_ENTRE_BLOCS: f32 = 8.0;

// ---- Les cartes des Paramètres -----------------------------------------------------------

/// Les marges intérieures d'une carte (gauche et droite, haut et bas).
pub const CARTE_MARGES: [i8; 2] = [16, 10];
/// La hauteur minimale d'une carte, sans ses marges.
pub const CARTE_HAUTEUR: f32 = 48.0;
/// La largeur de la place de l'icône d'une carte, devant son texte.
pub const CARTE_PLACE_ICONE: f32 = 28.0;
/// La taille de l'icône d'une carte.
pub const CARTE_ICONE: f32 = 20.0;
/// L'espace entre la place de l'icône d'une carte (ou son logo) et son texte.
pub const CARTE_ECART_ICONE: f32 = 8.0;
/// L'espace au-dessus du titre d'une carte qui a une explication.
pub const CARTE_HAUT_TEXTE: f32 = 4.0;
/// La largeur du texte d'une carte, au moins.
pub const CARTE_TEXTE_MIN: f32 = 160.0;
/// La place réservée à droite d'une carte pour un contrôle simple (interrupteur, un bouton).
pub const CARTE_PLACE_CONTROLE: f32 = 200.0;
/// La place du chevron à droite d'une carte qui s'ouvre (sous-page, section repliable).
pub const CARTE_PLACE_CHEVRON: f32 = 24.0;
/// La place réservée à droite d'une carte pour une question et ses deux réponses (« Non »,
/// « Oui, effacer »).
pub const CARTE_PLACE_QUESTION: f32 = 260.0;
