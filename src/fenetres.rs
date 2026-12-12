//! Le fil des fenêtres : les demandes que l'icône lui envoie, ce que partagent les fils, et sa
//! boucle. Ce module ne garde aucun code : les décisions viennent du cœur (`ic_coeur::gestes`),
//! la boucle et ses appels à Windows des bords (`crate::bords::fenetres`), repris ici aux chemins
//! d'avant la refonte.
//!
//! Un fil à part tient **la seule boucle de fenêtres du programme** (winit n'en accepte
//! qu'une). Sa fenêtre principale est celle du volet et du petit menu, préparée une fois, au
//! repos, et gardée cachée jusqu'à la fin : un clic la met à jour et la montre, sans rien
//! reconstruire (ni fenêtre, ni OpenGL, ni polices ; règles : interface Windows 11, point 10,
//! « la première ouverture aussi rapide que les suivantes »). Les Paramètres et les autres
//! fenêtres du logiciel s'ouvrent et se ferment dans cette même boucle
//! ([`crate::autres_fenetres`]). Sans elle (polices ou OpenGL absents), le menu gris de
//! Windows sert de secours.
//!
//! **Une fenêtre perdue est recréée.** Une panique pendant la boucle des fenêtres (par
//! exemple eframe qui ne peut plus rendre son contexte OpenGL courant après une mise en
//! veille des écrans) détruit la fenêtre du volet. Sans garde, elle tuait le fil des
//! fenêtres en silence : plus rien ne s'ouvrait au clic. Elle est maintenant attrapée, notée
//! au journal avec sa cause, et la fenêtre est recréée aussitôt ; le clic en cours est refait
//! après la recréation. Des pertes en rafale (plus de `RECREATIONS_EN_RAFALE` en
//! `RAFALE`) donnent le menu de secours pour ce clic, et la fenêtre n'est recréée qu'au clic
//! suivant (jamais de boucle folle). Si le fil s'arrête quand même, `GardeDuFil` fait
//! passer l'icône au menu de secours.
//!
//! Un logiciel qui tient sa propre boucle eframe (au lieu de `boucle_des_fenetres`) suit
//! les mêmes règles avec [`superviser_les_fenetres`] : il dit comment lancer sa boucle et quoi
//! faire de ses fenêtres perdues ([`Supervise`]) ; la supervision compte les pertes et suit la
//! même décision de reprise que la boucle, prise par le cœur ([`Reprise`]).

// La décision d'un clic, la garde, les demandes pas lues, les pertes et leur reprise : calcul pur,
// dans le cœur (bloc D), repris ici à leurs chemins d'avant.
pub use ic_coeur::gestes::demandes::DEMANDE_OUBLIEE;
pub(crate) use ic_coeur::gestes::demandes::{
    DejaMontree, deja_montree, phrase_deja_montree, phrase_lue_en_retard, phrase_ouverture_annulee,
    phrase_pas_lues_a_la_sortie,
};
pub use ic_coeur::gestes::ouverture::Ouvert;
pub(crate) use ic_coeur::gestes::ouverture::{
    Appuis, GARDE, GARDE_MAX, Garde, LENTE, Mesure, fermer_sur_appui,
};
pub use ic_coeur::gestes::secours::{EvenementPerte, Fin, Perte, Reprise};

// L'ancien nom, gardé pour les logiciels (`docs/MIGRATION.md`, « Les noms d'avant »).
pub use ic_coeur::gestes::secours::EvenementPerte as Evenement;

pub(crate) use crate::bords::fenetres::boucle::{
    GardeDuFil, Ouvreur, SuiteDeLaDemande, boucle_des_fenetres, suite,
};
pub use crate::bords::fenetres::canal::*;
// Hors de Windows, le réveil du fil des fenêtres se voit à ce chemin : l'ancien nom y reste
// (`docs/MIGRATION.md`, « Les noms d'avant »).
#[cfg(not(windows))]
pub use crate::bords::fenetres::canal::ReveilDuFil as Reveil;
pub use crate::bords::fenetres::liens::*;
pub use crate::bords::fenetres::supervision::*;
pub use crate::bords::fenetres::surveillance::inscrire_le_fil_des_fenetres;
