//! Le dossier des essais du dépôt, `.local/essais/` (ignoré par Git) : trouvé à l'exécution par
//! `CARGO_MANIFEST_DIR`, que cargo pose, jamais gravé dans l'exe ; jamais le dossier temporaire
//! du PC. Le seul endroit qui le dit : les essais (`src/`, `tests/`) et les exemples le prennent
//! ici.

use std::path::PathBuf;

/// `.local/essais/<nom>` du dépôt (sous le dossier courant si cargo n'a pas dit où est le
/// dépôt). Rien n'est créé.
pub fn dossier_des_essais(nom: &str) -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
        .join(".local")
        .join("essais")
        .join(nom)
}
