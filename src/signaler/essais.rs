//! Les essais de la fenêtre « Signaler un problème » : sans fenêtre, sans fil, sans jamais toucher
//! au vrai presse-papiers ni à une boîte de Windows (tout passe par des imitations).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use egui::{Event, Key, Modifiers, OutputCommand, Pos2, Rect, Vec2};

use super::page::Avis;
use super::sortie::{Format, MARQUES, PressePapiers};
use super::*;
use crate::apparence::Apparence;
use crate::textes::{ANGLAIS, FRANCAIS};
use crate::theme::Palette;

// ---------------------------------------------------------------------------------------
// Les imitations

/// Un bord qui garde les travaux (l'essai les fait quand il veut) et note ce qu'on lui demande.
struct FauxBord {
    travaux: Mutex<Vec<Travail>>,
    sans_fil: AtomicBool,
    copie_refusee: AtomicBool,
    copies: Mutex<Vec<String>>,
    destination: Mutex<Destination>,
    noms: Mutex<Vec<String>>,
    redessins: AtomicU32,
}

impl Default for FauxBord {
    fn default() -> Self {
        FauxBord {
            travaux: Mutex::default(),
            sans_fil: AtomicBool::new(false),
            copie_refusee: AtomicBool::new(false),
            copies: Mutex::default(),
            destination: Mutex::new(Destination::Annulee),
            noms: Mutex::default(),
            redessins: AtomicU32::new(0),
        }
    }
}

impl Bord for FauxBord {
    fn lancer(&self, _nom: &str, travail: Travail) -> bool {
        if self.sans_fil.load(Ordering::Relaxed) {
            return false;
        }
        self.travaux.lock().unwrap().push(travail);
        true
    }

    fn copier(&self, texte: &str) -> bool {
        if self.copie_refusee.load(Ordering::Relaxed) {
            return false;
        }
        self.copies.lock().unwrap().push(texte.into());
        true
    }

    fn destination(&self, _proprietaire: Option<isize>, nom: &str, _genre: &str) -> Destination {
        self.noms.lock().unwrap().push(nom.into());
        self.destination.lock().unwrap().clone()
    }

    fn ecrire(&self, fichier: &Path, octets: &[u8]) -> bool {
        // Le vrai, dans le dossier d'essai que donne `destination`.
        ecrire(fichier, octets)
    }

    fn redessiner(&self) {
        self.redessins.fetch_add(1, Ordering::Relaxed);
    }
}

/// La fenêtre, dessinée sans fenêtre.
struct Banc {
    ctx: egui::Context,
    palette: Palette,
    contenu: ContenuSignaler,
    bord: Arc<FauxBord>,
    taille: Vec2,
    images: u32,
    /// L'heure inventée (secondes) : elle avance d'un dixième par image.
    heure: f64,
    fermee: bool,
}

impl Banc {
    fn new(preparer: impl Fn(String) -> Result<String, String> + Send + Sync + 'static) -> Banc {
        Banc::avec(&FRANCAIS, egui::Vec2::from(TAILLE), preparer)
    }

    fn avec(
        textes: &Textes,
        taille: Vec2,
        preparer: impl Fn(String) -> Result<String, String> + Send + Sync + 'static,
    ) -> Banc {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::polices::polices_ou_vides());
        let apparence = Apparence::de(Default::default(), Some(false));
        apparence.appliquer(&ctx);
        let bord = Arc::new(FauxBord::default());
        let contenu = ContenuSignaler::new(textes, "Exemple", Arc::new(preparer), bord.clone());
        let mut banc = Banc {
            ctx,
            palette: apparence.palette.clone(),
            contenu,
            bord,
            taille,
            images: 0,
            heure: 0.0,
            fermee: false,
        };
        banc.images(4);
        banc
    }

    /// Une image avec ces événements ; rend ce qu'egui allait demander à Windows.
    fn image(&mut self, events: Vec<Event>) -> Vec<OutputCommand> {
        self.images += 1;
        self.heure += 0.1;
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.taille)),
            events,
            time: Some(self.heure),
            ..Default::default()
        };
        let (contenu, palette, images) = (&mut self.contenu, &self.palette, self.images);
        let mut fermee = false;
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            let mut cadre = Cadre::new(palette, None, images, true);
            contenu.dessiner(ui, &mut cadre);
            fermee |= cadre.fermeture_demandee();
        });
        self.fermee |= fermee;
        sortie.textures_delta.clear();
        sortie.platform_output.commands
    }

    fn images(&mut self, combien: u32) {
        for _ in 0..combien {
            self.image(vec![]);
        }
    }

    fn ecrire(&mut self, texte: &str) {
        self.image(vec![Event::Text(texte.into())]);
    }

    fn touche(&mut self, key: Key, modifiers: Modifiers) {
        let evenement = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.image(vec![evenement(true)]);
        self.image(vec![evenement(false)]);
    }

    fn cliquer_a(&mut self, pos: Pos2) {
        let bouton = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        };
        self.image(vec![Event::PointerMoved(pos)]);
        self.image(vec![bouton(true)]);
        self.image(vec![bouton(false)]);
    }

    fn place(&self, bouton: BoutonSignaler) -> Rect {
        let etat = &self.contenu.etat;
        let trouve = etat.boutons_dessines.iter().find(|(b, _)| *b == bouton);
        trouve.map(|(_, r)| *r).expect("bouton dessiné")
    }

    fn cliquer(&mut self, bouton: BoutonSignaler) {
        self.cliquer_a(self.place(bouton).center());
    }

    /// Fait les travaux lancés, dans l'ordre, puis deux images.
    fn finir(&mut self) {
        let travaux = std::mem::take(&mut *self.bord.travaux.lock().unwrap());
        for t in travaux {
            t();
        }
        self.images(2);
    }

    fn travaux(&self) -> usize {
        self.bord.travaux.lock().unwrap().len()
    }

    fn copies(&self) -> Vec<String> {
        self.bord.copies.lock().unwrap().clone()
    }

    fn avis(&self) -> Option<&Avis> {
        self.contenu.etat.avis.as_ref()
    }

    /// Jusqu'au second écran.
    fn au_rapport(rapport: &'static str) -> Banc {
        let mut b = Banc::new(move |_| Ok(rapport.into()));
        b.cliquer(BoutonSignaler::Continuer);
        b.finir();
        assert_eq!(b.contenu.etat.ecran(), Ecran::Rapport);
        b
    }

    /// Le clavier dans le champ, tout le texte choisi.
    fn tout_choisir(&mut self) {
        self.cliquer_a(self.contenu.etat.champ_dessine.left_top() + egui::vec2(40.0, 18.0));
        self.touche(Key::A, CTRL);
    }
}

const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};

fn copies_d_egui(commandes: &[OutputCommand]) -> usize {
    commandes
        .iter()
        .filter(|c| matches!(c, OutputCommand::CopyText(_)))
        .count()
}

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

#[test]
fn quatre_mille_caracteres_au_plus() {
    let mut b = Banc::new(Ok);
    b.image(vec![Event::Paste("é".repeat(DESCRIPTION_MAX + 500))]);
    b.ecrire("encore");
    assert_eq!(b.contenu.etat.description.chars().count(), DESCRIPTION_MAX);
    // Le rapport, lui, n'a pas de limite.
    let mut b = Banc::au_rapport("Un rapport");
    b.tout_choisir();
    b.image(vec![Event::Paste("é".repeat(DESCRIPTION_MAX + 500))]);
    assert!(b.contenu.etat.rapport.chars().count() > DESCRIPTION_MAX);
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
    assert_eq!(b.contenu.etat.attente, Some(Attente::Enregistrement));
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

/// Ce qui était déjà demandé à egui avant elle (une autre fenêtre dessinée dans la même image) n'est
/// pas touché.
#[test]
fn les_autres_demandes_d_egui_restent() {
    let mut b = Banc::au_rapport("Un rapport");
    b.tout_choisir();
    let mut sortie = b.ctx.run_ui(
        egui::RawInput {
            events: vec![Event::Copy],
            ..Default::default()
        },
        |ui| {
            ui.ctx().copy_text("une autre fenêtre".into());
            dessiner(ui, &b.palette, &FRANCAIS, &mut b.contenu.etat);
        },
    );
    sortie.textures_delta.clear();
    let gardees: Vec<_> = sortie.platform_output.commands.iter().collect();
    assert!(
        gardees
            .iter()
            .any(|c| matches!(c, OutputCommand::CopyText(t) if t == "une autre fenêtre")),
        "{gardees:?}"
    );
    assert!(
        !gardees
            .iter()
            .any(|c| matches!(c, OutputCommand::CopyText(t) if t == "Un rapport")),
        "{gardees:?}"
    );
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
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("dossier d'essai");
        DossierDEssai(d)
    }
}

impl Drop for DossierDEssai {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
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
    b.contenu.etat.avis = None;
    *b.bord.destination.lock().unwrap() = Destination::Refusee;
    b.cliquer(BoutonSignaler::Enregistrer);
    b.finir();
    assert_eq!(b.avis(), Some(&Avis::EnregistrementRefuse));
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

// ---------------------------------------------------------------------------------------
// La place de chaque chose

/// À la taille d'ouverture, à la plus petite, et dans la fenêtre d'un texte agrandi une fois et
/// demie ou deux fois : aucun bouton ne dépasse ni n'en couvre un autre, le champ garde sa place,
/// et tout s'atteint (en défilant dans les plus petites).
#[test]
fn rien_n_est_coupe_quand_le_texte_est_agrandi() {
    let taille = egui::Vec2::from(TAILLE);
    for textes in [&FRANCAIS, &ANGLAIS] {
        for (taille, defile) in [
            (taille, false),
            (egui::Vec2::from(TAILLE_MIN), false),
            (taille / 1.5, true),
            (taille / 2.0, true),
        ] {
            let echoue = Arc::new(AtomicBool::new(true));
            let echec = echoue.clone();
            let mut b = Banc::avec(textes, taille, move |_| {
                if echec.load(Ordering::Relaxed) {
                    Err("Une raison inventée, un peu longue, qui passe à la ligne.".into())
                } else {
                    Ok("Un rapport".into())
                }
            });
            verifier_la_place(&mut b, defile);
            b.contenu.preparer();
            b.finir();
            b.images(2);
            verifier_la_place(&mut b, defile);
            echoue.store(false, Ordering::Relaxed);
            b.contenu.preparer();
            b.finir();
            b.contenu.etat.avis = Some(Avis::EnregistrementRefuse);
            b.images(3);
            assert_eq!(b.contenu.etat.ecran(), Ecran::Rapport);
            verifier_la_place(&mut b, defile);
        }
    }
}

fn verifier_la_place(b: &mut Banc, defile: bool) {
    let fenetre = Rect::from_min_size(Pos2::ZERO, b.taille);
    if defile {
        // Tout en bas de la page, la souris dans la marge (le champ défile pour lui seul).
        b.image(vec![Event::PointerMoved(egui::pos2(4.0, 4.0))]);
        for _ in 0..20 {
            b.image(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -200.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::default(),
            }]);
        }
    }
    let etat = &b.contenu.etat;
    let quoi = format!("{:?}, {:?}", b.taille, etat.ecran());
    assert!(etat.champ_dessine.height() >= 90.0, "{quoi}");
    assert!(
        etat.champ_dessine.left() >= 0.0 && etat.champ_dessine.right() <= fenetre.right(),
        "{quoi}"
    );
    for (rang, (bouton, place)) in etat.boutons_dessines.iter().enumerate() {
        assert!(fenetre.contains_rect(*place), "{quoi} : {bouton:?} {place:?}");
        assert!(!place.intersects(etat.champ_dessine), "{quoi} : {bouton:?}");
        for (autre, a) in &etat.boutons_dessines[rang + 1..] {
            assert!(!place.intersects(*a), "{quoi} : {bouton:?} et {autre:?}");
        }
    }
    if defile {
        b.image(vec![Event::PointerGone]);
    }
}

/// Les boutons sont à droite, dans l'ordre de Tab, et ne bougent plus d'une image à l'autre.
#[test]
fn les_boutons_sont_a_droite_et_ne_bougent_pas() {
    let mut b = Banc::au_rapport("Un rapport");
    b.images(2);
    let avant = b.contenu.etat.boutons_dessines.clone();
    let droite = avant.last().expect("boutons").1.right();
    assert!((droite - (TAILLE[0] - 24.0)).abs() < 1.5, "{droite}");
    assert!(avant.windows(2).all(|d| d[0].1.right() < d[1].1.left()));
    b.images(3);
    assert_eq!(avant, b.contenu.etat.boutons_dessines);
    // Un avis vient, puis s'en va : ils restent sous la souris.
    for avis in [Some(Avis::Copie), Some(Avis::EnregistrementRefuse), None] {
        b.contenu.etat.avis = avis;
        b.images(3);
        assert_eq!(avant, b.contenu.etat.boutons_dessines);
    }
}

// ---------------------------------------------------------------------------------------
// Une seule fenêtre

#[test]
fn une_seule_fenetre_a_la_fois() {
    let autres = AutresFenetres::default();
    let reglages = essai_reglages::Inventes;
    assert!(ouvrir(&autres, &reglages, Ok));
    assert!(!ouvrir(&autres, &reglages, Ok), "elle passe devant");
    assert_eq!(autres.cles(), [CLE]);
}

mod essai_reglages {
    use crate::{Communs, Identite, Reglages, Valeur};

    /// Un logiciel inventé.
    pub struct Inventes;

    // ÉTAT GLOBAL : jamais modifiée ; `LazyLock` parce que ses textes ne se construisent pas à la
    // compilation et que `identite` en rend une référence.
    static IDENTITE: std::sync::LazyLock<Identite> = std::sync::LazyLock::new(|| Identite {
        nom: "Exemple".into(),
        version: "1.0.0".into(),
        licence: "MIT".into(),
        description: "Un logiciel inventé.".into(),
        icone: |taille, _| vec![0; (taille * taille * 4) as usize],
        logo: None,
    });

    impl Reglages for Inventes {
        fn identite(&self) -> &Identite {
            &IDENTITE
        }

        fn action(&self, _cle: &str) {}

        fn rechercher_mise_a_jour(&self) {}

        fn communs(&self) -> Communs {
            Communs::default()
        }

        fn changer(&self, _cle: &str, _valeur: Valeur) {}
    }
}
