//! Le délai d'un bouton sensible, là où il se contournait (audit de suivi n° 13) : une demande de
//! focus sans effet, un contrôle qui devient sensible sous le focus, une fenêtre qui revient avec
//! une touche tenue, une question qui donnait son focus à son « oui ».

use super::*;

/// Une touche relâchée.
fn relachee(key: Key) -> Vec<Event> {
    appui(key).into_iter().skip(1).collect()
}

/// Un texte, un bouton ordinaire, puis « Sensible » ; `clics` compte les siens.
fn texte_et_boutons(clics: &Cell<u32>) -> Fenetre<'_> {
    Fenetre::new(move |ui, p| {
        ui.label("Un simple texte");
        dessin::bouton(ui, p, None, "Ordinaire", Genre::Normal);
        let r = dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Sensible", Genre::Normal));
        clics.set(clics.get() + u32::from(r.clicked()));
    })
}

/// Une demande de focus qu'egui écarte ne referme pas le délai : vers un numéro inconnu, vers un
/// texte (qui ne prend pas le focus), vers un bouton mais avec une donnée jointe. Dans la même image
/// que la vraie demande, avant ou après elle, ou à l'image d'après.
#[test]
fn une_demande_sans_effet_ne_referme_pas_le_delai() {
    for touche in [Key::Enter, Key::Space] {
        for (sorte, quand) in (0..3).flat_map(|s| (0..3).map(move |q| (s, q))) {
            let clics = Cell::new(0);
            let mut f = texte_et_boutons(&clics);
            let sans_effet = match sorte {
                0 => demande(NodeId(7), Action::Focus, None),
                1 => {
                    let texte = f
                        .noeuds
                        .iter()
                        .find(|(_, n)| n.value() == Some("Un simple texte"));
                    demande(texte.expect("le texte").0, Action::Focus, None)
                }
                _ => {
                    let donnee = Some(ActionData::Value("rien".into()));
                    demande(f.trouve("Ordinaire").0, Action::Focus, donnee)
                }
            };
            let sensible = f.trouve("Sensible").0;
            let pose = demande(sensible, Action::Focus, None);
            match quand {
                0 => f.image(vec![pose, sans_effet]),
                1 => f.image(vec![sans_effet, pose]),
                _ => {
                    f.image(vec![pose]);
                    f.image(vec![sans_effet]);
                }
            }
            let cas = format!("{touche:?}, sorte {sorte}, ordre {quand}");
            if quand == 0 && sorte < 2 {
                // egui ne regarde que la dernière demande sans donnée : le focus n'est pas posé.
                assert_ne!(f.focus, Some(sensible), "{cas}");
                continue;
            }
            assert_eq!(f.focus, Some(sensible), "{cas} : le focus est sur « Sensible »");
            f.image(appui(touche));
            (0..10).for_each(|_| f.image(enfoncee(touche)));
            assert_eq!(clics.get(), 0, "{cas}");
            f.image(relachee(touche));
            f.image(appui(touche));
            assert_eq!(clics.get(), 1, "{cas} : un nouvel appui compte");
        }
    }
}

/// Deux vraies demandes dans la même image : egui suit la dernière, le délai aussi.
#[test]
fn deux_demandes_ensemble_la_derniere_compte() {
    for ordre in [["Avant", "Sensible"], ["Sensible", "Avant"]] {
        let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
        let mut f = trois_boutons(&clics, &montre);
        let demandes = ordre.map(|nom| demande(f.trouve(nom).0, Action::Focus, None));
        f.image(demandes.to_vec());
        f.image(appui(Key::Enter));
        let attendus = [u32::from(ordre[1] == "Avant"), 0, 0];
        assert_eq!(clics.each_ref().map(Cell::get), attendus, "{ordre:?}");
    }
}

/// Parti par Tab, puis revenu : le focus est à l'utilisateur, même quelques images plus tard.
#[test]
fn revenu_par_tab_rien_n_attend() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    focus_d_un_programme(&mut f, Vec::new());
    f.image(appui(Key::Tab));
    f.image(appui_avec(Key::Tab, Modifiers::SHIFT));
    f.image(Vec::new());
    assert_eq!(f.focus, Some(f.trouve("Sensible").0));
    f.image(appui(Key::Enter));
    assert_eq!(clics[1].get(), 1, "0,4 s après la demande");
}

/// Un focus posé dans chaque fenêtre : chacune garde son délai.
#[test]
fn deux_fenetres_gardent_chacune_leur_delai() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    for laquelle in [autre_fenetre(), ViewportId::ROOT] {
        f.laquelle = laquelle;
        f.calme();
    }
    for laquelle in [ViewportId::ROOT, autre_fenetre()] {
        f.laquelle = laquelle;
        f.image(Vec::new());
        focus_d_un_programme(&mut f, Vec::new());
    }
    for laquelle in [ViewportId::ROOT, autre_fenetre()] {
        f.laquelle = laquelle;
        f.image(appui(Key::Enter));
    }
    assert_eq!(clics[1].get(), 0);
}

/// Tenue, une touche ne clique qu'une fois un bouton sensible, même si le focus est à l'utilisateur.
#[test]
fn une_touche_tenue_ne_clique_qu_une_fois() {
    for touche in [Key::Enter, Key::Space] {
        let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
        let mut f = trois_boutons(&clics, &montre);
        f.image(appui(Key::Tab));
        f.image(appui(Key::Tab));
        assert_eq!(f.focus, Some(f.trouve("Sensible").0));
        (0..20).for_each(|_| f.image(enfoncee(touche)));
        assert_eq!(clics[1].get(), 1, "{touche:?}");
    }
}

/// Tab et Entrée arrivés dans la même image (un ordinateur chargé) : le bouton atteint est cliqué.
#[test]
fn tab_et_entree_dans_la_meme_image() {
    let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
    let mut f = trois_boutons(&clics, &montre);
    f.image(appui(Key::Tab));
    f.image([appui(Key::Tab), appui(Key::Enter)].concat());
    assert_eq!(clics.each_ref().map(Cell::get), [0, 1, 0]);
}

/// Un contrôle à numéro fixe, qui devient sensible quand `garde` passe à vrai ; `clics` compte les
/// siens une fois sensible.
fn devient_sensible<'a>(garde: &'a Cell<bool>, clics: &'a Cell<u32>) -> Fenetre<'a> {
    Fenetre::new(move |ui, _| {
        let fixe = |ui: &mut Ui| {
            let place = egui::Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(80.0, 30.0));
            let r = ui.interact(place, egui::Id::unique("fixe"), egui::Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Fixe"));
            r.clicked()
        };
        if garde.get() {
            let clic = dessin::sensible(ui, fixe);
            clics.set(clics.get() + u32::from(clic));
        } else {
            fixe(ui);
        }
    })
}

/// Le délai part quand le contrôle devient sensible, pas quand le focus y a été posé : longtemps
/// après, dans l'image même, et pour le tout premier bouton sensible de la fenêtre.
#[test]
fn le_delai_part_quand_le_controle_devient_sensible() {
    for attente in [0, 1, 20] {
        for touche in [Key::Enter, Key::Space] {
            let (garde, clics) = (Cell::new(false), Cell::new(0));
            let mut f = devient_sensible(&garde, &clics);
            f.image(vec![demande(f.trouve("Fixe").0, Action::Focus, None)]);
            (0..attente).for_each(|_| f.image(Vec::new()));
            garde.set(true);
            (0..4).for_each(|_| f.image(appui(touche)));
            (0..10).for_each(|_| f.image(enfoncee(touche)));
            assert_eq!(clics.get(), 0, "{touche:?}, {attente} images");
            f.image(relachee(touche));
            f.image(appui(touche));
            assert_eq!(clics.get(), 1, "{touche:?} après le délai");
        }
    }
}

/// Une fenêtre du logiciel, sans l'apparence commune : le délai ne s'y branche qu'au premier bouton
/// sensible. On n'a rien vu avant : le contrôle qui a déjà le focus attend quand même.
#[test]
fn sans_rien_brancher_le_premier_bouton_sensible_attend() {
    let (garde, clics) = (Cell::new(false), Cell::new(0));
    let mut f = devient_sensible(&garde, &clics);
    f.ctx = egui::Context::default();
    f.ctx.enable_accesskit();
    f.calme();
    f.image(appui(Key::Tab));
    f.calme();
    assert_eq!(f.focus, Some(f.trouve("Fixe").0));
    garde.set(true);
    f.image(appui(Key::Enter));
    assert_eq!(clics.get(), 0, "l'image où il le devient");
    f.calme();
    f.image(appui(Key::Enter));
    assert_eq!(clics.get(), 1, "après le délai");
}

/// Redevenu ordinaire, puis sensible de nouveau, sous le même focus : un délai neuf à chaque fois.
#[test]
fn le_delai_repart_chaque_fois_que_le_controle_devient_sensible() {
    let (garde, clics) = (Cell::new(true), Cell::new(0));
    let mut f = devient_sensible(&garde, &clics);
    f.image(appui(Key::Tab));
    f.calme();
    for tour in 0..2 {
        garde.set(false);
        f.calme();
        garde.set(true);
        f.image(appui(Key::Enter));
        assert_eq!(clics.get(), tour, "il vient de redevenir sensible");
        f.calme();
        f.image(appui(Key::Enter));
        assert_eq!(clics.get(), tour + 1, "après le délai");
    }
}

/// Le délai est branché dès la création de la fenêtre, pas au premier bouton sensible : une touche
/// tenue au retour de la fenêtre n'active pas le bouton qui paraît ensuite et prend le focus.
#[test]
fn le_retour_compte_avant_le_premier_bouton_sensible() {
    for delai in [0, 1, 6] {
        let (montre, vise, clics) = (Cell::new(false), Cell::new(false), Cell::new(0));
        let mut f = Fenetre::new(|ui, p| {
            if montre.get() {
                let r = dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Sensible", Genre::Normal));
                if vise.get() {
                    r.request_focus();
                }
                clics.set(clics.get() + u32::from(r.clicked()));
            }
        });
        f.image(vec![Event::WindowFocused(true)]);
        montre.set(true);
        f.image(Vec::new());
        vise.set(true);
        f.image(Vec::new());
        (0..delai).for_each(|_| f.image(Vec::new()));
        f.image(appui(Key::Enter));
        assert_eq!(clics.get(), u32::from(delai == 6), "{delai} images de plus");
    }
}

/// Le focus arrive par Tab **pendant** le dessin du bouton sensible, avec une touche trop tôt : elle
/// était pour lui, le reste de la fenêtre ne la reçoit pas. Sans ce focus, il la reçoit.
#[test]
fn la_touche_refusee_ne_va_pas_au_reste_de_la_fenetre() {
    for par_tab in [true, false] {
        let recues = Cell::new(0);
        let mut f = Fenetre::new(|ui, p| {
            dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Sensible", Genre::Normal));
            let recue = ui.input(|i| i.key_pressed(Key::Enter));
            recues.set(recues.get() + u32::from(recue));
        });
        f.image(vec![Event::WindowFocused(true)]);
        let tab = if par_tab { appui(Key::Tab) } else { Vec::new() };
        f.image([tab, appui(Key::Enter)].concat());
        assert_eq!(recues.get(), u32::from(!par_tab), "par Tab : {par_tab}");
    }
}

/// Le contrôle ordinaire qui a le focus est déjà dessiné : il ne peut plus devenir sensible dans
/// cette image. Un contenu sensible qui lit lui-même Entrée la reçoit donc.
#[test]
fn rien_n_est_retenu_pour_un_controle_deja_dessine() {
    let recues = Cell::new(0);
    let mut f = Fenetre::new(|ui, p| {
        dessin::bouton(ui, p, None, "Ordinaire", Genre::Normal);
        let recue = dessin::sensible(ui, |ui| ui.input(|i| i.key_pressed(Key::Enter)));
        recues.set(recues.get() + u32::from(recue));
    });
    f.image(appui(Key::Tab));
    f.calme();
    assert_eq!(f.focus, Some(f.trouve("Ordinaire").0));
    f.image(appui(Key::Enter));
    assert_eq!(recues.get(), 1);
}

/// Un bouton sensible dessiné à la place d'un bouton ordinaire a son propre numéro : il ne prend ni
/// son focus, ni l'appui destiné à l'autre.
#[test]
fn un_bouton_sensible_ne_prend_pas_le_focus_de_celui_qu_il_remplace() {
    let (garde, clics) = (Cell::new(false), Cell::new(0));
    let mut f = Fenetre::new(|ui, p| {
        let dessiner = |ui: &mut Ui| dessin::bouton(ui, p, None, "Bouton", Genre::Normal);
        if garde.get() {
            let r = dessin::sensible(ui, dessiner);
            clics.set(clics.get() + u32::from(r.clicked()));
        } else {
            dessiner(ui);
        }
    });
    let ordinaire = f.trouve("Bouton").0;
    f.image(vec![demande(ordinaire, Action::Focus, None)]);
    f.calme();
    garde.set(true);
    f.image(appui(Key::Enter));
    assert_ne!(f.trouve("Bouton").0, ordinaire);
    f.calme();
    f.image(appui(Key::Enter));
    assert_eq!(clics.get(), 0, "le focus est resté à l'ancien, qui n'est plus là");
}

/// La fenêtre revient au premier plan avec une touche déjà tenue : egui prend sa répétition pour un
/// appui neuf, pas nous. Que le focus soit à un programme ou à l'utilisateur.
#[test]
fn une_touche_tenue_depuis_une_autre_fenetre_ne_clique_pas() {
    for touche in [Key::Enter, Key::Space] {
        for par_un_programme in [true, false] {
            let (clics, montre) = ([const { Cell::new(0) }; 3], Cell::new(true));
            let mut f = trois_boutons(&clics, &montre);
            if par_un_programme {
                f.image(vec![Event::WindowFocused(false)]);
                focus_d_un_programme(&mut f, Vec::new());
            } else {
                f.image(appui(Key::Tab));
                f.image(appui(Key::Tab));
                f.image(vec![Event::WindowFocused(false)]);
            }
            assert_eq!(f.focus, Some(f.trouve("Sensible").0));
            f.calme();
            f.image([vec![Event::WindowFocused(true)], enfoncee(touche)].concat());
            (0..20).for_each(|_| f.image(enfoncee(touche)));
            assert_eq!(clics[1].get(), 0, "{touche:?}, programme : {par_un_programme}");
            f.image(relachee(touche));
            f.image(appui(touche));
            assert_eq!(clics[1].get(), 1, "{touche:?} pressée de nouveau");
        }
    }
}

/// Une touche retenue reprend **sa place** : dans un champ dessiné après un bouton sensible, le
/// texte et le retour à la ligne restent dans l'ordre de la frappe.
#[test]
fn les_touches_retenues_reprennent_leur_place() {
    let texte = RefCell::new(String::new());
    let mut f = Fenetre::new(|ui, p| {
        dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Sensible", Genre::Normal));
        ui.add(egui::TextEdit::multiline(&mut *texte.borrow_mut()));
    });
    let champ = f
        .noeuds
        .iter()
        .find(|(_, n)| n.role() == Role::MultilineTextInput);
    f.image(vec![demande(champ.expect("le champ").0, Action::Focus, None)]);
    let lettre = |l: &str| vec![Event::Text(l.into())];
    f.image([lettre("a"), appui(Key::Enter), lettre("b"), lettre("c")].concat());
    assert_eq!(*texte.borrow(), "a\nbc");
}

/// Ce que le contenu sensible a consommé ne revient pas, même quand une touche était retenue.
#[test]
fn ce_que_le_contenu_consomme_ne_revient_pas() {
    let restes = RefCell::new(Vec::new());
    let mut f = Fenetre::new(|ui, _| {
        dessin::sensible(ui, |ui| {
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2));
        });
        *restes.borrow_mut() = ui.input(|i| {
            let touches = i.events.iter();
            touches
                .filter_map(|e| {
                    let Event::Key {
                        key, pressed: true, ..
                    } = e
                    else {
                        return None;
                    };
                    Some(*key)
                })
                .collect()
        });
    });
    let frappe = [Key::F1, Key::F2, Key::Enter, Key::F3].map(enfoncee).concat();
    f.image(vec![Event::WindowFocused(true)]);
    f.image(frappe);
    assert_eq!(*restes.borrow(), [Key::F1, Key::Enter, Key::F3]);
}

/// « Effacer le journal » et « Rétablir » : un programme pose le focus sur la question, la clique et
/// attend l'Entrée de l'utilisateur ; ou l'utilisateur tient Entrée. Le « oui » n'a ni le numéro, ni
/// le focus de sa question : rien ne part. Le focus va à « Non ».
#[test]
fn parametres_le_oui_n_a_pas_le_focus_de_sa_question() {
    let t = &textes::FRANCAIS;
    for (question, oui, cle) in [
        (t.effacer_le_journal, t.oui_effacer, cles::JOURNAL_EFFACER),
        (t.retablir_bouton, t.oui_retablir, cles::RETABLIR),
    ] {
        let l = Essai::new(EtatMiseAJour::Inconnu);
        let s = RefCell::new(Parametres::new(&l, Some("general")));
        let mut f = parametres(&l, &s);
        let numero = f.trouve(question).0;
        f.image(vec![demande(numero, Action::Focus, None)]);
        f.calme();
        f.clic_d_un_programme(question);
        let (le_oui, le_non) = (f.trouve(oui).0, f.trouve(t.non).0);
        assert_ne!(le_oui, numero, "« {oui} » a son numéro");
        assert_eq!(f.focus, Some(le_non), "le choix sûr");
        f.image(appui(Key::Enter));
        f.calme();
        assert!(f.cherche(oui).is_none(), "« Non » a refermé la question");
        // L'utilisateur, au clavier, tient la touche.
        f.clavier(question, Key::F1);
        (0..20).for_each(|_| f.image(enfoncee(Key::Enter)));
        f.image(relachee(Key::Enter));
        f.calme();
        assert!(l.recues().is_empty(), "{:?}", l.recues());
        // Et il peut toujours répondre oui au clavier ; ouverte à la souris, le focus étant ailleurs,
        // « Non » ne le prend pas.
        assert!(f.cherche(oui).is_none());
        f.image(appui(Key::Tab));
        f.souris(question);
        assert_ne!(f.focus, Some(f.trouve(t.non).0), "ouverte à la souris");
        f.clavier(oui, Key::Enter);
        assert_eq!(l.recues(), [cle]);
    }
}

/// Les Paramètres à la page Général, et leurs deux questions : le bouton, le « oui », l'action.
fn general(l: &Essai) -> RefCell<Parametres> {
    RefCell::new(Parametres::new(l, Some("general")))
}

fn les_questions() -> [(&'static str, &'static str, &'static str); 2] {
    let t = &textes::FRANCAIS;
    [
        (t.effacer_le_journal, t.oui_effacer, cles::JOURNAL_EFFACER),
        (t.retablir_bouton, t.oui_retablir, cles::RETABLIR),
    ]
}

/// L'utilisateur répond au clavier : le focus revient au bouton de la question, et Tab repart de là.
#[test]
fn parametres_apres_la_reponse_le_focus_revient_a_la_question() {
    let t = &textes::FRANCAIS;
    for (question, oui, cle) in les_questions() {
        for (reponse, touche) in [(t.non, Key::Enter), (t.non, Key::Space), (oui, Key::Enter)] {
            let l = Essai::new(EtatMiseAJour::Inconnu);
            let s = general(&l);
            let mut f = parametres(&l, &s);
            f.clavier(question, touche);
            assert_eq!(f.focus, Some(f.trouve(t.non).0));
            f.clavier(reponse, touche);
            assert!(f.cherche(oui).is_none(), "la question est refermée");
            assert_eq!(
                f.focus,
                Some(f.trouve(question).0),
                "{question}, {reponse}, {touche:?}"
            );
            let attendues: &[&str] = if reponse == oui { &[cle] } else { &[] };
            assert_eq!(l.recues(), attendues);
            // Un nouvel appui la rouvre.
            f.image(appui(touche));
            f.calme();
            assert!(f.cherche(oui).is_some());
        }
    }
}

/// Tenue depuis « Effacer », ou seulement depuis « Non », la touche ne rouvre pas la question : le
/// focus ne revient qu'une fois la touche relâchée.
#[test]
fn parametres_une_touche_tenue_ne_rouvre_pas_la_question() {
    let t = &textes::FRANCAIS;
    for (question, oui, _) in les_questions() {
        for touche in [Key::Enter, Key::Space] {
            for depuis_non in [true, false] {
                let l = Essai::new(EtatMiseAJour::Inconnu);
                let s = general(&l);
                let mut f = parametres(&l, &s);
                if depuis_non {
                    f.clavier(question, touche);
                    assert_eq!(f.focus, Some(f.trouve(t.non).0));
                    f.image(enfoncee(touche));
                } else {
                    f.clavier(question, Key::F1);
                    (0..3).for_each(|_| f.image(enfoncee(touche)));
                }
                for rang in 0..20 {
                    f.image(enfoncee(touche));
                    assert!(f.cherche(oui).is_none(), "{question}, {touche:?}, image {rang}");
                    assert_ne!(f.focus, Some(f.trouve(question).0));
                }
                f.image(relachee(touche));
                f.calme();
                assert!(f.cherche(oui).is_none());
                assert_eq!(f.focus, Some(f.trouve(question).0), "relâchée : il revient");
                assert!(l.recues().is_empty());
            }
        }
    }
}

/// Le focus ne revient pas s'il est déjà ailleurs (Tab pendant que la touche est tenue), ni après une
/// réponse à la souris, ni plus tard si le bouton n'était pas là.
#[test]
fn parametres_le_focus_ne_revient_pas_toujours() {
    let t = &textes::FRANCAIS;
    let (question, oui, _) = les_questions()[0];
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = general(&l);
    let mut f = parametres(&l, &s);

    f.clavier(question, Key::Enter);
    f.image(enfoncee(Key::Enter));
    f.image(enfoncee(Key::Enter));
    f.image(appui(Key::Tab));
    f.image(Vec::new());
    let ailleurs = f.focus;
    assert_ne!(ailleurs, Some(f.trouve(question).0));
    f.image(relachee(Key::Enter));
    f.calme();
    assert_eq!(f.focus, ailleurs, "l'utilisateur est parti par Tab");

    f.souris(question);
    f.souris(t.non);
    assert!(f.cherche(oui).is_none());
    assert_ne!(f.focus, Some(f.trouve(question).0), "à la souris");

    f.clavier(question, Key::Enter);
    l.journal_effacable.store(false, Ordering::Relaxed);
    f.clavier(oui, Key::Enter);
    assert!(f.cherche(question).is_none(), "plus rien à effacer");
    l.journal_effacable.store(true, Ordering::Relaxed);
    f.calme();
    assert_ne!(f.focus, Some(f.trouve(question).0), "trop tard");
}

/// Les deux questions ouvertes ensemble : le focus va au « Non » de celle que l'utilisateur vient
/// d'ouvrir, pas au premier de la page.
#[test]
fn parametres_chaque_question_a_son_non() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = general(&l);
    let mut f = parametres(&l, &s);
    f.souris(t.effacer_le_journal);
    f.clavier(t.retablir_bouton, Key::Enter);
    let (_, focus) = f
        .noeuds
        .iter()
        .find(|(id, _)| Some(*id) == f.focus)
        .expect("le focus");
    assert_eq!(focus.label(), Some(t.non));
    let haut = |n: &Node| n.bounds().expect("une place").y0;
    let des_non = f.noeuds.iter().filter(|(_, n)| n.label() == Some(t.non));
    let le_plus_bas = des_non.map(|(_, n)| haut(n)).fold(f64::MIN, f64::max);
    assert_eq!(haut(focus), le_plus_bas, "celui de « Rétablir »");
    f.image(appui(Key::Enter));
    f.calme();
    assert!(f.cherche(t.oui_retablir).is_none());
    assert!(f.cherche(t.oui_effacer).is_some(), "l'autre reste ouverte");
}

/// « Rechercher une mise à jour » devient « Installer maintenant » : l'Entrée destinée au premier
/// n'installe pas.
#[test]
fn parametres_installer_n_a_pas_le_focus_de_rechercher() {
    let t = &textes::FRANCAIS;
    let [avant, apres] = [EtatMiseAJour::Inconnu, EtatMiseAJour::Prete("1.3.0".into())].map(Essai::new);
    let montre = Cell::new(&avant);
    let s = RefCell::new(Parametres::new(&avant, Some("mise_a_jour")));
    let mut f = Fenetre::new(|ui, p| s.borrow_mut().dessiner(ui, p, montre.get()));
    let rechercher = f.trouve(t.rechercher_mise_a_jour).0;
    f.image(vec![demande(rechercher, Action::Focus, None)]);
    f.calme();
    montre.set(&apres);
    f.image(appui(Key::Enter));
    f.calme();
    f.image(appui(Key::Enter));
    assert_ne!(f.trouve(t.installer_maintenant).0, rechercher);
    assert!(apres.recues().is_empty(), "{:?}", apres.recues());
}

/// Une question ouverte au clavier, puis la page quittée avant l'image suivante : « Non » ne garde
/// pas sa demande de focus pour une question que le logiciel ouvre plus tard.
#[test]
fn parametres_le_focus_de_non_ne_survit_pas_a_la_page() {
    let t = &textes::FRANCAIS;
    let l = Essai::new(EtatMiseAJour::Inconnu);
    let s = RefCell::new(Parametres::new(&l, Some("general")));
    let mut f = parametres(&l, &s);
    f.image(vec![demande(
        f.trouve(t.effacer_le_journal).0,
        Action::Focus,
        None,
    )]);
    f.image(appui(Key::Enter));
    assert!(s.borrow().confirmer_effacer, "la question est posée");
    s.borrow_mut().aller_a("mise_a_jour");
    f.calme();
    s.borrow_mut().aller_a("general");
    s.borrow_mut().confirmer_effacer = true;
    f.calme();
    assert_ne!(f.focus, Some(f.trouve(t.non).0));
}

/// D'une page à l'autre, commune ou propre au logiciel, aucun contrôle n'a le numéro d'un autre : le
/// focus posé sur l'un ne passe pas à celui qui est dessiné à sa place.
#[test]
fn parametres_les_pages_n_ont_pas_de_numero_commun() {
    let t = &textes::FRANCAIS;
    let navigation = ["Écran", "Autre", t.general, t.mise_a_jour, t.a_propos];
    let l = Essai::new(EtatMiseAJour::Prete("1.3.0".into()));
    let s = RefCell::new(Parametres::new(&l, Some("general")));
    let mut f = parametres(&l, &s);
    let vues: Vec<Vec<NodeId>> = ["ecran", "autre", "general", "mise_a_jour"]
        .into_iter()
        .map(|page| {
            s.borrow_mut().aller_a(page);
            f.calme();
            let des_controles = f.noeuds.iter().filter(|(_, n)| n.supports_action(Action::Focus));
            let de_la_page =
                des_controles.filter(|(_, n)| n.label().is_none_or(|l| !navigation.contains(&l)));
            de_la_page.map(|(id, _)| *id).collect()
        })
        .collect();
    for (rang, page) in vues.iter().enumerate() {
        assert!(page.len() > 1, "la page {rang} a ses contrôles");
        for autre in vues.iter().skip(rang + 1) {
            // Le seul contrôle de toutes les pages est la recherche de la navigation.
            let communs = page.iter().filter(|id| autre.contains(id));
            assert_eq!(communs.count(), 1, "page {rang}");
        }
    }
}

/// Une fenêtre simple au bouton `bouton`, et ce qu'elle rend.
fn fenetre_simple<'a>(
    contenu: &'a RefCell<Simple>,
    etat: &'a RefCell<EtatSimple>,
    rendus: &'a RefCell<Vec<String>>,
) -> Fenetre<'a> {
    Fenetre::new(move |ui, p| {
        let clic = dessiner_simple(
            ui,
            p,
            &textes::FRANCAIS,
            &contenu.borrow(),
            &mut etat.borrow_mut(),
        );
        rendus.borrow_mut().extend(clic.map(|c| c.cle));
    })
}

/// Une touche tenue pose la question, jamais plus ; un programme qui a posé le focus n'obtient rien
/// non plus de l'Entrée suivante. Que le bouton soit ordinaire, rouge, d'accent ou sensible.
#[test]
fn fenetre_simple_une_touche_tenue_ne_confirme_jamais() {
    let t = &textes::FRANCAIS;
    let oublier = || BoutonSimple::new("oublier", "Oublier").confirmer("Pour de bon ?");
    for bouton in [
        oublier(),
        oublier().danger(),
        oublier().accent(),
        oublier().accent().sensible(),
    ] {
        for touche in [Key::Enter, Key::Space] {
            let cas = format!("{bouton:?}, {touche:?}");
            let contenu = RefCell::new(Simple {
                titre: "Exemple".into(),
                boutons: vec![bouton.clone(), BoutonSimple::new("garder", "Garder")],
                ..Default::default()
            });
            let (etat, rendus) = (RefCell::default(), RefCell::default());
            let mut f = fenetre_simple(&contenu, &etat, &rendus);
            let question = f.trouve("Oublier").0;
            f.image(vec![demande(question, Action::Focus, None)]);
            f.calme();
            (0..20).for_each(|_| f.image(enfoncee(touche)));
            f.image(relachee(touche));
            assert!(rendus.borrow().is_empty(), "{cas} : {:?}", rendus.borrow());
            assert_ne!(f.trouve(t.confirmer).0, question, "{cas} : son propre numéro");
            f.calme();
            f.image(appui(touche));
            assert!(rendus.borrow().is_empty(), "{cas} : l'appui d'après");
            f.clavier(t.confirmer, touche);
            assert_eq!(rendus.take(), ["oublier"], "{cas} : l'utilisateur, par Tab");
        }
    }
}

/// Un bouton sensible remplacé par un autre à la même place : chacun a le numéro de sa clé, et
/// l'Entrée destinée au premier n'active pas le second.
#[test]
fn fenetre_simple_un_bouton_ne_prend_pas_le_focus_d_un_autre() {
    let simple = |cle: &str| Simple {
        boutons: vec![BoutonSimple::new(cle, cle).sensible()],
        ..Default::default()
    };
    let contenu = RefCell::new(simple("reporter"));
    let (etat, rendus) = (RefCell::default(), RefCell::default());
    let mut f = fenetre_simple(&contenu, &etat, &rendus);
    let reporter = f.trouve("reporter").0;
    f.image(appui(Key::Tab));
    f.calme();
    assert_eq!(f.focus, Some(reporter));
    *contenu.borrow_mut() = simple("permettre");
    f.image(appui(Key::Enter));
    assert_ne!(f.trouve("permettre").0, reporter);
    assert!(rendus.borrow().is_empty(), "{:?}", rendus.borrow());
}

/// Le champ quitté par Entrée : le délai de la demande compte encore pour l'accent validé de loin.
#[test]
fn fenetre_simple_le_champ_quitte_n_efface_pas_le_delai() {
    let contenu = RefCell::new(Simple {
        champ: Some(Champ {
            cle: "nom".into(),
            ..Default::default()
        }),
        boutons: vec![BoutonSimple::new("permettre", "Permettre").accent().sensible()],
        ..Default::default()
    });
    let (etat, rendus) = (RefCell::default(), RefCell::default());
    let mut f = fenetre_simple(&contenu, &etat, &rendus);
    let champ = f.noeuds.iter().find(|(_, n)| n.role() == Role::TextInput);
    let champ = champ.expect("le champ").0;
    f.image(vec![demande(champ, Action::Focus, None)]);
    f.image(appui(Key::Enter));
    f.image(Vec::new());
    assert_ne!(f.focus, Some(champ), "le champ est quitté");
    f.image(appui(Key::Enter));
    assert!(rendus.borrow().is_empty(), "0,3 s après la demande");
    f.calme();
    f.image(appui(Key::Enter));
    assert_eq!(rendus.take(), ["permettre"]);
}

/// Un accent sensible qui vient de paraître, ou une fenêtre qui vient d'arriver au premier plan :
/// l'Entrée destinée à autre chose ne le valide pas. Un accent ordinaire n'attend pas.
#[test]
fn fenetre_simple_un_accent_sensible_qui_parait_attend() {
    let accent = |cle: &str| BoutonSimple::new(cle, cle).accent();
    let simple = |bouton| Simple {
        boutons: vec![bouton],
        ..Default::default()
    };
    let contenu = RefCell::new(simple(accent("suite")));
    let (etat, rendus) = (RefCell::default(), RefCell::default());
    let mut f = fenetre_simple(&contenu, &etat, &rendus);
    *contenu.borrow_mut() = simple(accent("autre"));
    f.image(appui(Key::Enter));
    assert_eq!(rendus.take(), ["autre"], "ordinaire");
    for cle in ["permettre", "installer"] {
        *contenu.borrow_mut() = simple(accent(cle).sensible());
        (0..5).for_each(|_| f.image(appui(Key::Enter)));
        assert!(rendus.borrow().is_empty(), "« {cle} » vient de paraître");
        f.image(Vec::new());
        f.image(appui(Key::Enter));
        assert_eq!(rendus.take(), [cle]);
    }
    f.image([vec![Event::WindowFocused(true)], appui(Key::Enter)].concat());
    assert!(rendus.borrow().is_empty(), "la fenêtre vient de revenir");
}

/// Un accent sensible retiré ou grisé quelques images, puis revenu avec la même clé : il vient de
/// paraître, l'Entrée destinée à autre chose ne le valide pas.
#[test]
fn fenetre_simple_un_accent_sensible_revenu_attend_de_nouveau() {
    let accent = || BoutonSimple::new("permettre", "Permettre").accent().sensible();
    let simple = |boutons| Simple {
        boutons,
        ..Default::default()
    };
    for sans_lui in [Vec::new(), vec![accent().inactif()]] {
        for images in [1, 5] {
            let contenu = RefCell::new(simple(vec![accent()]));
            let (etat, rendus) = (RefCell::default(), RefCell::default());
            let mut f = fenetre_simple(&contenu, &etat, &rendus);
            *contenu.borrow_mut() = simple(sans_lui.clone());
            (0..images).for_each(|_| f.image(Vec::new()));
            *contenu.borrow_mut() = simple(vec![accent()]);
            let cas = format!("{sans_lui:?}, {images} images");
            (0..5).for_each(|_| f.image(appui(Key::Enter)));
            assert!(rendus.borrow().is_empty(), "{cas} : il vient de revenir");
            f.calme();
            f.image(appui(Key::Enter));
            assert_eq!(rendus.take(), ["permettre"], "{cas} : après le délai");
        }
    }
}
