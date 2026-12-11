//! Les fenêtres ouvertes, rangées par leur clé ([`Registre`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::fenetre::Fenetre;

pub(super) type Partagee = Arc<Mutex<Fenetre>>;

#[derive(Default)]
pub(super) struct Registre {
    pub(super) fenetres: BTreeMap<String, Partagee>,
}
