//! Le seul endroit des bords où un résultat est lâché sans être lu.

/// Lâche `resultat` tout de suite, sans rien en faire, et oblige à dire `pourquoi` : un appel à
/// Windows dont l'échec ne change rien, un fil ou une fenêtre qui n'attend plus… Une erreur qui
/// compte ne passe pas par ici : elle est traitée, ou notée au journal (`crate::sonde::noter`).
#[inline]
pub(crate) fn ignorer<T>(resultat: T, pourquoi: &'static str) {
    let (_, _) = (resultat, pourquoi);
}
