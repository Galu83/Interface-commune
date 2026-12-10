//! Ce qui sort de la fenêtre « Signaler un problème », calculé ici et transporté ailleurs : les
//! octets du fichier et du presse-papiers, le nom proposé, et la copie marquée « ni historique ni
//! en ligne ». Pur : le presse-papiers est un trait, que les essais imitent.

use crate::Textes;
use crate::textes::remplir;

/// Le texte tel que la fenêtre le montre : des fins de ligne simples, et sans zéro (dans le
/// presse-papiers, un zéro couperait le texte : la copie ne serait plus ce que montre l'écran).
pub(crate) fn normaliser(texte: &str) -> String {
    texte.replace("\r\n", "\n").replace('\r', "\n").replace('\0', "")
}

/// Le même texte, avec les fins de ligne de Windows.
fn lignes_de_windows(texte: &str) -> String {
    normaliser(texte).replace('\n', "\r\n")
}

/// Le fichier : UTF-8 avec sa marque de début (BOM), fins de ligne de Windows.
pub(crate) fn octets_du_fichier(texte: &str) -> Vec<u8> {
    let mut octets = vec![0xEF, 0xBB, 0xBF];
    octets.extend(lignes_de_windows(texte).into_bytes());
    octets
}

/// Le texte du presse-papiers : UTF-16, fins de ligne de Windows, un zéro à la fin.
fn octets_du_presse_papiers(texte: &str) -> Vec<u8> {
    lignes_de_windows(texte)
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Le nom proposé pour le fichier : « Signalement <logiciel>.txt », sans date ni nom de
/// personne, et sans les caractères que Windows refuse dans un nom.
pub(crate) fn nom_propose(t: &Textes, logiciel: &str) -> String {
    let permis: String = logiciel
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    format!("{}.txt", remplir(t.signaler_fichier, &[permis.trim()]).trim())
}

/// Les marques qui disent à Windows de ne garder une copie ni dans l'historique du presse-papiers
/// (Win+V), ni en ligne (le presse-papiers partagé entre PC). Chacune vaut zéro.
/// Source : documentation de Windows, « Clipboard Formats », formats de l'historique et du nuage.
pub(crate) const MARQUES: [&str; 3] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];

/// Ce qu'on pose dans le presse-papiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    /// `CF_UNICODETEXT`.
    Texte,
    /// Un format désigné par son nom.
    Nomme(&'static str),
}

/// Le presse-papiers de Windows, ou son imitation. Chaque geste dit s'il a réussi.
pub(crate) trait PressePapiers {
    fn ouvrir(&mut self) -> bool;
    fn vider(&mut self) -> bool;
    fn poser(&mut self, format: Format, octets: &[u8]) -> bool;
    fn fermer(&mut self);
}

/// Copie ce texte comme le font tous les logiciels : l'historique de Windows peut le garder.
pub(crate) fn copier_simplement(presse: &mut dyn PressePapiers, texte: &str) -> bool {
    if !presse.ouvrir() {
        return false;
    }
    let copie = presse.vider() && presse.poser(Format::Texte, &octets_du_presse_papiers(texte));
    presse.fermer();
    copie
}

/// Copie ce texte, marqué « ni historique ni en ligne », en un seul passage : les marques d'abord,
/// le texte en dernier. Une seule marque refusée, et rien n'est copié (`false`) : mieux vaut pas de
/// copie qu'une copie qui partirait toute seule.
pub(crate) fn copier(presse: &mut dyn PressePapiers, texte: &str) -> bool {
    if !presse.ouvrir() {
        return false;
    }
    let zero = 0u32.to_le_bytes();
    let copie = presse.vider()
        && MARQUES.iter().all(|m| presse.poser(Format::Nomme(m), &zero))
        && presse.poser(Format::Texte, &octets_du_presse_papiers(texte));
    if !copie {
        // Rien de ce qui a pu être posé ne reste.
        presse.vider();
    }
    presse.fermer();
    copie
}
