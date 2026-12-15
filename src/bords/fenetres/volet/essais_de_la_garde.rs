//! Les essais du volet : pendant la garde des premiers instants, aucun geste sur une brique ne
//! compte, d'où qu'il vienne (la souris, ou un autre programme par le pont des lecteurs d'écran).

use std::sync::Mutex;

use egui::accesskit::{Action, ActionRequest, NodeId, TreeId};
use egui::{Event, PointerButton, Pos2, pos2, vec2};

use crate::alerte::Alerte;
use crate::bords::systeme::polices::polices_ou_vides;
use crate::briques::{Brique, Case};
use crate::dessin::alerte;
use crate::dessin::surface::dessiner_gardee;
use crate::theme::{ChoixWindows, Palette, Surface};
use crate::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur};

/// Un logiciel inventé : un interrupteur et des segments au milieu, un interrupteur et un choix à
/// confirmer au pied. Il note ce qu'on lui change.
struct Essai {
    identite: Identite,
    changes: Mutex<Vec<String>>,
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, cle: &str, _: Valeur) {
        self.changes.lock().expect("verrou").push(cle.into());
    }
}

fn interrupteur(cle: &str, texte: &str) -> Brique {
    Brique::Interrupteur {
        cle: cle.into(),
        glyphe: None,
        texte: texte.into(),
        actif: false,
    }
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Exemple".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn briques(&self) -> Vec<Brique> {
        vec![
            interrupteur("milieu", "Au milieu"),
            Brique::Segments {
                cle: "segments".into(),
                options: vec![("a".into(), "Un".into()), ("b".into(), "Deux".into())],
                choisie: "a".into(),
            },
        ]
    }
    fn briques_du_pied(&self) -> Vec<Brique> {
        vec![
            interrupteur("pied", "Au pied"),
            Brique::ChoixIllustre {
                cle: "bureau".into(),
                texte: "Bureau".into(),
                sous_ligne: None,
                illustration: vec![Case::default()],
                raccourci: None,
                actif: false,
                etiquette_active: None,
                ton_sous_ligne: None,
                confirmer: Some(Alerte {
                    titre: "Un écran restera noir".into(),
                    phrase: "Vérifie ses branchements.".into(),
                    confirmer: "Afficher quand même".into(),
                    annuler: "Annuler".into(),
                }),
            },
        ]
    }
    fn quitter(&self) {}
    fn noter(&self, _: String) {}
}

/// Le volet sans fenêtre : ses contrôles à la dernière image (leur nom, leur numéro, leur milieu).
struct Volet {
    ctx: egui::Context,
    l: Essai,
    permis: bool,
    temps: f64,
    controles: Vec<(String, NodeId, Pos2)>,
}

impl Volet {
    fn new(permis: bool) -> Volet {
        let ctx = egui::Context::default();
        ctx.set_fonts(polices_ou_vides());
        ctx.enable_accesskit();
        let identite = Identite {
            nom: "Exemple".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Essai.".into(),
            icone: |t, _| vec![255; (t * t * 4) as usize],
            logo: None,
        };
        let l = Essai {
            identite,
            changes: Mutex::default(),
        };
        let mut v = Volet {
            ctx,
            l,
            permis,
            temps: 0.0,
            controles: Vec::new(),
        };
        (0..3).for_each(|_| v.image(vec![]));
        v
    }

    fn image(&mut self, events: Vec<Event>) {
        self.temps += 0.1;
        let entree = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(360.0, 700.0))),
            events,
            time: Some(self.temps),
            ..Default::default()
        };
        let p = Palette::de(&ChoixWindows::default());
        let (l, permis) = (&self.l, self.permis);
        let mut sortie = self.ctx.run_ui(entree, |ui| {
            dessiner_gardee(ui, &p, Surface::Volet, l, None, permis);
        });
        sortie.textures_delta.clear();
        let arbre = sortie.platform_output.accesskit_update.expect("un arbre");
        self.controles = arbre
            .nodes
            .iter()
            .filter_map(|(id, n)| {
                let b = n.bounds()?;
                let milieu = pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
                Some((n.label()?.to_string(), *id, milieu))
            })
            .collect();
    }

    fn trouve(&self, nom: &str) -> (NodeId, Pos2) {
        let c = self.controles.iter().find(|c| c.0 == nom);
        let (_, id, milieu) = c.unwrap_or_else(|| panic!("« {nom} » n'est pas là : {:?}", self.controles));
        (*id, *milieu)
    }

    /// Un clic de souris, puis un clic demandé par un autre programme.
    fn deux_clics(&mut self, nom: &str) {
        let (target_node, pos) = self.trouve(nom);
        let bouton = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.image(vec![Event::PointerMoved(pos)]);
        self.image(vec![bouton(true)]);
        self.image(vec![bouton(false)]);
        self.image(vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]);
    }

    fn changes(&self) -> Vec<String> {
        std::mem::take(&mut *self.l.changes.lock().expect("verrou"))
    }
}

/// La garde pas encore levée : aucun réglage ne change, aucune alerte ne s'ouvre, au milieu
/// comme au pied. Levée : chaque clic compte.
#[test]
fn la_garde_retient_aussi_les_reglages() {
    let mut v = Volet::new(false);
    for nom in ["Au milieu", "Deux", "Au pied", "Bureau"] {
        v.deux_clics(nom);
        assert_eq!(v.changes(), [""; 0], "{nom}");
        assert!(alerte::montree(&v.ctx).is_none(), "{nom}");
    }
    let mut v = Volet::new(true);
    for (nom, cle) in [("Au milieu", "milieu"), ("Deux", "segments"), ("Au pied", "pied")] {
        v.deux_clics(nom);
        assert_eq!(v.changes(), [cle; 2], "{nom}");
    }
    v.deux_clics("Bureau");
    assert!(alerte::montree(&v.ctx).is_some());
}
