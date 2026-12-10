//! Le vrai disque. La seule porte vers les fichiers : elle n'ouvre que les noms attendus, dans le
//! dossier du logiciel, et jamais à travers un lien.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use journal_commun_coeur::forme::en_tete;
use journal_commun_coeur::tenue::declaration::DECLARATION_MAX;
use journal_commun_coeur::tenue::{Noms, TAILLE_LIMITE};
use windows::Win32::Foundation::ERROR_SHARING_VIOLATION;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE,
};

use super::{Disque, Lu, Ouvert};
use crate::plume::LignePrete;
use crate::sel;

/// Un journal plus gros n'est pas à nous : deux programmes qui ajoutent en même temps le dépassent
/// de quelques lignes au plus.
const JOURNAL_MAX: u64 = TAILLE_LIMITE + 256 * 1024;
/// Le fichier du sel, en octets.
const SEL_MAX: u64 = 64;

/// D'autres programmes peuvent le lire, y écrire, le renommer et l'effacer pendant ce temps.
const PARTAGE: u32 = FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0;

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

    /// Le chemin d'un fichier du journal. Tout ce qui touche à ses fichiers passe par ici.
    fn chemin(&self, nom: &str) -> io::Result<PathBuf> {
        if !self.permis.iter().any(|p| p == nom) {
            return Err(io::Error::new(ErrorKind::InvalidInput, "un nom inattendu"));
        }
        vrai_dossier(&self.dossier)?;
        Ok(self.dossier.join(nom))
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
        lire_chemin(self.chemin(nom), JOURNAL_MAX)
    }

    fn ouvrir(&self, nom: &str) -> io::Result<Box<dyn Ouvert>> {
        let f = ouvrir_fichier(
            OpenOptions::new().append(true).share_mode(PARTAGE),
            &self.chemin(nom)?,
        )?;
        Ok(Box::new(Ajout(f)))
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

    fn dater(&self, nom: &str) -> io::Result<()> {
        let chemin = self.chemin(nom)?;
        let mut comment = OpenOptions::new();
        s_il_existe(
            ouvrir_fichier(comment.append(true).share_mode(PARTAGE), &chemin)
                .and_then(|f| f.set_modified(SystemTime::now())),
        )
    }

    fn depuis(&self, nom: &str) -> Option<Duration> {
        let chemin = self.chemin(nom).ok()?;
        let modifie = fs::symlink_metadata(chemin).ok()?.modified().ok()?;
        Some(modifie.elapsed().unwrap_or_default())
    }

    fn lire_sel(&self) -> Lu {
        let chemin = vrai_dossier(&self.dossier).map(|()| self.dossier.join(sel::FICHIER));
        lire_chemin(chemin, SEL_MAX)
    }

    fn garder_sel(&self, texte: &str) -> io::Result<()> {
        vrai_dossier(&self.dossier)?;
        let (chemin, provisoire) = (
            self.dossier.join(sel::FICHIER),
            self.dossier.join(sel::PROVISOIRE),
        );
        remplacer(&chemin, &provisoire, texte)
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
    let lu = chemin.and_then(|c| {
        let f = ouvrir_fichier(OpenOptions::new().read(true).share_mode(PARTAGE), &c)?;
        let mut octets = Vec::new();
        f.take(max.saturating_add(1)).read_to_end(&mut octets)?;
        Ok(octets)
    });
    match lu {
        Ok(octets) if u64::try_from(octets.len()).is_ok_and(|n| n <= max) => {
            String::from_utf8(octets).map_or(Lu::Illisible, Lu::Texte)
        }
        Ok(_) => Lu::Illisible,
        Err(e) if e.kind() == ErrorKind::NotFound => Lu::Absent,
        Err(_) => Lu::Illisible,
    }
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
