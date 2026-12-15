//! Un petit logiciel d'exemple : l'icône près de l'horloge, le volet, le petit menu et les
//! Paramètres de l'interface commune, avec des données inventées. Compilé par les
//! vérifications, jamais lancé par les tests (il ouvre une icône et des fenêtres).
//!
//! `cargo run --example demo` (Windows) ; `--parametres <page>` ouvre les Paramètres.
//!
//! L'exemple a une fenêtre principale (`Logiciel::fenetre_principale`) : le double-clic sur
//! l'icône l'ouvre, le petit menu commence par « Ouvrir Exemple » en gras, et relancer
//! l'exemple déjà ouvert l'ouvre aussi. Elle montre la roue dentée des Paramètres en haut à
//! droite (Ctrl+virgule) et un interrupteur avec « Activé » ou « Désactivé » écrit à gauche.
//!
//! Dans le volet, l'interrupteur « Mode essai » est allumé au départ : il montre l'accent.
//!
//! Le PC inventé ne voit pas ses écrans : le volet a un bandeau, et le choix « Bureau »
//! demande une confirmation (l'alerte du volet) ; « Revoir l'alerte » dans le petit menu
//! rouvre le volet sur elle (`Poste::ouvrir_volet`).
//!
//! « Signaler un problème » dans le petit menu ouvre la fenêtre commune : le rapport (inventé) met
//! une seconde à venir ; une description qui contient « échec » le fait échouer.
//!
//! « Fenêtre simple » s'ouvre loin de la souris (`Ouverture::loin_de`).
//!
//! `--compteurs <fichier>` ajoute au fichier, toutes les 5 s, une ligne de compteurs : images du
//! volet, réveils de sa logique, fenêtres gardées, mémoire privée, objets USER et GDI, poignées ;
//! les notes de la bibliothèque et de la sonde y vont aussi (`note : …`).
//! Pour les vérifications à la main (`docs/A-LA-MAIN.md`) ; lire ces compteurs ne réveille
//! aucune fenêtre. Chaque action faite y est notée aussi (`note : action <clé>`).
//!
//! Le petit menu ne montre que deux actions propres (« Dire bonjour », « Ouvrir une fenêtre ») :
//! les autres se demandent par un second lancement, `demo --action <clé>` (`lecture`, `alerte`,
//! `signaler`, `simple`…), comme le fait le banc d'essai (`examples/banc/`).

#![windows_subsystem = "windows"]

mod demo {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use interface_commune::apparence::couleur;
    use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture};
    use interface_commune::bandeau::Bandeau;
    use interface_commune::briques::{Alerte, Brique, Case, EtatCase};
    use interface_commune::horloge::{Horloge, Poste, Reveil, instance_unique_avec};
    use interface_commune::parametres::Contexte;
    use interface_commune::textes;
    use interface_commune::theme::couverture;
    use interface_commune::toutes_faites::{self, Bouton, Champ, Lecture, ReponseLecture, Simple, Ton};
    use interface_commune::{
        Communs, Etat, EtatMiseAJour, FenetrePrincipale, GenreEtat, Identite, Logiciel, Page, Reglages,
        Valeur, dessin, menu, parametres, signaler, systeme,
    };

    /// L'icône de l'exemple : un carré arrondi, de la couleur du texte de la barre des tâches.
    fn icone(taille: u32, barre_sombre: bool) -> Vec<u8> {
        let t = taille.clamp(16, 256) as usize;
        let c: u8 = if barre_sombre { 255 } else { 0x1A };
        let s = t as f32 / 32.0;
        let mut px = vec![0u8; t * t * 4];
        for y in 0..t {
            for x in 0..t {
                let a = couverture(x, y, s, |fx, fy| {
                    (6.0..26.0).contains(&fx) && (6.0..26.0).contains(&fy)
                });
                let i = (y * t + x) * 4;
                if let Some(point) = px.get_mut(i..i + 4) {
                    point.copy_from_slice(&[c, c, c, a]);
                }
            }
        }
        px
    }

    /// Une autre fenêtre : un mot et un bouton qui la ferme.
    struct Bonjour;

    impl Contenu for Bonjour {
        fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            let p = cadre.palette;
            let mut fermer = false;
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(couleur(p.fond)).inner_margin(16))
                .show(ui, |ui| {
                    ui.label("Une autre fenêtre, dans la même boucle.");
                    fermer = dessin::bouton(ui, p, None, "Fermer", dessin::Genre::Accent).clicked();
                });
            if fermer {
                cadre.fermer();
            }
        }
    }

    /// La fenêtre principale : la roue dentée en haut à droite (ou Ctrl+virgule) ouvre les
    /// Paramètres ; un interrupteur écrit « Activé » ou « Désactivé » à sa gauche.
    struct Principale {
        poste: Poste,
        actif: bool,
    }

    impl Contenu for Principale {
        fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            let p = cadre.palette;
            let t = &textes::FRANCAIS;
            let mut parametres = false;
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(couleur(p.fond)).inner_margin(16))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("La fenêtre principale de l'exemple.");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            parametres = dessin::roue_parametres(ui, p, t);
                        });
                    });
                    dessin::interrupteur_ecrit(ui, p, t, &mut self.actif);
                });
            if parametres {
                self.poste.ouvrir_parametres(None);
            }
        }
    }

    struct Exemple {
        identite: Identite,
        rapide: AtomicBool,
        demarrage: AtomicBool,
        poste: Mutex<Option<Poste>>,
        /// La place des Paramètres, retenue le temps du lancement (essai de la réouverture
        /// sur un autre écran).
        place: Mutex<Option<interface_commune::place::Place>>,
        /// Le fichier de `--compteurs`, qui reçoit aussi les notes.
        compteurs: Option<std::path::PathBuf>,
    }

    impl Logiciel for Exemple {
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
                Brique::Interrupteur {
                    cle: "essai".into(),
                    glyphe: Some('\u{E7F4}'),
                    texte: "Mode essai".into(),
                    actif: self.rapide.load(Ordering::Relaxed),
                },
                Brique::Choix {
                    cle: "bonjour".into(),
                    glyphe: None,
                    texte: "Dire bonjour".into(),
                    coche: false,
                    raccourci: Some("Ctrl+Alt+B".into()),
                },
                Brique::ChoixIllustre {
                    cle: "bureau".into(),
                    texte: "Bureau".into(),
                    sous_ligne: Some("Écran 2 : pas vu par le Portable".into()),
                    illustration: vec![
                        Case::default(),
                        Case {
                            etat: EtatCase::PasVue,
                            ..Default::default()
                        },
                    ],
                    raccourci: None,
                    actif: false,
                    etiquette_active: None,
                    ton_sous_ligne: Some(Ton::Attention),
                    confirmer: Some(Alerte {
                        titre: "Écran 2 restera noir".into(),
                        phrase:
                            "Le Portable ne le voit pas. Vérifie qu'il est bien branché à lui, puis réessaie."
                                .into(),
                        confirmer: "Afficher quand même".into(),
                        annuler: "Annuler".into(),
                    }),
                },
            ]
        }

        fn bandeau(&self) -> Option<Bandeau> {
            Some(Bandeau {
                ton: Ton::Attention,
                titre: "Le Portable ne voit pas Écran 2".into(),
                phrase: "Vérifie qu'il est bien branché au Portable.".into(),
            })
        }

        fn actions_menu(&self) -> Vec<menu::Action> {
            vec![
                menu::Action::new("bonjour", '\u{E8BD}', "Dire bonjour"),
                menu::Action::new("fenetre", '\u{E737}', "Ouvrir une fenêtre"),
                menu::Action::new("simple", '\u{E8A5}', "Fenêtre simple"),
                menu::Action::new("lecture", '\u{E8D6}', "Fenêtre de lecture"),
                menu::Action::new("alerte", '\u{E7BA}', "Revoir l'alerte"),
                menu::Action::new("signaler", '\u{E7BA}', self.textes().signaler_titre),
            ]
        }

        fn fenetre_principale(&self) -> Option<FenetrePrincipale> {
            Some(FenetrePrincipale::default())
        }

        fn ouvrir_fenetre_principale(&self) {
            let Ok(p) = self.poste.lock() else { return };
            let Some(p) = p.as_ref() else { return };
            let principale = Principale {
                poste: p.clone(),
                actif: false,
            };
            p.fenetres().ouvrir(
                "principale",
                Ouverture::new("Exemple", [420.0, 200.0]),
                principale,
            );
        }

        fn quitter(&self) {
            if let Ok(p) = self.poste.lock()
                && let Some(p) = p.as_ref()
            {
                p.quitter();
            }
        }

        fn noter(&self, ligne: String) {
            if let Some(fichier) = &self.compteurs {
                ajouter(fichier, &format!("note : {ligne}"));
            }
        }
    }

    impl Reglages for Exemple {
        fn identite(&self) -> &Identite {
            &self.identite
        }

        fn place_parametres(&self) -> Option<interface_commune::place::Place> {
            self.place.lock().ok().and_then(|p| *p)
        }

        fn retenir_place(&self, place: interface_commune::place::Place) {
            if let Ok(mut p) = self.place.lock() {
                *p = Some(place);
            }
        }

        fn action(&self, cle: &str) {
            self.noter(format!("action {cle}"));
            let Ok(p) = self.poste.lock() else { return };
            let Some(p) = p.as_ref() else { return };
            match cle {
                "bonjour" => p.notifier("Bonjour !", false, None),
                "bureau" => p.notifier("Bureau affiché quand même.", false, None),
                "alerte" => p.ouvrir_volet(Some("bureau")),
                // Une autre fenêtre, dans la boucle de la bibliothèque.
                "fenetre" => {
                    p.fenetres()
                        .ouvrir("bonjour", Ouverture::new("Bonjour", [360.0, 160.0]), Bonjour);
                }
                "signaler" => {
                    signaler::ouvrir(&p.fenetres(), self, rapport);
                }
                // Les fenêtres toutes faites.
                "simple" => {
                    let simple = Simple {
                        titre: "Garder comme action".into(),
                        sous_titre: "Un exemple de fenêtre simple.".into(),
                        statut: "Prêt.".into(),
                        ton: Ton::Bon,
                        barre: Some(0.6),
                        champ: Some(Champ {
                            cle: "nom".into(),
                            libelle: "Nom".into(),
                            valeur: "Mon action".into(),
                        }),
                        boutons: vec![
                            Bouton::new("annuler", "Annuler"),
                            Bouton::new("garder", "Garder").accent(),
                        ],
                        ..Default::default()
                    };
                    let _ = toutes_faites::ouvrir_simple(
                        &p.fenetres(),
                        "simple",
                        Ouverture::new("Exemple", [0.0, 0.0]).loin_de(systeme::position_souris()),
                        self.textes(),
                        simple,
                        |_| {},
                    );
                }
                "lecture" => {
                    let texte = "Un texte inventé, lu à voix haute.\nCliquer sur un mot le surligne.";
                    let mut l = Lecture::de(texte);
                    l.mot = Some(0);
                    let poignee: Arc<Mutex<Option<toutes_faites::FenetreLecture>>> = Arc::default();
                    let p2 = poignee.clone();
                    let ouverte = toutes_faites::ouvrir_lecture(
                        &p.fenetres(),
                        "lecture",
                        Ouverture::new("Lecture", [520.0, 360.0]),
                        l,
                        None,
                        move |r| {
                            if let ReponseLecture::Mot(m) = r
                                && let Ok(g) = p2.lock()
                                && let Some(f) = g.as_ref()
                            {
                                f.changer(|l| l.mot = Some(m));
                            }
                        },
                    );
                    if let Ok(mut g) = poignee.lock() {
                        *g = ouverte;
                    }
                }
                _ => {}
            }
        }

        fn rechercher_mise_a_jour(&self) {}

        fn pages(&self) -> Vec<Page> {
            vec![Page::new("exemple", "Exemple", '\u{E8BD}')]
        }

        fn dessiner_page(&self, _cle: &str, ui: &mut egui::Ui, page: &mut Contexte) {
            dessin::carte_info(
                ui,
                page.palette,
                '\u{E946}',
                "Une page propre",
                "Rien à régler ici.",
            );
        }

        fn communs(&self) -> Communs {
            Communs {
                demarrage: Some(self.demarrage.load(Ordering::Relaxed)),
                mise_a_jour: EtatMiseAJour::AJour,
                dossier_installateurs: "Installateurs".into(),
                ..Default::default()
            }
        }

        fn changer(&self, cle: &str, valeur: Valeur) {
            match (cle, valeur) {
                (interface_commune::cles::DEMARRAGE, Valeur::Booleen(b)) => {
                    self.demarrage.store(b, Ordering::Relaxed)
                }
                ("essai", Valeur::Booleen(b)) => self.rapide.store(b, Ordering::Relaxed),
                _ => {}
            }
        }
    }

    /// Le rapport inventé de « Signaler un problème », après une seconde.
    fn rapport(description: String) -> Result<String, String> {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if description.contains("échec") {
            return Err("C'est ce que demande l'exemple.".into());
        }
        Ok(format!(
            "Exemple 1.0.0\nWindows 11\n\nCe qui s'est passé :\n{description}\n\n\
             Les dernières lignes du journal :\n{}",
            "+00:00:01 [info] essai : une ligne inventée.\n".repeat(40)
        ))
    }

    /// `--compteurs` : une ligne toutes les 5 s, ajoutée au fichier, depuis un fil à part (il ne
    /// lit que des compteurs et un verrou : aucune fenêtre n'est réveillée pour lui).
    fn compter(fichier: std::path::PathBuf, poste: Poste) {
        let pour_la_sonde = fichier.clone();
        interface_commune::sonde::brancher_le_journal(move |ligne| {
            ajouter(&pour_la_sonde, &format!("note : {ligne}"));
        });
        let depart = std::time::Instant::now();
        std::thread::spawn(move || {
            loop {
                let r = systeme::ressources();
                let ligne = format!(
                    "+{:>5} s images={} reveils={} gardees={} memoire_privee={} Ko user={} gdi={} poignees={}",
                    depart.elapsed().as_secs(),
                    interface_commune::volet::images_dessinees(),
                    interface_commune::volet::reveils_de_la_logique(),
                    poste.fenetres().gardees(),
                    r.memoire_privee / 1024,
                    r.objets_user,
                    r.objets_gdi,
                    r.poignees,
                );
                if !ajouter(&fichier, &ligne) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
        });
    }

    /// Ajoute une ligne au fichier de `--compteurs` ; dit si elle est écrite.
    /// Ajoute une ligne, d'un seul envoi : en deux, la ligne d'un autre fil s'y collerait, et le
    /// banc perdrait l'une ou l'autre.
    fn ajouter(fichier: &std::path::Path, ligne: &str) -> bool {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(fichier)
            .and_then(|mut f| f.write_all(format!("{ligne}\n").as_bytes()))
            .is_ok()
    }

    pub fn principal() {
        let args: Vec<String> = std::env::args().collect();
        // Un second lancement transmet ses arguments (`--parametres a_propos`) à l'instance en
        // cours, qui ouvre la page ; sans argument, il ouvre la fenêtre principale.
        let reveil = match args.get(1..) {
            Some(a) if !a.is_empty() => Reveil::Arguments(a.to_vec()),
            _ => Reveil::Parametres,
        };
        let Ok(_verrou) = instance_unique_avec("Exemple-interface-commune", &reveil) else {
            return;
        };
        let horloge = Horloge::new("Exemple-interface-commune").sans_fantome();
        let compteurs = args
            .iter()
            .position(|a| a == "--compteurs")
            .and_then(|i| args.get(i + 1))
            .map(std::path::PathBuf::from);
        if let Some(fichier) = &compteurs {
            compter(fichier.clone(), horloge.poste());
        }
        let pour_les_arguments = horloge.poste();
        let exemple = std::sync::Arc::new(Exemple {
            identite: Identite {
                nom: "Exemple".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                licence: "MIT".into(),
                description: "Un exemple de l'interface commune.".into(),
                icone,
                logo: None,
            },
            // Allumé : le volet montre l'accent de Windows (C-127).
            rapide: AtomicBool::new(true),
            demarrage: AtomicBool::new(false),
            poste: Mutex::new(Some(horloge.poste())),
            place: Mutex::new(None),
            compteurs,
        });
        let pour_les_actions = exemple.clone();
        let horloge = horloge.recevoir_arguments(move |recus| {
            // `--action <clé>` : une action de l'exemple, comme si elle était choisie.
            let action = recus
                .iter()
                .position(|a| a == "--action")
                .and_then(|i| recus.get(i + 1));
            if let Some(cle) = action {
                pour_les_actions.action(cle);
                return;
            }
            let mut tout = vec![String::new()];
            tout.extend(recus);
            if let Some(page) = parametres::modele::page_demandee(&tout) {
                pour_les_arguments.ouvrir_parametres(page.as_deref());
            }
        });
        drop(horloge.lancer(exemple, parametres::modele::page_demandee(&args)));
    }
}

fn main() {
    demo::principal();
}
