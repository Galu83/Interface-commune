//! Le copier-coller, avec un presse-papiers imité : jamais le vrai.

use std::time::Duration;

use egui::{Modifiers, RawInput, TextEdit};

use super::*;

/// Un presse-papiers imité : ce qu'il rend, après quelle attente, et ce qu'on y a copié.
#[derive(Default)]
struct Imite {
    contenu: Option<String>,
    attente: Duration,
    copies: Arc<Mutex<Vec<String>>>,
    lectures: Arc<Mutex<u32>>,
    notes: Arc<Mutex<Vec<String>>>,
}

impl Acces for Imite {
    fn lire(&self) -> Option<String> {
        *self.lectures.lock().expect("lectures") += 1;
        std::thread::sleep(self.attente);
        self.contenu.clone()
    }

    fn ecrire(&self, texte: &str) -> bool {
        self.copies.lock().expect("copies").push(texte.into());
        true
    }

    fn noter(&self, ligne: &str) {
        self.notes.lock().expect("notes").push(ligne.into());
    }
}

/// Une fenêtre à deux champs, dont le second est un mot de passe.
struct Banc {
    ctx: Context,
    textes: [String; 2],
    copies: Arc<Mutex<Vec<String>>>,
    lectures: Arc<Mutex<u32>>,
    notes: Arc<Mutex<Vec<String>>>,
    /// Le plus long des dessins.
    pire: Duration,
}

impl Banc {
    fn new(imite: Imite) -> Banc {
        let ctx = Context::default();
        let (copies, lectures) = (imite.copies.clone(), imite.lectures.clone());
        let notes = imite.notes.clone();
        ctx.add_plugin(Greffon::new(Box::new(imite)));
        let mut banc = Banc {
            ctx,
            textes: Default::default(),
            copies,
            lectures,
            notes,
            pire: Duration::ZERO,
        };
        banc.image(vec![]);
        banc.choisir(0);
        banc.pire = Duration::ZERO;
        banc
    }

    fn avec(contenu: &str, attente_ms: u64) -> Banc {
        Banc::new(Imite {
            contenu: Some(contenu.into()),
            attente: Duration::from_millis(attente_ms),
            ..Default::default()
        })
    }

    fn id(champ: usize) -> Id {
        Id::unique(("essai du copier-coller", champ))
    }

    fn choisir(&mut self, champ: usize) {
        self.ctx.memory_mut(|m| m.request_focus(Banc::id(champ)));
        self.image(vec![]);
    }

    fn image_de(&mut self, vue: ViewportId, events: Vec<Event>) {
        let entree = RawInput {
            viewport_id: vue,
            viewports: std::iter::once((vue, Default::default())).collect(),
            events,
            focused: true,
            ..Default::default()
        };
        let debut = Instant::now();
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            for (n, texte) in self.textes.iter_mut().enumerate() {
                ui.add(TextEdit::singleline(texte).id(Banc::id(n)).password(n == 1));
            }
        });
        self.pire = self.pire.max(debut.elapsed());
        sortie.textures_delta.clear();
    }

    fn image(&mut self, events: Vec<Event>) {
        self.image_de(ViewportId::ROOT, events);
    }

    /// Dessine jusqu'à ce que cela soit vrai. La borne ne compte qu'en cas d'échec : un essai
    /// qui passe n'attend que l'événement, si lent que soit le PC.
    fn attendre(&mut self, vrai: impl Fn(&Banc) -> bool) -> bool {
        const BORNE: Duration = Duration::from_secs(30);
        let debut = Instant::now();
        while debut.elapsed() < BORNE {
            self.image(vec![]);
            if vrai(self) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// Le dernier collage demandé est revenu, ou abandonné : le greffon n'attend plus rien.
    fn rien_n_attend(&self) -> bool {
        self.ctx.with_plugin(|g: &mut Greffon| g.attente.is_none()) == Some(true)
    }

    /// Dessine encore un peu, pour laisser venir ce qui ne doit pas venir.
    fn laisser(&mut self, ms: u64) {
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_millis(ms) {
            self.image(vec![]);
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn touche(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

const CTRL: Modifiers = Modifiers {
    alt: false,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};
const MAJ: Modifiers = Modifiers::SHIFT;

fn coller() -> Vec<Event> {
    vec![touche(Key::V, CTRL)]
}

#[test]
fn les_raccourcis_d_egui_sous_windows() {
    let cas = [
        (Key::X, CTRL, Some(GestePressePapiers::Couper)),
        (Key::C, CTRL, Some(GestePressePapiers::Copier)),
        (Key::V, CTRL, Some(GestePressePapiers::Coller)),
        (Key::Delete, MAJ, Some(GestePressePapiers::Couper)),
        (Key::Insert, CTRL, Some(GestePressePapiers::Copier)),
        (Key::Insert, MAJ, Some(GestePressePapiers::Coller)),
        (Key::Cut, Modifiers::NONE, Some(GestePressePapiers::Couper)),
        (Key::Copy, Modifiers::NONE, Some(GestePressePapiers::Copier)),
        (Key::Paste, Modifiers::NONE, Some(GestePressePapiers::Coller)),
        (Key::V, Modifiers::NONE, None),
        (Key::V, CTRL | MAJ, None),
        (Key::V, CTRL | Modifiers::ALT, None),
        (Key::Delete, Modifiers::NONE, None),
        (Key::Insert, Modifiers::NONE, None),
    ];
    for (key, modifiers, attendu) in cas {
        assert_eq!(geste(&touche(key, modifiers)), attendu, "{key:?} {modifiers:?}");
    }
    let mut lachee = touche(Key::V, CTRL);
    if let Event::Key { pressed, .. } = &mut lachee {
        *pressed = false;
    }
    assert_eq!(geste(&lachee), None);
}

#[test]
fn le_texte_se_colle_dans_le_champ() {
    let mut b = Banc::avec("collé", 0);
    b.image(vec![Event::Text("a".into())]);
    b.image(coller());
    assert!(b.attendre(|b| b.textes[0] == "acollé"), "{:?}", b.textes);
    assert!(b.notes.lock().expect("notes").is_empty());
}

/// Un programme qui met longtemps à répondre ne fige rien, et rien ne se colle après coup : le
/// journal le dit, une fois, sans le texte.
#[test]
fn un_programme_lent_ne_fige_rien() {
    let mut b = Banc::avec("tard", 2_200);
    b.image(coller());
    b.laisser(2_050);
    // Le suivant est refusé, tant que le premier n'est pas revenu.
    b.image(coller());
    b.laisser(350);
    assert_eq!(b.textes[0], "");
    assert_eq!(
        *b.notes.lock().expect("notes"),
        ["coller : le presse-papiers de Windows a trop tardé, rien n'est collé"]
    );
    assert!(b.pire < Duration::from_millis(500), "{:?}", b.pire);
    // Le suivant part quand même.
    b.image(coller());
    b.laisser(50);
    assert_eq!(*b.lectures.lock().expect("lectures"), 2);
}

#[test]
fn une_lecture_a_la_fois() {
    let mut b = Banc::avec("un", 200);
    for _ in 0..5 {
        b.image(coller());
    }
    assert!(b.attendre(|b| b.textes[0] == "un"), "{:?}", b.textes);
    b.laisser(300);
    assert_eq!(b.textes[0], "un");
    assert_eq!(*b.lectures.lock().expect("lectures"), 1);
}

#[test]
fn le_champ_a_change_rien_n_est_colle() {
    let mut b = Banc::avec("égaré", 150);
    b.image(coller());
    b.choisir(1);
    b.laisser(300);
    assert_eq!(b.textes, ["", ""]);
}

#[test]
fn une_autre_fenetre_ne_prend_pas_le_texte() {
    let mut b = Banc::avec("à moi", 50);
    b.image(coller());
    std::thread::sleep(Duration::from_millis(150));
    let autre = ViewportId::from_hash_of("une autre fenêtre");
    b.image_de(autre, vec![]);
    assert_eq!(b.textes, ["", ""]);
    assert!(b.attendre(|b| b.textes[0] == "à moi"), "{:?}", b.textes);
}

#[test]
fn sans_champ_rien_n_est_lu() {
    let mut b = Banc::avec("rien", 0);
    b.ctx.memory_mut(|m| m.surrender_focus(Banc::id(0)));
    b.image(coller());
    b.laisser(50);
    assert_eq!(*b.lectures.lock().expect("lectures"), 0);
}

#[test]
fn une_image_ne_colle_rien_et_le_suivant_part() {
    let mut b = Banc::new(Imite::default());
    for n in 1..=2 {
        b.image(coller());
        // La réponse vide (une image) est revenue : rien n'attend plus, le suivant peut partir.
        assert!(b.attendre(Banc::rien_n_attend), "collage n° {n} jamais revenu");
        assert_eq!(*b.lectures.lock().expect("lectures"), n);
    }
    assert_eq!(b.textes[0], "");
}

#[test]
fn couper_puis_copier() {
    let mut b = Banc::new(Imite::default());
    b.textes[0] = "secret de polichinelle".into();
    b.image(vec![touche(Key::A, CTRL), touche(Key::C, CTRL)]);
    b.image(vec![touche(Key::Delete, MAJ)]);
    assert!(b.attendre(|b| b.copies.lock().expect("copies").len() == 2));
    assert_eq!(b.textes[0], "");
    let copies = b.copies.lock().expect("copies").clone();
    assert_eq!(copies, ["secret de polichinelle"; 2]);
}

#[test]
fn un_mot_de_passe_ne_se_copie_pas() {
    let mut b = Banc::new(Imite::default());
    b.textes[1] = "exemple".into();
    b.choisir(1);
    for evenement in [
        touche(Key::C, CTRL),
        touche(Key::Insert, CTRL),
        touche(Key::X, CTRL),
        touche(Key::Delete, MAJ),
    ] {
        b.image(vec![touche(Key::A, CTRL), evenement]);
    }
    b.laisser(60);
    assert!(b.copies.lock().expect("copies").is_empty());
}

/// C-137 : avec le copier-coller branché, « Signaler un problème » garde ses copies pour elle ; rien
/// ne part par la copie ordinaire, que l'historique de Windows retiendrait.
#[test]
fn signaler_ne_passe_jamais_par_la_copie_ordinaire() {
    use crate::dessin::signaler::essais::{clic, contexte, dans_le_champ};
    use crate::signaler::{EtatSignaler, GesteSignaler as Demande, dessiner};

    let (ctx, palette) = contexte();
    let imite = Imite::default();
    let copies = imite.copies.clone();
    ctx.add_plugin(Greffon::new(Box::new(imite)));
    let mut etat = EtatSignaler::default();
    etat.rapport_pret("Un rapport");
    let mut demandes = Vec::new();
    let mut image = |etat: &mut EtatSignaler, events: Vec<Event>| {
        let entree = RawInput {
            events,
            focused: true,
            ..Default::default()
        };
        let mut sortie = ctx.run_ui(entree, |ui| {
            demandes.extend(dessiner(ui, &palette, &crate::textes::FRANCAIS, etat));
        });
        sortie.textures_delta.clear();
    };
    image(&mut etat, vec![]);
    image(&mut etat, vec![]);
    for evenement in clic(dans_le_champ(&etat)) {
        image(&mut etat, vec![evenement]);
    }
    for raccourci in [touche(Key::C, CTRL), touche(Key::Delete, MAJ)] {
        image(&mut etat, vec![touche(Key::A, CTRL), raccourci]);
    }
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(demandes, vec![Demande::Copier("Un rapport".into()); 2]);
    assert!(copies.lock().expect("copies").is_empty());
}

/// Fermer le logiciel pendant une lecture qui traîne ne l'attend pas.
#[test]
fn fermer_n_attend_pas() {
    let mut b = Banc::avec("tard", 1_500);
    b.image(coller());
    std::thread::sleep(Duration::from_millis(50));
    let debut = Instant::now();
    drop(b);
    assert!(debut.elapsed() < Duration::from_millis(500));
}
