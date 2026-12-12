//! Le vrai disque. La seule porte vers les fichiers : elle n'ouvre que les noms attendus, dans le
//! dossier du logiciel, et jamais à travers un lien.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, UNIX_EPOCH};

use journal_commun_coeur::forme::en_tete;
use journal_commun_coeur::tenue::declaration::DECLARATION_MAX;
use journal_commun_coeur::tenue::{self, Noms, Raccord, TAILLE_LIMITE};
use windows::Win32::Foundation::ERROR_SHARING_VIOLATION;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE,
};

use super::{ADOPTE, ADOPTE_PROVISOIRE, Disque, Lu, Ouvert};
use crate::plume::LignePrete;
use crate::sel;

/// Un journal plus gros n'est pas à nous : deux programmes qui ajoutent en même temps le dépassent
/// de quelques lignes au plus.
const JOURNAL_MAX: u64 = TAILLE_LIMITE + 256 * 1024;
/// Le fichier du sel, en octets.
const SEL_MAX: u64 = 64;

/// D'autres programmes peuvent le lire, y écrire, le renommer et l'effacer pendant ce temps.
const PARTAGE: u32 = FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0;

/// De même, sauf y écrire.
const SEUL_A_ECRIRE: u32 = FILE_SHARE_READ.0 | FILE_SHARE_DELETE.0;

/// Un fichier n'est tenu seul que le temps d'écrire sa première ligne : on réessaie, une
/// seconde en tout (c'est le fil « journal » qui attend, pas le logiciel).
const ESSAIS: u32 = 200;
const ENTRE_DEUX: Duration = Duration::from_millis(5);

/// Le disque de ce PC.
pub(crate) struct VraiDisque {
    dossier: PathBuf,
    permis: Vec<String>,
    /// Le chemin complet du journal.
    journal: Option<String>,
    /// Le fichier de la déclaration.
    declaration: Option<PathBuf>,
}

impl VraiDisque {
    pub(crate) fn new(dossier: PathBuf, noms: &Noms, declaration: Option<PathBuf>) -> Self {
        let mut permis = vec![noms.journal().to_string(), noms.ancien(), noms.detaille()];
        permis.extend(noms.copies().iter().cloned());
        Self {
            journal: dossier.join(noms.journal()).to_str().map(str::to_string),
            dossier,
            permis,
            declaration,
        }
    }

    /// Le chemin d'un fichier du journal (le journal, ses copies, l'ancien, le détaillé) : aucun
    /// autre nom ne passe, et jamais à travers un dossier qui est un lien. Les petits fichiers à
    /// part ne passent pas par ici : le sel et l'adoption, par [`VraiDisque::garder`] et leurs
    /// propres lectures ; la déclaration, par [`VraiDisque::declaration`].
    fn chemin(&self, nom: &str) -> io::Result<PathBuf> {
        if !self.permis.iter().any(|p| p == nom) {
            return Err(io::Error::new(ErrorKind::InvalidInput, "un nom inattendu"));
        }
        vrai_dossier(&self.dossier)?;
        Ok(self.dossier.join(nom))
    }

    /// Remplace d'un coup un petit fichier du dossier.
    fn garder(&self, nom: &str, provisoire: &str, texte: &str) -> io::Result<()> {
        vrai_dossier(&self.dossier)?;
        let (chemin, provisoire) = (self.dossier.join(nom), self.dossier.join(provisoire));
        remplacer(&chemin, &provisoire, texte)
    }

    /// Le fichier de la déclaration.
    fn declaration(&self) -> io::Result<&Path> {
        let chemin = self
            .declaration
            .as_deref()
            .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "pas de déclaration"))?;
        vrai_dossier(chemin.parent().unwrap_or(chemin))?;
        Ok(chemin)
    }
}

impl Disque for VraiDisque {
    fn lire(&self, nom: &str) -> Lu {
        match lire_octets(self.chemin(nom), JOURNAL_MAX) {
            Ok(octets) => texte_du_journal(&octets),
            Err(lu) => lu,
        }
    }

    fn ouvrir(&self, nom: &str) -> io::Result<Box<dyn Ouvert>> {
        let f = ouvrir_fichier(
            OpenOptions::new().read(true).append(true).share_mode(PARTAGE),
            &self.chemin(nom)?,
        )?;
        Ok(Box::new(Ajout(f)))
    }

    fn reprendre(&self, nom: &str, logiciel: &'static str) -> io::Result<()> {
        let chemin = self.chemin(nom)?;
        let mut comment = OpenOptions::new();
        let mut f = ouvrir_fichier(comment.read(true).append(true).share_mode(PARTAGE), &chemin)?;
        match juger_la_fin(&f, logiciel)? {
            Raccord::Continuer => return Ok(()),
            Raccord::Finir => return f.write_all(b"\n"),
            Raccord::Couper(_) => drop(f),
        }
        // Seul à y écrire : ce qu'un autre ajouterait entre-temps partirait avec la fin abîmée.
        let mut comment = OpenOptions::new();
        let f = ouvrir_fichier(comment.read(true).write(true).share_mode(SEUL_A_ECRIRE), &chemin)?;
        match juger_la_fin(&f, logiciel)? {
            Raccord::Couper(taille) => f.set_len(taille),
            Raccord::Continuer | Raccord::Finir => Ok(()),
        }
    }

    fn commencer(&self, nom: &str, logiciel: &'static str) -> io::Result<()> {
        let chemin = self.chemin(nom)?;
        fs::create_dir_all(&self.dossier)?;
        // Seul à le tenir : deux lancements n'écrivent pas deux premières lignes, et personne
        // n'écrit avant la nôtre.
        let mut f = ouvrir_fichier(
            OpenOptions::new().append(true).create(true).share_mode(0),
            &chemin,
        )?;
        if f.metadata()?.len() > 0 {
            return Ok(());
        }
        f.write_all(format!("{}\n", en_tete(logiciel)).as_bytes())
    }

    fn effacer(&self, nom: &str) -> io::Result<()> {
        // Un lien s'efface lui-même, pas ce qu'il désigne.
        s_il_existe(fs::remove_file(self.chemin(nom)?))
    }

    fn renommer(&self, de: &str, vers: &str) -> io::Result<()> {
        // De même : un lien est renommé, pas suivi.
        s_il_existe(fs::rename(self.chemin(de)?, self.chemin(vers)?))
    }

    fn dater(&self, nom: &str, secondes: u64) -> io::Result<()> {
        let chemin = self.chemin(nom)?;
        let quand = UNIX_EPOCH
            .checked_add(Duration::from_secs(secondes))
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "une date impossible"))?;
        let mut comment = OpenOptions::new();
        s_il_existe(
            ouvrir_fichier(comment.append(true).share_mode(PARTAGE), &chemin)
                .and_then(|f| f.set_modified(quand)),
        )
    }

    fn depuis(&self, nom: &str, maintenant: u64) -> Option<Duration> {
        let chemin = self.chemin(nom).ok()?;
        let modifie = fs::symlink_metadata(chemin).ok()?.modified().ok()?;
        // Une date à venir (l'horloge a reculé) compte pour maintenant.
        let date = modifie.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Some(Duration::from_secs(maintenant.saturating_sub(date)))
    }

    fn lire_sel(&self) -> Lu {
        let chemin = vrai_dossier(&self.dossier).map(|()| self.dossier.join(sel::FICHIER));
        lire_chemin(chemin, SEL_MAX)
    }

    fn creer_sel(&self, texte: &str) -> io::Result<()> {
        vrai_dossier(&self.dossier)?;
        fs::create_dir_all(&self.dossier)?;
        // `create_new` refuse ce qui existe déjà, un lien compris. Tenu seul le temps de l'écrire :
        // qui le lit en même temps attend son tour (`patiemment`), et ne le voit jamais à moitié.
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(self.dossier.join(sel::FICHIER))?;
        f.write_all(texte.as_bytes())
    }

    fn garder_sel(&self, texte: &str) -> io::Result<()> {
        self.garder(sel::FICHIER, sel::PROVISOIRE, texte)
    }

    fn adopte(&self) -> bool {
        fs::symlink_metadata(self.dossier.join(ADOPTE)).is_ok_and(|m| m.is_file())
    }

    fn adopter(&self) -> io::Result<()> {
        self.garder(ADOPTE, ADOPTE_PROVISOIRE, "adopté 1\n")
    }

    fn lire_declaration(&self) -> Lu {
        let max = u64::try_from(DECLARATION_MAX).unwrap_or(u64::MAX);
        lire_chemin(self.declaration().map(Path::to_path_buf), max)
    }

    fn poser_declaration(&self, texte: &str) -> io::Result<()> {
        let chemin = self.declaration()?;
        remplacer(chemin, &chemin.with_extension("json-neuf"), texte)
    }

    fn retirer_declaration(&self) -> io::Result<()> {
        s_il_existe(fs::remove_file(self.declaration()?))
    }

    fn chemin_du_journal(&self) -> Option<&str> {
        self.journal.as_deref()
    }
}

/// Un fichier ouvert « en ajout » : chaque écriture va à la fin, même si un autre programme y
/// écrit aussi.
struct Ajout(File);

impl Ouvert for Ajout {
    fn taille(&self) -> io::Result<u64> {
        Ok(self.0.metadata()?.len())
    }

    fn bien_fini(&self) -> io::Result<bool> {
        bien_fini(&self.0)
    }

    fn ajouter(&mut self, ligne: &LignePrete) -> io::Result<()> {
        self.0.write_all(ligne.octets())
    }
}

/// Refuse un dossier qui est un lien ; pas encore là, il sera créé.
fn vrai_dossier(dossier: &Path) -> io::Result<()> {
    match fs::symlink_metadata(dossier) {
        Ok(m) => pas_un_lien(&m),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Refuse un lien, un point de jonction, ou un fichier gardé en ligne.
fn pas_un_lien(m: &fs::Metadata) -> io::Result<()> {
    if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 {
        Ok(())
    } else {
        Err(io::Error::new(ErrorKind::PermissionDenied, "un lien"))
    }
}

/// Ouvre un vrai fichier. Un lien s'ouvre lui-même, et se voit une fois ouvert : personne ne peut
/// le poser entre le contrôle et l'ouverture.
fn ouvrir_fichier(comment: &mut OpenOptions, chemin: &Path) -> io::Result<File> {
    let comment = comment.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
    let f = patiemment(|| comment.open(chemin))?;
    let m = f.metadata()?;
    pas_un_lien(&m)?;
    if m.is_file() {
        Ok(f)
    } else {
        Err(io::Error::new(ErrorKind::InvalidInput, "pas un fichier"))
    }
}

/// Réessaie un court moment tant qu'un autre programme tient le fichier seul.
fn patiemment<T>(mut faire: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let tenu = Some(ERROR_SHARING_VIOLATION.0.cast_signed());
    for _ in 1..ESSAIS {
        match faire() {
            Err(e) if e.raw_os_error() == tenu => sleep(ENTRE_DEUX),
            fait => return fait,
        }
    }
    faire()
}

/// Un fichier absent : il n'y avait rien à faire.
fn s_il_existe(fait: io::Result<()>) -> io::Result<()> {
    match fait {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        fait => fait,
    }
}

/// Le texte d'un fichier de `max` octets au plus.
fn lire_chemin(chemin: io::Result<PathBuf>, max: u64) -> Lu {
    match lire_octets(chemin, max) {
        Ok(octets) => String::from_utf8(octets).map_or(Lu::Etranger, Lu::Texte),
        Err(lu) => lu,
    }
}

/// Le texte d'un journal : une coupure de courant a pu mettre n'importe quoi dans sa dernière ligne,
/// celle qui n'a pas de fin.
fn texte_du_journal(octets: &[u8]) -> Lu {
    let fin = octets.iter().rposition(|o| *o == b'\n').map_or(0, |n| n + 1);
    let Some((entieres, reste)) = octets.split_at_checked(fin) else {
        return Lu::Etranger;
    };
    match std::str::from_utf8(entieres) {
        Ok(texte) => Lu::Texte(format!("{texte}{}", String::from_utf8_lossy(reste))),
        Err(_) => Lu::Etranger,
    }
}

/// Les octets d'un fichier, `max` au plus ; sinon, pourquoi pas (jamais [`Lu::Texte`]).
fn lire_octets(chemin: io::Result<PathBuf>, max: u64) -> Result<Vec<u8>, Lu> {
    let Ok(chemin) = chemin else {
        return Err(Lu::Illisible);
    };
    let mut comment = OpenOptions::new();
    let lu = ouvrir_fichier(comment.read(true).share_mode(PARTAGE), &chemin);
    match lu.and_then(|f| lire_fichier(&f, max)) {
        Ok(Some(octets)) => Ok(octets),
        Ok(None) => Err(Lu::Etranger),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(Lu::Absent),
        Err(_) => Err(match fs::symlink_metadata(&chemin) {
            Ok(m) if !m.is_file() || pas_un_lien(&m).is_err() => Lu::Etranger,
            Ok(_) | Err(_) => Lu::Illisible,
        }),
    }
}

/// Le contenu d'un fichier ouvert ; `None` : plus de `max` octets.
fn lire_fichier(mut f: &File, max: u64) -> io::Result<Option<Vec<u8>>> {
    let mut octets = Vec::new();
    f.seek(SeekFrom::Start(0))?;
    f.take(max.saturating_add(1)).read_to_end(&mut octets)?;
    let entier = u64::try_from(octets.len()).is_ok_and(|n| n <= max);
    Ok(entier.then_some(octets))
}

/// Sa dernière ligne a-t-elle sa fin ?
fn bien_fini(f: &File) -> io::Result<bool> {
    let Some(dernier) = f.metadata()?.len().checked_sub(1) else {
        return Ok(true);
    };
    let mut octet = [0];
    f.seek_read(&mut octet, dernier)?;
    Ok(octet == *b"\n")
}

/// Comment reprendre ce fichier.
fn juger_la_fin(f: &File, logiciel: &'static str) -> io::Result<Raccord> {
    if bien_fini(f)? {
        return Ok(Raccord::Continuer);
    }
    let octets = lire_fichier(f, JOURNAL_MAX)?;
    // Trop gros : il n'est pas à nous.
    Ok(octets.map_or(Raccord::Finir, |o| tenue::reprendre(&o, logiciel)))
}

/// Remplace un petit fichier d'un coup : un provisoire neuf, puis renommé.
fn remplacer(chemin: &Path, provisoire: &Path, texte: &str) -> io::Result<()> {
    if let Some(dossier) = chemin.parent() {
        fs::create_dir_all(dossier)?;
    }
    s_il_existe(fs::remove_file(provisoire))?;
    // `create_new` refuse ce qui existe déjà : il ne suit donc aucun lien.
    let mut f = OpenOptions::new().write(true).create_new(true).open(provisoire)?;
    f.write_all(texte.as_bytes())?;
    drop(f);
    fs::rename(provisoire, chemin)
}
