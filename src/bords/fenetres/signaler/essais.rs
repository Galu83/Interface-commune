//! Les essais de la fenêtre « Signaler un problème » : sans fenêtre, sans fil, sans jamais toucher
//! au vrai presse-papiers ni à une boîte de Windows (tout passe par des imitations).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Event, Key, Modifiers};
use ic_coeur::gestes::signaler::Avis;

use super::*;
use crate::bords::ignorer::ignorer;
use crate::dessin::signaler::essais::{CTRL, copies_d_egui};
use crate::dessin::signaler::{BoutonSignaler, Ecran};
use crate::textes::FRANCAIS;

mod banc;

use banc::Banc;

// ---------------------------------------------------------------------------------------
// D'un écran à l'autre

#[test]
fn de_la_description_au_rapport() {
    let mut b = Banc::new(|description| Ok(format!("Rapport\r\nde l'essai\0 : {description}")));
    assert_eq!(b.contenu.etat.ecran(), Ecran::Description);
    // Le clavier est déjà dans le champ.
    b.ecrire("La fenêtre a disparu.");
    b.cliquer(BoutonSignaler::Continuer);
    assert_eq!(b.travaux(), 1);
    // Le logiciel prépare : la fenêtre le dit, et « Continuer » ne relance rien.
    assert_eq!(b.avis(), Some(&Avis::Preparation));
    b.cliquer(BoutonSignaler::Continuer);
    b.images(3);
    assert_eq!(b.travaux(), 1);
    assert_eq!(b.contenu.etat.ecran(), Ecran::Description);
    b.finir();
    assert_eq!(b.bord.redessins.load(Ordering::Relaxed), 1);
    assert_eq!(b.contenu.etat.ecran(), Ecran::Rapport);
    assert_eq!(
        b.contenu.etat.rapport,
        "Rapport\nde l'essai : La fenêtre a disparu."
    );
    assert_eq!(b.avis(), None);
    b.cliquer(BoutonSignaler::Fermer);
    assert!(b.fermee);
}

#[test]
fn une_description_vide_suffit() {
    let mut b = Banc::new(|description| Ok(format!("[{description}]")));
    b.cliquer(BoutonSignaler::Continuer);
    b.finir();
    assert_eq!(b.contenu.etat.rapport, "[]");
}

#[test]
fn annuler_ou_echap_ferment_sans_rien_demander() {
    let mut b = Banc::new(|_| Ok(String::new()));
    b.ecrire("Un début.");
    b.cliquer(BoutonSignaler::Annuler);
    assert!(b.fermee);
    assert_eq!(b.travaux(), 0);

    let mut b = Banc::new(|_| Ok(String::new()));
    b.ecrire("Un début.");
    b.touche(Key::Escape, Modifiers::default());
    assert!(b.fermee);
}

#[test]
fn annuler_pendant_la_preparation() {
    let mut b = Banc::new(|_| Ok("Trop tard".into()));
    b.cliquer(BoutonSignaler::Continuer);
    b.cliquer(BoutonSignaler::Annuler);
    assert!(b.fermee);
}

#[test]
fn l_echec_du_logiciel_se_dit_et_se_reessaie() {
    let essais = Arc::new(AtomicU32::new(0));
    let compte = essais.clone();
    let mut b = Banc::new(move |description| match compte.fetch_add(1, Ordering::Relaxed) {
        0 => Err("Le journal est illisible.".into()),
        1 => panic!("un plantage inventé"),
        _ => Ok(description),
    });
    b.ecrire("Mon souci");
    b.cliquer(BoutonSignaler::Continuer);
    b.finir();
    assert_eq!(b.contenu.etat.ecran(), Ecran::Description);
    let dit = b.avis().expect("un avis").texte(&FRANCAIS);
    assert_eq!(
        dit,
        "Le rapport n'a pas pu être préparé. Le journal est illisible."
    );
    // Un plantage du logiciel se dit aussi, sans détail, et ne ferme rien.
    b.cliquer(BoutonSignaler::Continuer);
    b.finir();
    let dit = b.avis().expect("un avis").texte(&FRANCAIS);
    assert_eq!(dit, "Le rapport n'a pas pu être préparé.");
    // Ce qui était écrit est toujours là.
    b.cliquer(BoutonSignaler::Continuer);
    b.finir();
    assert_eq!(b.contenu.etat.rapport, "Mon souci");
    assert_eq!(essais.load(Ordering::Relaxed), 3);
}

#[test]
fn un_fil_refuse_se_dit() {
    let mut b = Banc::new(|_| Ok(String::new()));
    b.bord.sans_fil.store(true, Ordering::Relaxed);
    b.cliquer(BoutonSignaler::Continuer);
    assert_eq!(b.avis(), Some(&Avis::Echec(String::new())));
    let mut b = Banc::au_rapport("Un rapport");
    b.bord.sans_fil.store(true, Ordering::Relaxed);
    b.cliquer(BoutonSignaler::Copier);
    assert_eq!(b.avis(), Some(&Avis::CopieRefusee));
    b.cliquer(BoutonSignaler::Enregistrer);
    assert_eq!(b.avis(), Some(&Avis::EnregistrementRefuse));
}

/// Un rapport aussi long que le journal commun le permet (200 lignes de 2 000 caractères) se
/// montre en entier.
#[test]
fn un_long_rapport_se_montre() {
    let long = format!("{}\n", "un mot ".repeat(285)).repeat(200);
    let attendu = long.clone();
    let mut b = Banc::new(move |_| Ok(long.clone()));
    b.cliquer(BoutonSignaler::Continuer);
    b.finir();
    assert_eq!(b.contenu.etat.rapport, attendu);
}

// ---------------------------------------------------------------------------------------
// Le clavier

#[test]
fn entree_ecrit_une_ligne_et_tab_mene_aux_boutons() {
    let mut b = Banc::new(|_| Ok("Un rapport".into()));
    b.ecrire("Une ligne");
    b.touche(Key::Enter, Modifiers::default());
    b.ecrire("une autre");
    assert_eq!(b.contenu.etat.description, "Une ligne\nune autre");
    assert_eq!(b.travaux(), 0);
    // Tab sort du champ, sans y écrire ; Entrée valide alors « Continuer ».
    b.touche(Key::Tab, Modifiers::default());
    b.touche(Key::Enter, Modifiers::default());
    assert_eq!(b.contenu.etat.description, "Une ligne\nune autre");
    assert_eq!(b.travaux(), 1);
    b.finir();
    // Sur le second écran, la même touche encore enfoncée ne fait rien : aucun bouton n'a le
    // clavier.
    b.touche(Key::Enter, Modifiers::default());
    assert_eq!(b.travaux(), 0);
    // Tab : le texte, Copier, Enregistrer.
    b.touche(Key::Tab, Modifiers::default());
    b.touche(Key::Tab, Modifiers::default());
    b.touche(Key::Enter, Modifiers::default());
    b.finir();
    assert_eq!(b.copies(), ["Un rapport"]);
    b.touche(Key::Tab, Modifiers::default());
    b.touche(Key::Enter, Modifiers::default());
    assert_eq!(b.contenu.etat.suivi.attente(), Some(Attente::Enregistrement));
}

#[test]
fn echap_quitte_d_abord_le_texte_du_rapport() {
    let mut b = Banc::au_rapport("Un rapport");
    b.tout_choisir();
    b.touche(Key::Escape, Modifiers::default());
    assert!(!b.fermee, "le texte seul est quitté");
    b.touche(Key::Escape, Modifiers::default());
    assert!(b.fermee);
}

/// L'historique d'annulation d'egui garderait le texte une fois la fenêtre fermée : Ctrl+Z, à
/// l'ouverture suivante, le rendrait.
#[test]
fn rien_ne_reste_a_la_fermeture() {
    let mut b = Banc::new(|_| Ok(String::new()));
    for mot in ["Une ", "phrase ", "privée"] {
        b.ecrire(mot);
        b.images(20);
    }
    b.contenu.fermee(None);
    let bord = b.bord.clone();
    b.contenu = ContenuSignaler::new(&FRANCAIS, "Exemple", Arc::new(Ok), bord);
    b.images = 0;
    b.images(3);
    for _ in 0..10 {
        b.touche(Key::Z, CTRL);
        assert_eq!(b.contenu.etat.description, "");
    }
}

// ---------------------------------------------------------------------------------------
// Copier

#[test]
fn le_bouton_copie_le_rapport_de_l_ecran() {
    let mut b = Banc::au_rapport("ligne un\nligne deux");
    b.tout_choisir();
    b.ecrire("ligne retouchée");
    b.cliquer(BoutonSignaler::Copier);
    assert_eq!(b.copies(), Vec::<String>::new(), "jamais sur le fil des fenêtres");
    b.finir();
    assert_eq!(b.copies(), ["ligne retouchée"]);
    assert_eq!(b.avis(), Some(&Avis::Copie));
    // Le texte change : « Copié » ne vaut plus.
    b.tout_choisir();
    b.ecrire("autre chose");
    assert_eq!(b.avis(), None);
    b.bord.copie_refusee.store(true, Ordering::Relaxed);
    b.cliquer(BoutonSignaler::Copier);
    b.finir();
    assert_eq!(b.avis(), Some(&Avis::CopieRefusee));
}

/// Ctrl+C et Ctrl+X ne passent jamais par la copie d'egui, qui n'a pas les marques.
#[test]
fn ctrl_c_ne_passe_jamais_par_egui() {
    let mut b = Banc::au_rapport("un morceau du rapport");
    b.tout_choisir();
    let commandes = b.image(vec![Event::Copy]);
    assert_eq!(copies_d_egui(&commandes), 0);
    b.finir();
    assert_eq!(b.copies(), ["un morceau du rapport"]);
    assert_eq!(b.avis(), Some(&Avis::Copie));
    let commandes = b.image(vec![Event::Cut]);
    assert_eq!(copies_d_egui(&commandes), 0);
    b.finir();
    assert_eq!(b.copies().len(), 2);
    assert_eq!(b.contenu.etat.rapport, "", "coupé");
    // Rien de choisi : rien à copier.
    let commandes = b.image(vec![Event::Copy]);
    assert_eq!(copies_d_egui(&commandes), 0);
    assert_eq!(b.travaux(), 0);

    // Le premier écran aussi.
    let mut b = Banc::new(Ok);
    b.ecrire("ma description");
    b.tout_choisir();
    let commandes = b.image(vec![Event::Copy]);
    assert_eq!(copies_d_egui(&commandes), 0);
    b.finir();
    assert_eq!(b.copies(), ["ma description"]);
}

/// Ctrl+X refusé par Windows : le morceau coupé revient, sauf si le texte a changé depuis.
#[test]
fn un_morceau_coupe_n_est_jamais_perdu() {
    let mut b = Banc::au_rapport("un morceau");
    b.bord.copie_refusee.store(true, Ordering::Relaxed);
    b.tout_choisir();
    b.image(vec![Event::Cut]);
    assert_eq!(b.contenu.etat.rapport, "");
    b.finir();
    assert_eq!(b.contenu.etat.rapport, "un morceau");
    assert_eq!(b.avis(), Some(&Avis::CopieRefusee));

    b.tout_choisir();
    b.image(vec![Event::Cut]);
    b.ecrire("la suite");
    b.finir();
    assert_eq!(b.contenu.etat.rapport, "la suite");
}

/// Deux copies coup sur coup : la dernière gagne toujours.
#[test]
fn la_derniere_copie_gagne() {
    let mut b = Banc::au_rapport("premier");
    b.cliquer(BoutonSignaler::Copier);
    for suite in ["deuxième", "troisième"] {
        b.tout_choisir();
        b.ecrire(suite);
        b.cliquer(BoutonSignaler::Copier);
    }
    assert_eq!(b.travaux(), 1);
    b.finir();
    b.finir();
    assert_eq!(b.copies(), ["premier", "troisième"]);
}

// ---------------------------------------------------------------------------------------
// Enregistrer

/// Un dossier d'essai à soi, dans la copie de travail (jamais le dossier temporaire du PC).
struct DossierDEssai(PathBuf);

impl DossierDEssai {
    fn new(nom: &str) -> DossierDEssai {
        let d = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".local")
            .join("essais")
            .join(format!("{nom}-{}", std::process::id()));
        ignorer(std::fs::remove_dir_all(&d), "le dossier n'existe pas encore");
        std::fs::create_dir_all(&d).expect("dossier d'essai");
        DossierDEssai(d)
    }
}

impl Drop for DossierDEssai {
    fn drop(&mut self) {
        ignorer(
            std::fs::remove_dir_all(&self.0),
            "un reste de dossier ne gêne pas l'essai",
        );
    }
}

#[test]
fn le_fichier_enregistre_octet_par_octet() {
    let dossier = DossierDEssai::new("signaler-fichier");
    let fichier = dossier.0.join("Signalement Exemple.txt");
    let mut b = Banc::au_rapport("Été\nC:\\Users\\exemple\r\nfin");
    *b.bord.destination.lock().unwrap() = Destination::Fichier(fichier.clone());
    b.cliquer(BoutonSignaler::Enregistrer);
    assert!(!fichier.exists(), "jamais sur le fil des fenêtres");
    b.finir();
    assert_eq!(b.avis(), Some(&Avis::Enregistre));
    assert_eq!(*b.bord.noms.lock().unwrap(), ["Signalement Exemple.txt"]);
    let mut attendu = vec![0xEF, 0xBB, 0xBF, 0xC3, 0x89, b't', 0xC3, 0xA9, b'\r', b'\n'];
    attendu.extend_from_slice(b"C:\\Users\\exemple\r\nfin");
    assert_eq!(std::fs::read(&fichier).expect("fichier"), attendu);
    // Retouché, enregistré de nouveau par-dessus : tel qu'à l'écran.
    b.tout_choisir();
    b.ecrire("court");
    assert_eq!(b.avis(), None);
    b.cliquer(BoutonSignaler::Enregistrer);
    b.finir();
    assert_eq!(std::fs::read(&fichier).expect("fichier"), b"\xEF\xBB\xBFcourt");
}

#[test]
fn un_refus_se_dit_et_annuler_ne_dit_rien() {
    let dossier = DossierDEssai::new("signaler-refus");
    let mut b = Banc::au_rapport("Un rapport");
    b.cliquer(BoutonSignaler::Enregistrer);
    // Pendant que la boîte est ouverte, pas de seconde boîte.
    b.cliquer(BoutonSignaler::Enregistrer);
    assert_eq!(b.travaux(), 1);
    b.finir();
    assert_eq!(b.avis(), None, "annuler ne dit rien");
    // Un dossier qui n'existe pas, puis un dossier à la place du fichier.
    for ou in [dossier.0.join("absent").join("r.txt"), dossier.0.clone()] {
        *b.bord.destination.lock().unwrap() = Destination::Fichier(ou);
        b.cliquer(BoutonSignaler::Enregistrer);
        b.finir();
        assert_eq!(b.avis(), Some(&Avis::EnregistrementRefuse));
    }
    // La boîte elle-même n'a pas pu s'ouvrir.
    b.contenu.etat.suivi.avis = None;
    *b.bord.destination.lock().unwrap() = Destination::Refusee;
    b.cliquer(BoutonSignaler::Enregistrer);
    b.finir();
    assert_eq!(b.avis(), Some(&Avis::EnregistrementRefuse));
}

// ---------------------------------------------------------------------------------------
// Une seule fenêtre

#[test]
fn une_seule_fenetre_a_la_fois() {
    let autres = AutresFenetres::default();
    let reglages = essai_reglages::Inventes::default();
    assert!(ouvrir(&autres, &reglages, Ok));
    assert!(!ouvrir(&autres, &reglages, Ok), "elle passe devant");
    assert_eq!(autres.cles(), [CLE]);
}

mod essai_reglages {
    use crate::{Communs, Identite, Reglages, Valeur};

    /// Un logiciel inventé.
    pub struct Inventes(Identite);

    impl Default for Inventes {
        fn default() -> Self {
            Inventes(Identite {
                nom: "Exemple".into(),
                version: "1.0.0".into(),
                licence: "MIT".into(),
                description: "Un logiciel inventé.".into(),
                icone: |taille, _| vec![0; (taille * taille * 4) as usize],
                logo: None,
            })
        }
    }

    impl Reglages for Inventes {
        fn identite(&self) -> &Identite {
            &self.0
        }

        fn action(&self, _cle: &str) {}

        fn rechercher_mise_a_jour(&self) {}

        fn communs(&self) -> Communs {
            Communs::default()
        }

        fn changer(&self, _cle: &str, _valeur: Valeur) {}
    }
}
