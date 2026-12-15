//! Les essais de « Signaler un problème » dans le cœur : ce que la fenêtre dit et permet, la copie
//! qui gagne, et ce qui en sort (presse-papiers imité).

use super::sortie::{self, Format, MARQUES, PressePapiers};
use super::*;
use crate::textes::{ANGLAIS, FRANCAIS};

// ---------------------------------------------------------------------------------------
// Où en est la fenêtre

/// Un travail à la fois ; sa fin, quelle qu'elle soit, rend la main.
#[test]
fn un_travail_a_la_fois() {
    let mut s = SuiviSignaler::default();
    assert!(s.commencer(Attente::Preparation));
    assert_eq!(s.avis, Some(Avis::Preparation));
    assert_eq!(s.attente(), Some(Attente::Preparation));
    assert!(!s.champ_modifiable());
    assert!(!s.commencer(Attente::Preparation));
    assert!(!s.bouton_actif(BoutonSignaler::Continuer));
    assert!(s.bouton_actif(BoutonSignaler::Annuler), "annuler répond toujours");
    s.preparation_ratee("Une raison inventée.");
    assert!(s.champ_modifiable() && s.bouton_actif(BoutonSignaler::Continuer));
    assert_eq!(s.ecran(), Ecran::Description);

    assert!(s.commencer(Attente::Preparation));
    s.rapport_pret();
    assert_eq!((s.ecran(), &s.avis), (Ecran::Rapport, &None));
    assert!(s.commencer(Attente::Enregistrement));
    assert!(
        s.champ_modifiable(),
        "le rapport se retouche pendant que la boîte est ouverte"
    );
    assert!(!s.bouton_actif(BoutonSignaler::Enregistrer));
    assert!(s.bouton_actif(BoutonSignaler::Copier));
    s.enregistrement_fini(None);
    assert_eq!((s.attente(), &s.avis), (None, &None), "annuler ne dit rien");
    for (fait, avis) in [(true, Avis::Enregistre), (false, Avis::EnregistrementRefuse)] {
        assert!(s.commencer(Attente::Enregistrement));
        s.enregistrement_fini(Some(fait));
        assert_eq!(s.avis, Some(avis));
    }
}

/// Sous les boutons : l'avis, sinon le champ plein, sinon rien.
#[test]
fn ce_que_dit_la_fenetre() {
    let mut s = SuiviSignaler::default();
    let plein = "é".repeat(DESCRIPTION_MAX);
    assert_eq!(s.ligne_d_avis(&FRANCAIS, "é"), None);
    assert_eq!(
        s.ligne_d_avis(&FRANCAIS, &plein),
        Some((Ton::Normal, FRANCAIS.signaler_limite.into()))
    );
    s.preparation_ratee("  Le journal est illisible. ");
    assert_eq!(
        s.ligne_d_avis(&FRANCAIS, &plein),
        Some((
            Ton::Probleme,
            "Le rapport n'a pas pu être préparé. Le journal est illisible.".into()
        ))
    );
    s.preparation_ratee("");
    assert_eq!(
        s.ligne_d_avis(&ANGLAIS, ""),
        Some((Ton::Probleme, "The report could not be prepared.".into()))
    );
    s.rapport_pret();
    assert_eq!(
        s.ligne_d_avis(&FRANCAIS, &plein),
        None,
        "le rapport n'a pas de limite"
    );
    s.copie_finie(true, &mut String::new());
    assert_eq!(
        s.ligne_d_avis(&FRANCAIS, ""),
        Some((Ton::Bon, FRANCAIS.signaler_copie.into()))
    );
    s.texte_change();
    assert_eq!(s.ligne_d_avis(&FRANCAIS, ""), None);
}

/// Ctrl+X refusé par Windows : le morceau coupé revient, sauf si le texte a changé depuis.
#[test]
fn un_morceau_coupe_revient_s_il_n_est_pas_copie() {
    let coupe = || {
        let mut s = SuiviSignaler::default();
        s.copie_du_champ(Some("un morceau".into()), "un");
        s
    };
    let mut champ = String::from("un");
    coupe().copie_finie(false, &mut champ);
    assert_eq!(champ, "un morceau");
    let mut champ = String::from("un");
    coupe().copie_finie(true, &mut champ);
    assert_eq!(champ, "un");
    let mut champ = String::from("la suite");
    coupe().copie_finie(false, &mut champ);
    assert_eq!(champ, "la suite");
    // Une simple copie (rien de retiré) ne retient rien, et oublie le morceau d'avant.
    let mut s = coupe();
    s.copie_du_champ(Some("un".into()), "un");
    let mut champ = String::from("un");
    s.copie_finie(false, &mut champ);
    assert_eq!(champ, "un");
}

/// Dans le rapport, Échap quitte d'abord le texte ; ailleurs, il ne sert pas ici.
#[test]
fn echap_quitte_d_abord_le_texte() {
    let mut s = SuiviSignaler::default();
    s.champ_actif(true);
    assert!(!s.echap(), "le premier écran se ferme");
    s.rapport_pret();
    assert!(!s.echap(), "rien n'a encore le clavier");
    s.champ_actif(true);
    assert!(s.echap());
    assert!(!s.echap(), "la deuxième fois, la fenêtre se ferme");
}

/// Les boutons de chaque écran, dans leur ordre, et ce que chacun demande.
#[test]
fn chaque_bouton_a_son_geste() {
    use BoutonSignaler as B;
    let mut s = SuiviSignaler::default();
    assert_eq!(s.boutons(), [B::Continuer, B::Annuler]);
    s.rapport_pret();
    assert_eq!(s.boutons(), [B::Copier, B::Enregistrer, B::Fermer]);
    let gestes = [B::Continuer, B::Annuler, B::Copier, B::Enregistrer, B::Fermer].map(|b| geste(b, "r"));
    let attendus = [
        GesteSignaler::Continuer,
        GesteSignaler::Fermer,
        GesteSignaler::Copier("r".into()),
        GesteSignaler::Enregistrer,
        GesteSignaler::Fermer,
    ];
    assert_eq!(gestes, attendus);
}

/// Des copies coup sur coup : une à la fois, et la dernière gagne toujours.
#[test]
fn la_derniere_copie_gagne() {
    let mut c = Copies::default();
    assert_eq!(c.demander("premier".into()).as_deref(), Some("premier"));
    assert_eq!(c.demander("deuxième".into()), None);
    assert_eq!(c.demander("troisième".into()), None);
    assert_eq!(c.finie().as_deref(), Some("troisième"));
    assert_eq!(c.demander("quatrième".into()), None, "la troisième est en cours");
    assert_eq!(c.finie().as_deref(), Some("quatrième"));
    assert_eq!(c.finie(), None);
    assert_eq!(c.demander("cinquième".into()).as_deref(), Some("cinquième"));
}

// ---------------------------------------------------------------------------------------
// Les marques du presse-papiers

#[derive(Debug, Clone, PartialEq, Eq)]
enum Fait {
    Ouvert,
    Vide,
    Pose(Format, Vec<u8>),
    Ferme,
}

/// Un presse-papiers imité, qui refuse le geste de ce rang (0 : ouvrir, 1 : vider, puis chaque
/// pose), et qui tient son contenu comme Windows.
#[derive(Default)]
struct FauxPresse {
    refuse: Option<usize>,
    rang: usize,
    faits: Vec<Fait>,
    contenu: Vec<Format>,
}

impl FauxPresse {
    fn accepte(&mut self) -> bool {
        let accepte = self.refuse != Some(self.rang);
        self.rang += 1;
        accepte
    }
}

impl PressePapiers for FauxPresse {
    fn ouvrir(&mut self) -> bool {
        let accepte = self.accepte();
        if accepte {
            self.faits.push(Fait::Ouvert);
        }
        accepte
    }

    fn vider(&mut self) -> bool {
        let accepte = self.accepte();
        if accepte {
            self.faits.push(Fait::Vide);
            self.contenu.clear();
        }
        accepte
    }

    fn poser(&mut self, format: Format, octets: &[u8]) -> bool {
        let accepte = self.accepte();
        if accepte {
            self.faits.push(Fait::Pose(format, octets.into()));
            self.contenu.push(format);
        }
        accepte
    }

    fn fermer(&mut self) {
        self.faits.push(Fait::Ferme);
    }
}

#[test]
fn la_copie_porte_ses_trois_marques() {
    let mut presse = FauxPresse::default();
    assert!(sortie::copier(&mut presse, "é\nb"));
    let zero = vec![0, 0, 0, 0];
    let texte: Vec<u8> = "é\r\nb\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let pose = |nom| Fait::Pose(Format::Nomme(nom), zero.clone());
    assert_eq!(
        presse.faits,
        [
            Fait::Ouvert,
            Fait::Vide,
            pose("ExcludeClipboardContentFromMonitorProcessing"),
            pose("CanIncludeInClipboardHistory"),
            pose("CanUploadToCloudClipboard"),
            Fait::Pose(Format::Texte, texte),
            Fait::Ferme,
        ]
    );
}

#[test]
fn une_marque_refusee_et_rien_n_est_copie() {
    // Vider, chacune des marques, puis le texte.
    for rang in 1..=MARQUES.len() + 2 {
        let mut presse = FauxPresse {
            refuse: Some(rang),
            ..Default::default()
        };
        assert!(!sortie::copier(&mut presse, "Un rapport"), "rang {rang}");
        assert_eq!(presse.contenu, [], "rang {rang}");
        assert_eq!(presse.faits.last(), Some(&Fait::Ferme), "rang {rang}");
        let fermetures = presse.faits.iter().filter(|f| **f == Fait::Ferme).count();
        assert_eq!(fermetures, 1, "rang {rang}");
        assert!(
            !presse
                .faits
                .iter()
                .any(|f| matches!(f, Fait::Pose(Format::Texte, _))),
            "le texte n'est jamais posé, rang {rang}"
        );
    }
    // Pas pu l'ouvrir : on n'y touche pas.
    let mut presse = FauxPresse {
        refuse: Some(0),
        ..Default::default()
    };
    assert!(!sortie::copier(&mut presse, "Un rapport"));
    assert_eq!(presse.faits, []);
}

/// La copie ordinaire des champs (C-142) : le texte seul, aucune marque, et le presse-papiers
/// toujours refermé.
#[test]
fn la_copie_ordinaire_n_a_aucune_marque() {
    let mut presse = FauxPresse::default();
    assert!(sortie::copier_simplement(&mut presse, "é\nb"));
    let texte: Vec<u8> = "é\r\nb\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(
        presse.faits,
        [
            Fait::Ouvert,
            Fait::Vide,
            Fait::Pose(Format::Texte, texte),
            Fait::Ferme,
        ]
    );
    // Vider refusé, puis le texte : rien n'est copié, et le presse-papiers est refermé.
    for rang in 1..=2 {
        let mut presse = FauxPresse {
            refuse: Some(rang),
            ..Default::default()
        };
        assert!(!sortie::copier_simplement(&mut presse, "Un texte"), "rang {rang}");
        assert_eq!(presse.contenu, [], "rang {rang}");
        assert_eq!(presse.faits.last(), Some(&Fait::Ferme), "rang {rang}");
    }
    let mut presse = FauxPresse {
        refuse: Some(0),
        ..Default::default()
    };
    assert!(!sortie::copier_simplement(&mut presse, "Un texte"));
    assert_eq!(presse.faits, []);
}

// ---------------------------------------------------------------------------------------
// Le fichier

/// UTF-8 avec BOM, lignes de Windows, sans zéro ; relu, c'est le texte de l'écran.
#[test]
fn le_fichier_octet_par_octet() {
    assert_eq!(sortie::normaliser("a\r\nb\rc\0d\n"), "a\nb\ncd\n");
    assert_eq!(
        sortie::octets_du_fichier("Été\r\nfin\0\n"),
        b"\xEF\xBB\xBF\xC3\x89t\xC3\xA9\r\nfin\r\n"
    );
    assert_eq!(sortie::octets_du_fichier(""), [0xEF, 0xBB, 0xBF]);
}

#[test]
fn le_nom_propose_est_un_nom_de_fichier() {
    assert_eq!(
        sortie::nom_propose(&FRANCAIS, "Exemple"),
        "Signalement Exemple.txt"
    );
    assert_eq!(
        sortie::nom_propose(&ANGLAIS, "Exemple"),
        "Problem report Exemple.txt"
    );
    assert_eq!(
        sortie::nom_propose(&FRANCAIS, " A/B:\u{7}? "),
        "Signalement A-B---.txt"
    );
    assert_eq!(sortie::nom_propose(&FRANCAIS, ""), "Signalement.txt");
}

/// La fenêtre s'ouvre en entier dans la zone de travail des petits écrans visés (1366 × 768 à
/// 150 %, 1920 × 1080 à 200 %) : la barre des tâches (48 points, celle de Windows 11) et sa barre
/// de titre comprises. Sur un grand écran, elle garde sa taille voulue ; jamais sous sa plus
/// petite taille.
#[test]
fn la_fenetre_tient_sur_les_petits_ecrans() {
    const BARRE_DES_TACHES: f32 = 48.0;
    for (ecran, echelle) in [([1366, 768], 1.5), ([1920, 1080], 2.0)] {
        let barre = (BARRE_DES_TACHES * echelle) as i32;
        let zone = [ecran[0], ecran[1] - barre];
        let t = taille_d_ouverture(zone, echelle);
        let [l, h] = [zone[0] as f32 / echelle, zone[1] as f32 / echelle];
        assert!(t[0] <= l && t[1] + BARRE_DE_TITRE <= h, "{ecran:?} : {t:?}");
        assert!(
            t[0] >= TAILLE_MIN[0] && t[1] >= TAILLE_MIN[1],
            "{ecran:?} : {t:?}"
        );
    }
    // 1366 × 768 à 150 % : 512 points de haut, moins 48 de barre des tâches et 32 de barre de
    // titre ; la largeur voulue tient.
    assert_eq!(taille_d_ouverture([1366, 768 - 72], 1.5), [600.0, 432.0]);
    // 1920 × 1080 à 200 % : la taille voulue tient.
    assert_eq!(taille_d_ouverture([1920, 1080 - 96], 2.0), TAILLE);
    // Un grand écran, ou une zone tout juste assez grande : la taille voulue.
    assert_eq!(taille_d_ouverture([2560, 1392], 1.0), TAILLE);
    assert_eq!(taille_d_ouverture([600, 472], 1.0), TAILLE);
    // Juste trop étroit, juste trop bas : un point de moins.
    assert_eq!(taille_d_ouverture([599, 472], 1.0), [599.0, 440.0]);
    assert_eq!(taille_d_ouverture([600, 471], 1.0), [600.0, 439.0]);
    // Un écran étroit à 200 % : 400 points de large.
    assert_eq!(taille_d_ouverture([800, 1400], 2.0), [400.0, 440.0]);
    // Plus petit que tout : la plus petite taille, la fenêtre se redimensionne de là.
    assert_eq!(taille_d_ouverture([200, 200], 1.0), TAILLE_MIN);
    // Une échelle nulle, négative ou illisible : rien à borner.
    assert_eq!(taille_d_ouverture([800, 600], 0.0), TAILLE);
    assert_eq!(taille_d_ouverture([800, 600], -1.5), TAILLE);
    assert_eq!(taille_d_ouverture([200, 200], -1.0), TAILLE);
    assert_eq!(taille_d_ouverture([800, 600], f32::NAN), TAILLE);
    const { assert!(TAILLE_MIN[0] <= TAILLE[0] && TAILLE_MIN[1] <= TAILLE[1]) };
}
