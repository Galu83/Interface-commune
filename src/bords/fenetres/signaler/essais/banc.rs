//! Le banc des essais de « Signaler un problème » : la fenêtre entière, dessinée sans fenêtre, et
//! son faux bord (sans fil, sans presse-papiers, sans boîte de Windows).

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use egui::{Event, Key, Modifiers, OutputCommand, Pos2, Rect, Vec2};
use ic_coeur::gestes::signaler::Avis;

use super::super::sortie::{Bord, Destination, Travail, ecrire};
use super::super::{ContenuSignaler, TAILLE};
use crate::autres_fenetres::{Cadre, Contenu};
use crate::dessin::signaler::essais::{CTRL, clic, contexte, dans_le_champ, entree, touche};
use crate::dessin::signaler::{BoutonSignaler, Ecran};
use crate::textes::FRANCAIS;
use crate::theme::Palette;

/// Un bord qui garde les travaux (l'essai les fait quand il veut) et note ce qu'on lui demande.
pub(super) struct FauxBord {
    pub(super) travaux: Mutex<Vec<Travail>>,
    pub(super) sans_fil: AtomicBool,
    pub(super) copie_refusee: AtomicBool,
    pub(super) copies: Mutex<Vec<String>>,
    pub(super) destination: Mutex<Destination>,
    pub(super) noms: Mutex<Vec<String>>,
    pub(super) redessins: AtomicU32,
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
pub(super) struct Banc {
    ctx: egui::Context,
    palette: Palette,
    pub(super) contenu: ContenuSignaler,
    pub(super) bord: Arc<FauxBord>,
    pub(super) images: u32,
    /// Les images de toute la vie du banc, pour l'heure inventée (elle ne recule jamais).
    heure: u32,
    pub(super) fermee: bool,
}

impl Banc {
    pub(super) fn new(preparer: impl Fn(String) -> Result<String, String> + Send + Sync + 'static) -> Banc {
        let (ctx, palette) = contexte();
        let bord = Arc::new(FauxBord::default());
        let contenu = ContenuSignaler::new(&FRANCAIS, "Exemple", Arc::new(preparer), bord.clone());
        let mut banc = Banc {
            ctx,
            palette,
            contenu,
            bord,
            images: 0,
            heure: 0,
            fermee: false,
        };
        banc.images(4);
        banc
    }

    /// Une image avec ces événements ; rend ce qu'egui allait demander à Windows.
    pub(super) fn image(&mut self, events: Vec<Event>) -> Vec<OutputCommand> {
        self.images += 1;
        self.heure += 1;
        let entree = entree(Vec2::from(TAILLE), self.heure, events);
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

    pub(super) fn images(&mut self, combien: u32) {
        for _ in 0..combien {
            self.image(vec![]);
        }
    }

    pub(super) fn ecrire(&mut self, texte: &str) {
        self.image(vec![Event::Text(texte.into())]);
    }

    pub(super) fn touche(&mut self, key: Key, modifiers: Modifiers) {
        for e in touche(key, modifiers) {
            self.image(vec![e]);
        }
    }

    fn cliquer_a(&mut self, pos: Pos2) {
        for e in clic(pos) {
            self.image(vec![e]);
        }
    }

    fn place(&self, bouton: BoutonSignaler) -> Rect {
        let etat = &self.contenu.etat;
        let trouve = etat.boutons_dessines.iter().find(|(b, _)| *b == bouton);
        trouve.map(|(_, r)| *r).expect("bouton dessiné")
    }

    pub(super) fn cliquer(&mut self, bouton: BoutonSignaler) {
        self.cliquer_a(self.place(bouton).center());
    }

    /// Fait les travaux lancés, dans l'ordre, puis deux images.
    pub(super) fn finir(&mut self) {
        let travaux = std::mem::take(&mut *self.bord.travaux.lock().unwrap());
        for t in travaux {
            t();
        }
        self.images(2);
    }

    pub(super) fn travaux(&self) -> usize {
        self.bord.travaux.lock().unwrap().len()
    }

    pub(super) fn copies(&self) -> Vec<String> {
        self.bord.copies.lock().unwrap().clone()
    }

    pub(super) fn avis(&self) -> Option<&Avis> {
        self.contenu.etat.suivi.avis.as_ref()
    }

    /// Jusqu'au second écran.
    pub(super) fn au_rapport(rapport: &'static str) -> Banc {
        let mut b = Banc::new(move |_| Ok(rapport.into()));
        b.cliquer(BoutonSignaler::Continuer);
        b.finir();
        assert_eq!(b.contenu.etat.ecran(), Ecran::Rapport);
        b
    }

    /// Le clavier dans le champ, tout le texte choisi.
    pub(super) fn tout_choisir(&mut self) {
        self.cliquer_a(dans_le_champ(&self.contenu.etat));
        self.touche(Key::A, CTRL);
    }
}
