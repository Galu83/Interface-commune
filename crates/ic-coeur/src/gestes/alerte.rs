//! L'alerte du volet (C-122) : un choix à confirmer montre ses deux boutons à la place des
//! briques. Ici, ce qui se décide : où poser les boutons pour qu'aucun ne soit sous la souris du
//! clic, quand ils se réveillent, et ce que vaut chaque geste. Le dessin vit dans
//! `interface_commune::alerte`.

use std::time::Duration;

use super::Horodatage;

/// Les boutons de l'alerte ne répondent pas pendant ce temps après son ouverture (secondes) :
/// le temps de double-clic de Windows par défaut. Le second clic d'un double-clic tombe dedans.
pub(crate) const DELAI_BOUTONS: f64 = 0.5;
/// Le vide gardé autour du point de la souris : aucun bouton ne s'en approche plus (points).
pub const MARGE_SOURIS: f32 = 8.0;

/// Le temps qui reste avant que les boutons d'une alerte ouverte à `ouverte` répondent ; `None` :
/// ils répondent déjà.
pub fn attente_des_boutons<T: Horodatage>(ouverte: T, maintenant: T) -> Option<Duration> {
    let reste = Duration::from_secs_f64(DELAI_BOUTONS).saturating_sub(maintenant.depuis_ou_zero(ouverte));
    (!reste.is_zero()).then_some(reste)
}

/// Ce que l'utilisateur a fait dans l'alerte à cette image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gestes {
    /// Les boutons répondent ([`attente_des_boutons`]).
    pub actifs: bool,
    /// Un clic sur le bouton qui confirme.
    pub confirmer: bool,
    /// Un clic sur « Annuler ».
    pub annuler: bool,
    /// Entrée ou Échap.
    pub clavier: bool,
}

/// La réponse de l'utilisateur à l'alerte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReponseAlerte {
    /// Le bouton qui confirme.
    Confirmer,
    /// Annuler, Entrée ou Échap.
    Annuler,
}

/// Ce que valent ces gestes : Entrée et Échap annulent toujours ; les boutons, seulement
/// réveillés ; « Annuler » l'emporte sur « confirmer ».
pub fn reponse(g: Gestes) -> Option<ReponseAlerte> {
    if g.clavier || (g.actifs && g.annuler) {
        Some(ReponseAlerte::Annuler)
    } else if g.actifs && g.confirmer {
        Some(ReponseAlerte::Confirmer)
    } else {
        None
    }
}

/// Le haut de la rangée des boutons (points). Elle va de préférence **en bas** de l'alerte
/// (`bas` : son haut à cet endroit), sinon **juste sous le texte** (`apres_texte`) ; si le point
/// de la souris (`souris_y`) tombe dans la rangée à ces deux places, à [`MARGE_SOURIS`] près, la
/// rangée descend **sous ce point** (l'alerte grandit d'autant). Jamais au-dessus du texte.
pub fn haut_des_boutons(apres_texte: f32, bas: f32, hauteur: f32, souris_y: Option<f32>) -> f32 {
    let bas = bas.max(apres_texte);
    let libre = |y: f32| souris_y.is_none_or(|s| s < y - MARGE_SOURIS || s > y + hauteur + MARGE_SOURIS);
    if libre(bas) {
        bas
    } else if libre(apres_texte) {
        apres_texte
    } else {
        // Les deux places tombent sous la souris : plus bas que le point, et jamais plus haut
        // que la place du bas.
        souris_y.map_or(bas, |s| (s + MARGE_SOURIS + 1.0).max(bas))
    }
}

#[cfg(test)]
mod essais {
    use proptest::prelude::*;

    use super::*;

    /// La place des boutons : en bas si la souris n'y est pas ; sous le texte si elle est en
    /// bas ; sous la souris si elle est aux deux places ; jamais au-dessus du texte.
    #[test]
    fn boutons_loin_de_la_souris() {
        let h = 32.0;
        assert_eq!(haut_des_boutons(60.0, 200.0, h, None), 200.0);
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(20.0)), 200.0);
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(210.0)), 60.0);
        // Une alerte basse : les deux places se touchent, la souris y est : sous elle.
        let y = haut_des_boutons(60.0, 70.0, h, Some(80.0));
        assert!(y > 80.0 + MARGE_SOURIS, "{y}");
        // Le bas n'est jamais au-dessus du texte.
        assert_eq!(haut_des_boutons(60.0, 10.0, h, None), 60.0);
    }

    /// Les bords de la marge : la souris juste à `MARGE_SOURIS` du haut ou du bas de la rangée
    /// la gêne encore ; entre les deux places, elle ne gêne pas la place du bas. Aux deux
    /// places, la rangée descend juste sous la marge de la souris (1 point plus bas).
    #[test]
    fn la_marge_de_la_souris_au_point_pres() {
        let h = 32.0;
        // La place du bas va de 200 à 232 : gênée de 192 à 240, bornes comprises.
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(192.0)), 60.0);
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(240.0)), 60.0);
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(191.0)), 200.0);
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(241.0)), 200.0);
        // Entre le texte et la place du bas : la place du bas reste libre.
        assert_eq!(haut_des_boutons(60.0, 200.0, h, Some(150.0)), 200.0);
        // Les deux places gênées : sous la souris, à la marge et un point près.
        assert_eq!(
            haut_des_boutons(60.0, 70.0, h, Some(80.0)),
            80.0 + MARGE_SOURIS + 1.0
        );
    }

    proptest! {
        /// Où que soit la souris, la rangée des boutons ne passe pas sous elle (à la marge près),
        /// et ne remonte jamais au-dessus du texte.
        #[test]
        fn boutons_jamais_sous_la_souris(
            apres_texte in 0.0f32..300.0,
            en_plus in 0.0f32..300.0,
            souris in -50.0f32..700.0,
        ) {
            let h = 32.0;
            let y = haut_des_boutons(apres_texte, apres_texte + en_plus, h, Some(souris));
            prop_assert!(y >= apres_texte);
            prop_assert!(souris < y - MARGE_SOURIS || souris > y + h + MARGE_SOURIS, "{} {}", y, souris);
        }
    }

    /// Les boutons dorment 0,5 s (fausse horloge), puis répondent ; une horloge qui recule les
    /// laisse dormir.
    #[test]
    fn boutons_endormis_une_demi_seconde() {
        let ms = Duration::from_millis;
        assert_eq!(attente_des_boutons(ms(1_000), ms(1_000)), Some(ms(500)));
        assert_eq!(attente_des_boutons(ms(1_000), ms(1_400)), Some(ms(100)));
        assert_eq!(attente_des_boutons(ms(1_000), ms(1_500)), None);
        assert_eq!(attente_des_boutons(ms(1_000), ms(9_000)), None);
        assert_eq!(attente_des_boutons(ms(1_000), ms(900)), Some(ms(500)));
    }

    /// Seul « confirmer », réveillé et sans touche, confirme ; Entrée et Échap annulent même
    /// pendant le délai.
    #[test]
    fn seul_le_bouton_reveille_confirme() {
        let rien = Gestes::default();
        let actifs = Gestes { actifs: true, ..rien };
        let confirmer = |g: Gestes| Gestes { confirmer: true, ..g };
        let annuler = |g: Gestes| Gestes { annuler: true, ..g };
        let clavier = |g: Gestes| Gestes { clavier: true, ..g };
        assert_eq!(reponse(rien), None);
        assert_eq!(reponse(actifs), None);
        assert_eq!(reponse(confirmer(rien)), None, "endormi");
        assert_eq!(reponse(annuler(rien)), None, "endormi");
        assert_eq!(reponse(confirmer(actifs)), Some(ReponseAlerte::Confirmer));
        assert_eq!(reponse(annuler(actifs)), Some(ReponseAlerte::Annuler));
        assert_eq!(reponse(annuler(confirmer(actifs))), Some(ReponseAlerte::Annuler));
        assert_eq!(reponse(clavier(rien)), Some(ReponseAlerte::Annuler));
        assert_eq!(reponse(clavier(confirmer(actifs))), Some(ReponseAlerte::Annuler));
    }
}
