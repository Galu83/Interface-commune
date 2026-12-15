//! Les essais des attentes, avec une fausse horloge : l'instant est une `Duration` comptée
//! depuis une origine inventée, rien n'attend vraiment.

use std::time::Duration as D;

use super::*;

fn ms(n: u64) -> D {
    D::from_millis(n)
}

/// Le premier échec réessaie vite, les suivants attendent ; la fenêtre est abandonnée au
/// troisième échec de suite, pas avant.
#[test]
fn nouvel_essai_puis_abandon() {
    assert_eq!(attente_du_nouvel_essai(0), PREMIER_NOUVEL_ESSAI);
    assert_eq!(attente_du_nouvel_essai(1), PREMIER_NOUVEL_ESSAI);
    assert_eq!(attente_du_nouvel_essai(2), NOUVEL_ESSAI);
    assert_eq!(attente_du_nouvel_essai(u32::MAX), NOUVEL_ESSAI);
    assert!(PREMIER_NOUVEL_ESSAI < NOUVEL_ESSAI);
    assert!(!abandonner_la_creation(0));
    assert!(!abandonner_la_creation(CREATIONS_MAX - 1));
    assert!(abandonner_la_creation(CREATIONS_MAX));
    assert!(abandonner_la_creation(CREATIONS_MAX + 1));
    assert_eq!(CREATIONS_MAX, 3);
}

/// L'attente avant la création d'une fenêtre : après un changement d'affichage, jusqu'à la
/// fin de l'attente qui le suit ; après une création ratée, jusqu'au nouvel essai ; le plus long des
/// trois ; rien sinon (dessiner tout de suite).
#[test]
fn attendre_ou_dessiner() {
    // Aucun changement d'affichage, aucun échec : dessiner.
    assert_eq!(attente_avant_creation(None, None, None), None);
    // Un changement d'affichage tout juste arrivé : attendre tout le temps prévu.
    assert_eq!(
        attente_avant_creation(Some(D::ZERO), None, None),
        Some(APRES_CHANGEMENT_D_AFFICHAGE)
    );
    // À mi-chemin : attendre le reste.
    assert_eq!(attente_avant_creation(Some(ms(400)), None, None), Some(ms(600)));
    // Attente finie (pile, ou bien après) : dessiner.
    assert_eq!(
        attente_avant_creation(Some(APRES_CHANGEMENT_D_AFFICHAGE), None, None),
        None
    );
    assert_eq!(attente_avant_creation(Some(D::from_secs(30)), None, None), None);
    // Une création ratée attend son nouvel essai ; avec un changement d'affichage : le plus
    // long des deux.
    assert_eq!(attente_avant_creation(None, Some(ms(500)), None), Some(ms(500)));
    assert_eq!(
        attente_avant_creation(Some(ms(900)), Some(ms(500)), None),
        Some(ms(500))
    );
    assert_eq!(
        attente_avant_creation(Some(ms(100)), Some(ms(500)), None),
        Some(ms(900))
    );
    // Une destruction récente compte aussi : le plus long des trois.
    assert_eq!(attente_avant_creation(None, None, Some(ms(70))), Some(ms(70)));
    assert_eq!(
        attente_avant_creation(Some(ms(950)), Some(ms(20)), Some(ms(70))),
        Some(ms(70))
    );
    // Un reste nul n'est pas une attente.
    assert_eq!(attente_avant_creation(None, Some(D::ZERO), None), None);
    assert_eq!(attente_avant_creation(None, None, Some(D::ZERO)), None);
    // Jamais plus d'une seconde d'attente pour un changement d'affichage.
    assert_eq!(APRES_CHANGEMENT_D_AFFICHAGE, D::from_secs(1));
    assert!(SUIVI_APRES_CHANGEMENT_D_AFFICHAGE > APRES_CHANGEMENT_D_AFFICHAGE);
}

/// La décision pure : rien ne se crée tant qu'une fenêtre retirée existe, ni pendant 100 ms
/// après la dernière destruction.
#[test]
fn attente_apres_une_destruction() {
    assert_eq!(attente_apres_destruction(false, None), None);
    assert_eq!(attente_apres_destruction(true, None), Some(VERIFICATION));
    assert_eq!(attente_apres_destruction(true, Some(ms(30))), Some(VERIFICATION));
    assert_eq!(
        attente_apres_destruction(false, Some(D::ZERO)),
        Some(APRES_DESTRUCTION)
    );
    assert_eq!(attente_apres_destruction(false, Some(ms(30))), Some(ms(70)));
    assert_eq!(attente_apres_destruction(false, Some(APRES_DESTRUCTION)), None);
    assert_eq!(attente_apres_destruction(false, Some(D::from_secs(9))), None);
    assert_eq!(
        (APRES_DESTRUCTION, DESTRUCTION_MAX, VERIFICATION),
        (ms(100), D::from_secs(2), ms(10))
    );
}

/// Les destructions suivies : une fenêtre qui ne disparaît pas n'attend pas plus de 2 s ; une
/// destruction constatée tard date de son retrait.
#[test]
fn creation_apres_destruction() {
    let t0 = D::from_secs(1_000);
    // Rien de retiré : créer.
    let mut d = Destructions::default();
    assert_eq!(d.attente(t0, |_| true), None);

    // Deux fenêtres retirées, encore là : attendre la vérification suivante.
    d.retiree(10, t0);
    d.retiree(11, t0);
    assert_eq!(d.attente(t0 + ms(5), |_| true), Some(VERIFICATION));
    // L'une détruite, l'autre encore là : toujours attendre.
    assert_eq!(d.attente(t0 + ms(20), |h| h == 11), Some(VERIFICATION));
    // Les deux détruites à t0 + 30 ms : encore 100 ms de calme.
    assert_eq!(d.attente(t0 + ms(30), |_| false), Some(APRES_DESTRUCTION));
    assert_eq!(d.attente(t0 + ms(80), |_| false), Some(ms(50)));
    // Le calme passé : créer.
    assert_eq!(d.attente(t0 + ms(130), |_| false), None);

    // Une fenêtre qui ne disparaît jamais n'arrête pas la création pour toujours.
    let mut d = Destructions::default();
    d.retiree(20, t0);
    assert_eq!(d.attente(t0 + ms(500), |_| true), Some(VERIFICATION));
    assert_eq!(
        d.attente(t0 + DESTRUCTION_MAX - ms(1), |_| true),
        Some(VERIFICATION)
    );
    assert_eq!(d.attente(t0 + DESTRUCTION_MAX, |_| true), None);

    // Détruite il y a longtemps (personne ne regardait) : pas de calme de plus.
    let mut d = Destructions::default();
    d.retiree(30, t0);
    assert_eq!(d.attente(t0 + D::from_secs(1), |_| false), None);
}

/// Constatée pile à la fin du calme (100 ms après son retrait), la destruction date de
/// maintenant : encore tout le calme. Une milliseconde plus tard, elle date du retrait.
#[test]
fn destruction_constatee_a_la_limite() {
    let t0 = D::from_secs(50);
    let mut d = Destructions::default();
    d.retiree(1, t0);
    assert_eq!(
        d.attente(t0 + APRES_DESTRUCTION, |_| false),
        Some(APRES_DESTRUCTION)
    );
    let mut d = Destructions::default();
    d.retiree(1, t0);
    assert_eq!(d.attente(t0 + APRES_DESTRUCTION + ms(1), |_| false), None);
}

/// La dernière destruction est la plus récente des deux : une fenêtre détruite plus tard
/// repousse le calme ; une destruction ancienne, constatée après, ne le raccourcit pas.
#[test]
fn la_derniere_destruction_l_emporte() {
    let t0 = D::from_secs(10);
    let mut d = Destructions::default();
    // Retirée à t0, constatée détruite très tard : elle date de t0.
    d.retiree(1, t0);
    // Une autre retirée à t0 + 500 ms, détruite aussitôt.
    d.retiree(2, t0 + ms(500));
    assert_eq!(
        d.attente(t0 + ms(520), |_| false),
        Some(APRES_DESTRUCTION),
        "la plus récente (t0 + 520 ms) compte, pas t0"
    );
    assert_eq!(d.attente(t0 + ms(600), |_| false), Some(ms(20)));
}

// ---- Le réveil de Windows ----------------------------------------------------------------

#[test]
fn au_repos_on_dessine() {
    let r = ReveilDeWindows::<D>::default();
    assert_eq!(r.retenue(D::ZERO), None);
    let r = ReveilDeWindows::<D>::new();
    assert_eq!(r.retenue(D::from_secs(5)), None);
}

/// La veille, puis le réveil : rien pendant la veille, puis encore `APRES_REVEIL`.
#[test]
fn veille_puis_reveil() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    r.veille();
    assert_eq!(r.retenue(t), Some((REVUE, CauseDAttente::Veille)));
    r.reveil(t + ms(10_000));
    assert_eq!(
        r.retenue(t + ms(10_000)),
        Some((APRES_REVEIL, CauseDAttente::Reveil))
    );
    assert_eq!(
        r.retenue(t + ms(10_500)),
        Some((APRES_REVEIL - ms(500), CauseDAttente::Reveil))
    );
    assert_eq!(r.retenue(t + ms(10_000) + APRES_REVEIL), None);
    assert_eq!((APRES_REVEIL, REVUE), (D::from_secs(2), D::from_secs(1)));
}

/// Réveil automatique sans personne : l'écran reste éteint, le dessin attend qu'il se
/// rallume, puis `APRES_REVEIL`.
#[test]
fn ecran_eteint_au_reveil() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    r.ecran(false, t);
    r.veille();
    r.reveil(t + ms(1_000));
    assert_eq!(
        r.retenue(t + ms(60_000)),
        Some((REVUE, CauseDAttente::EcranEteint))
    );
    r.ecran(true, t + ms(65_000));
    assert_eq!(
        r.retenue(t + ms(65_000)),
        Some((APRES_REVEIL, CauseDAttente::Reveil))
    );
    assert_eq!(r.retenue(t + ms(65_000) + APRES_REVEIL), None);
}

/// Un écran qui dit « allumé » sans avoir été éteint (la première nouvelle de Windows à
/// l'inscription) ne retient rien.
#[test]
fn ecran_deja_allume() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    r.ecran(true, t);
    assert_eq!(r.retenue(t), None);
}

/// Un écran qui s'éteint sans veille retient le dessin, puis compte comme un réveil quand il
/// se rallume.
#[test]
fn ecran_eteint_puis_rallume_sans_veille() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    r.ecran(false, t);
    assert_eq!(r.retenue(t), Some((REVUE, CauseDAttente::EcranEteint)));
    r.ecran(false, t + ms(500));
    assert_eq!(r.retenue(t + ms(500)), Some((REVUE, CauseDAttente::EcranEteint)));
    r.ecran(true, t + ms(900));
    assert_eq!(
        r.retenue(t + ms(1_000)),
        Some((APRES_REVEIL - ms(100), CauseDAttente::Reveil))
    );
}

/// Une seule ligne au journal, quand le dessin repart, avec la durée depuis la première
/// demande retenue.
#[test]
fn une_ligne_quand_le_dessin_repart() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    let mut lignes = Vec::new();
    r.veille();
    r.reveil(t);
    assert_eq!(
        r.demande(t + ms(100), &mut |l| lignes.push(l)),
        Err(APRES_REVEIL - ms(100))
    );
    assert_eq!(
        r.demande(t + ms(900), &mut |l| lignes.push(l)),
        Err(APRES_REVEIL - ms(900))
    );
    assert!(lignes.is_empty());
    assert_eq!(r.demande(t + APRES_REVEIL, &mut |l| lignes.push(l)), Ok(()));
    assert_eq!(
        lignes,
        [
            "Fenêtres : dessin remis à la fin du réveil de Windows (Windows sort de veille) : attente de 1900 ms."
        ]
    );
    // Ensuite, plus rien à dire.
    assert_eq!(r.demande(t + ms(5_000), &mut |l| lignes.push(l)), Ok(()));
    assert_eq!(lignes.len(), 1);
}

/// La ligne dit la cause de la première demande retenue, pas celle de la dernière.
#[test]
fn la_ligne_dit_la_premiere_cause() {
    let t = D::from_secs(100);
    let mut r = ReveilDeWindows::default();
    let mut lignes = Vec::new();
    r.ecran(false, t);
    assert_eq!(r.demande(t, &mut |l| lignes.push(l)), Err(REVUE));
    r.ecran(true, t + ms(3_000));
    assert_eq!(
        r.demande(t + ms(3_000), &mut |l| lignes.push(l)),
        Err(APRES_REVEIL)
    );
    assert_eq!(r.demande(t + ms(5_000), &mut |l| lignes.push(l)), Ok(()));
    assert_eq!(lignes.len(), 1);
    assert!(lignes[0].contains("(l'écran est éteint)"), "{}", lignes[0]);
    assert!(lignes[0].contains("attente de 5000 ms"), "{}", lignes[0]);
}

/// Sans attente, pas de ligne.
#[test]
fn pas_de_ligne_sans_attente() {
    let mut r = ReveilDeWindows::default();
    let mut lignes = Vec::new();
    assert_eq!(r.demande(D::from_secs(1), &mut |l| lignes.push(l)), Ok(()));
    assert!(lignes.is_empty());
}

#[test]
fn les_causes_se_disent() {
    assert_eq!(CauseDAttente::Veille.texte(), "le PC se met en veille");
    assert_eq!(CauseDAttente::EcranEteint.texte(), "l'écran est éteint");
    assert_eq!(CauseDAttente::Reveil.texte(), "Windows sort de veille");
}
