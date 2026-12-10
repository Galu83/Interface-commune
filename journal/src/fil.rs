//! Lancer un fil, à un seul endroit.

use std::io;
use std::thread::Builder;

/// Lance un fil qu'on n'attend pas. Ce qu'il fait rattrape lui-même ses plantages.
pub(crate) fn lancer(nom: &str, faire: impl FnOnce() + Send + 'static) -> io::Result<()> {
    Builder::new().name(nom.to_string()).spawn(faire).map(drop)
}
