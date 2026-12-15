//! Le repos de la fenêtre du volet (C-125) : cachée, elle est marquée réduite et ne dessine plus,
//! dès la fin de sa préparation (C-129) ; une image complète faite quand même est comptée par
//! cause et notée.

use std::sync::atomic::Ordering;
use std::time::Instant;

use ic_coeur::gestes::sonde::{cause_au_repos, fois_a_noter};

use super::fenetre::Volet;
use super::{AU_REPOS, Etape, nom_etape, noter};
use crate::bords::ignorer::ignorer;
use crate::fenetres::Ouvert;
use crate::systeme;

impl Volet<'_> {
    /// Au repos (cachée, aucune autre fenêtre ouverte ni à faire), la fenêtre est marquée
    /// réduite : eframe ne fait plus que sa logique à chaque réveil (demandes lues, aucun
    /// dessin ni échange des tampons ; voir `systeme::marquer_reduite`). Reposée à chaque
    /// réveil : winit retire la marque quand il change un réglage de la fenêtre. Retirée avant
    /// de la montrer ([`Volet::recevoir`]) ; une autre fenêtre à ouvrir garde ses images
    /// (`RequestPaintWhileHidden`). Rend `true` si la fenêtre est au repos.
    pub(super) fn sans_dessin_au_repos(&self) -> bool {
        if let (Etape::Cachee, Some(h)) = (&self.etape, self.hwnd)
            && self.sortie_voulue.is_none()
            && self.liens.autres.cles().is_empty()
            && !self.liens.autres.a_faire()
        {
            systeme::marquer_reduite(h);
            return true;
        }
        false
    }

    /// La préparation finie sans rien à montrer : la fenêtre est cachée pour Windows dans cette
    /// image même (C-129). eframe la montre d'office après sa première image
    /// (`window.set_visible(true)`), et la préparation ne la gardait que voilée et à opacité 0 :
    /// elle restait visible pour Windows (`IsWindowVisible` ; `Process.MainWindowHandle` d'un
    /// autre programme la trouvait) jusqu'à ce qu'une image suivante, si elle venait, la cache
    /// (branche « cachée » du dessin) ; une image retenue (un logiciel lent à rendre son état)
    /// la laissait visible tout ce temps.
    ///
    /// Repris de `Volet::cacher` : le masquage tout de suite (`SW_HIDE`), puis la marque
    /// « réduite » ([`Volet::sans_dessin_au_repos`]) ; voile et opacité 0 restent. Laissé de
    /// côté : la demande `Visible(false)` à winit, essayée et mesurée
    /// (`examples/mesure_ouverture.rs`) : winit réécrit alors le style de la fenêtre cachée à sa
    /// place de création, et, en mode discret, chaque ouverture suivante y revenait (une image
    /// de mise en place de plus, environ 3 ms) ; sans elle, winit garde, jusqu'à la première
    /// fermeture, l'état d'avant la correction (il la croit visible), et la branche « cachée »
    /// du dessin la recache si un changement de style lui rendait `WS_VISIBLE`. Laissé aussi,
    /// sans objet avant toute ouverture : le veilleur (jamais activé), l'alerte (jamais
    /// montrée), le focus, `ferme_a` (il ferait prendre le premier clic pour un second clic qui
    /// referme) et la demande en cours (rien n'a été montré).
    pub(super) fn cacher_apres_preparation(&self) {
        if let Some(h) = self.hwnd {
            systeme::cacher(h);
        }
        ignorer(
            self.sans_dessin_au_repos(),
            "cachée : au repos ou non, rien de plus à faire",
        );
    }

    /// Une image complète alors que rien n'est ouvert : comptée par cause
    /// ([`ImagesAuRepos`](super::ImagesAuRepos)) et notée au journal la 1re, la 10e, la
    /// 100e… fois, avec l'état de la fenêtre. Une image faite pendant une activité (préparation,
    /// surface ou autre fenêtre ouverte ou à faire), ou moins de
    /// [`CALME`](ic_coeur::gestes::sonde::CALME) après, n'est pas du repos
    /// ([`cause_au_repos`]).
    pub(super) fn diagnostiquer_le_repos(&mut self) {
        if matches!(self.etape, Etape::Preparation(_))
            || self.liens.ouvert() != Ouvert::Rien
            || !self.liens.autres.cles().is_empty()
            || self.liens.autres.a_faire()
        {
            self.activite_a = Instant::now();
            return;
        }
        let (visible, style) = self.hwnd.map(systeme::visible_et_style).unwrap_or((false, 0));
        let cachee = matches!(self.etape, Etape::Cachee);
        let calme = self.activite_a.elapsed();
        if cachee && visible {
            // L'image qui cache la fenêtre : la fermeture se finit.
            self.activite_a = Instant::now();
        }
        let Some(cause) = cause_au_repos(cachee, self.marquee_au_reveil, visible, calme) else {
            return;
        };
        let Some(compte) = AU_REPOS.get(cause.rang()) else {
            return;
        };
        let n = compte.fetch_add(1, Ordering::AcqRel).saturating_add(1);
        if fois_a_noter(n) {
            let cause = cause.nom();
            noter(
                &self.logiciel,
                format!(
                    "Volet au repos : image complète n° {n} ({cause}) ; étape {}, visible {visible}, \
                     style 0x{style:08x}, marquée au réveil {:?}, autres fenêtres à faire {}.",
                    nom_etape(&self.etape),
                    self.marquee_au_reveil,
                    self.liens.autres.a_faire()
                ),
            );
        }
    }
}
