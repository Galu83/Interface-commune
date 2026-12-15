//! Le vrai disque, dans un dossier d'essai : fichiers tenus ailleurs, liens, noms inattendus.
//!
//! Le dossier d'essai porte le nom de la session : aucun chemin ne s'affiche.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use journal_commun_coeur::nettoyage::{Caches, nettoyer};
use journal_commun_coeur::tenue::{Noms, TAILLE_LIMITE, declaration, tourner};
use journal_commun_coeur::{Heure, NiveauDeLigne, Sel};

use super::outils::{ANCIEN, COPIES, EN_TETE, JOURNAL, LOGICIEL, LONGTEMPS, lancer};
use crate::bord::{Bord, BordWindows, formes};
use crate::disque::{Disque, Lu, VraiDisque};
use crate::plume::{Cahier, Note, Plume, RAFALE};

/// Un dossier d'essai neuf, effacé à la fin. Il est pris dans le dossier de compilation (son
/// `tmp`, comme `CARGO_TARGET_TMPDIR`, que cargo ne donne qu'aux essais de `tests/`) : rien ne
/// reste dans le dépôt, même si un essai s'arrête avant d'avoir rangé.
struct Dossier(PathBuf);

impl Dossier {
    fn new(nom: &str) -> Self {
        // `<compilation>/debug/deps/journal_commun-….exe`.
        let exe = std::env::current_exe().unwrap();
        let compilation = exe.ancestors().nth(3).unwrap();
        // Sans « / » : avec un « / », et sans espace dans le chemin, `mklink` croit lire une
        // option.
        let compilation = PathBuf::from(compilation.to_str().unwrap().replace('/', "\\"));
        let essais = compilation.join("tmp").join("journal");
        let d = essais.join(format!("{nom}-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        Self(d)
    }

    fn texte(&self, nom: &str) -> Option<String> {
        fs::read_to_string(self.0.join(nom)).ok()
    }

    fn poser(&self, nom: &str, texte: &str) {
        fs::write(self.0.join(nom), texte).unwrap();
    }

    fn disque(&self) -> VraiDisque {
        self.disque_dans(&self.0)
    }

    fn disque_dans(&self, dossier: &Path) -> VraiDisque {
        let declaration = self.0.join(declaration::DOSSIER).join("essai.json");
        VraiDisque::new(dossier.to_path_buf(), &noms(), Some(declaration))
    }
}

impl Drop for Dossier {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}

fn noms() -> Noms {
    Noms::new(JOURNAL, COPIES)
}

fn plume(d: &Dossier) -> Plume {
    Plume::new(
        Arc::new(d.disque()),
        Arc::new(BordWindows::new()),
        LOGICIEL,
        noms(),
    )
}

/// Écrit une ligne ; l'a-t-il pu ?
fn ecrire(p: &mut Plume, dit: &str) -> bool {
    let note = Note {
        heure: Heure::INCONNUE,
        niveau: NiveauDeLigne::Info,
        auteur: "essai",
        message: &nettoyer(dit, &Caches::default(), &Sel::new([0; 16])),
    };
    p.ecrire(Cahier::Ordinaire, false, &note)
}

/// Un point de jonction : le lien qu'un programme ordinaire a le droit de créer. `mklink` rend la
/// main tout de suite ; il s'attend quand même `LONGTEMPS` au plus, en regardant sa fin
/// (`try_wait`), puis il est arrêté par son handle (`Child::kill`) et l'essai échoue en le disant.
fn jonction(lien: &Path, cible: &Path) {
    let mut mklink = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(lien)
        .arg(cible)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let depart = Instant::now();
    let fait = loop {
        if let Some(fait) = mklink.try_wait().unwrap() {
            break fait;
        }
        if depart.elapsed() > LONGTEMPS {
            mklink.kill().and_then(|()| mklink.wait()).unwrap_or_default();
            panic!("le point de jonction n'est pas fait en {LONGTEMPS:?} : `mklink` est arrêté");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(fait.success());
}

/// Un lien vers un fichier ; `false` si Windows le refuse à ce compte (il faut le mode
/// développeur).
fn lien(lien: &Path, cible: &Path) -> bool {
    std::os::windows::fs::symlink_file(cible, lien).is_ok()
}

/// Une seule première ligne, même quand plusieurs commencent en même temps.
#[test]
fn une_seule_premiere_ligne() {
    for tour in 0..20 {
        let d = Arc::new(Dossier::new(&format!("premiere-{tour}")));
        let depart = Arc::new(Barrier::new(4));
        let fils = [(); 4].map(|()| {
            let (d, depart) = (Arc::clone(&d), Arc::clone(&depart));
            lancer(move || {
                let mut p = plume(&d);
                depart.wait();
                assert!(ecrire(&mut p, "un"));
            })
        });
        for fil in fils {
            fil.finir("une première ligne");
        }
        let texte = d.texte(JOURNAL).unwrap();
        assert!(texte.starts_with(EN_TETE) && texte.matches("format 1").count() == 1);
        assert_eq!(texte.lines().count(), 5);
    }
}

/// Un fichier vide (un lancement coupé net) reçoit sa première ligne.
#[test]
fn un_fichier_vide_se_commence() {
    let d = Dossier::new("vide");
    d.poser(JOURNAL, "");
    assert!(ecrire(&mut plume(&d), "un"));
    assert!(d.texte(JOURNAL).unwrap().starts_with(EN_TETE));
}

/// Le dossier n'existe pas encore : il est créé.
#[test]
fn le_dossier_absent_est_cree() {
    let d = Dossier::new("absent");
    fs::remove_dir_all(&d.0).unwrap();
    assert!(ecrire(&mut plume(&d), "un"));
    assert!(d.texte(JOURNAL).is_some());
}

/// Pendant qu'un autre programme tient le journal ouvert (comme nous, ou comme un lecteur
/// ordinaire de Rust), il tourne et s'efface quand même.
#[test]
fn le_journal_tourne_meme_tenu_ailleurs() {
    let d = Dossier::new("tenu");
    let mut p = plume(&d);
    assert!(ecrire(&mut p, "un"));
    d.poser(COPIES[0], "la copie d'avant");
    let lecteur = fs::File::open(d.0.join(JOURNAL)).unwrap();
    let copie = fs::File::open(d.0.join(COPIES[0])).unwrap();
    let mut second = OpenOptions::new().append(true).open(d.0.join(JOURNAL)).unwrap();
    assert!(p.appliquer(tourner(&noms())));
    second.write_all(b"deux\n").unwrap();
    assert!(d.texte(COPIES[0]).unwrap().ends_with("[INFO] essai : un\ndeux\n"));
    assert_eq!(d.texte(COPIES[1]).as_deref(), Some("la copie d'avant"));
    assert_eq!(d.texte(JOURNAL).as_deref(), Some(EN_TETE));
    assert!(d.disque().effacer(COPIES[0]).is_ok());
    assert_eq!(d.texte(COPIES[0]), None);
    drop((lecteur, copie, second));
}

/// Celui sous les pieds de qui le journal a tourné n'écrit pas dans la copie pour toujours.
#[test]
fn qui_tient_l_ancien_fichier_passe_au_neuf() {
    let d = Dossier::new("pieds");
    let (mut un, mut deux) = (plume(&d), plume(&d));
    assert!(ecrire(&mut deux, "deux"));
    assert!(un.appliquer(tourner(&noms())));
    for _ in 0..RAFALE + 5 {
        assert!(ecrire(&mut deux, "deux"));
    }
    let lignes = |nom| d.texte(nom).unwrap().lines().count();
    assert_eq!(lignes(COPIES[0]), 1 + RAFALE as usize);
    assert_eq!(lignes(JOURNAL), 1 + 6);
}

/// Un fichier que l'autre tient seul un instant : on l'attend.
#[test]
fn un_fichier_tenu_seul_un_instant_s_attend() {
    let d = Dossier::new("seul");
    assert!(ecrire(&mut plume(&d), "un"));
    let chemin = d.0.join(JOURNAL);
    let seul = OpenOptions::new().read(true).share_mode(0).open(&chemin).unwrap();
    let fil = lancer(move || {
        std::thread::sleep(std::time::Duration::from_millis(30));
        drop(seul);
    });
    assert!(ecrire(&mut plume(&d), "deux"));
    fil.finir("le fichier lâché");
}

/// Aucun nom hors de la liste, quoi qu'on demande.
#[test]
fn un_nom_inattendu_est_refuse() {
    let d = Dossier::new("inattendu");
    let disque = d.disque();
    d.poser("autre.txt", "à quelqu'un d'autre");
    for nom in ["autre.txt", "..\\autre.txt", "journal-sel", "", "ESSAI.LOG"] {
        assert!(disque.effacer(nom).is_err(), "{nom}");
        assert!(disque.commencer(nom, LOGICIEL).is_err(), "{nom}");
        assert!(disque.ouvrir(nom).is_err(), "{nom}");
        assert!(disque.renommer(nom, JOURNAL).is_err(), "{nom}");
        assert!(disque.renommer(JOURNAL, nom).is_err(), "{nom}");
        assert!(disque.dater(nom, 0).is_err(), "{nom}");
        assert!(matches!(disque.lire(nom), Lu::Illisible), "{nom}");
    }
    assert!(d.texte("autre.txt").is_some());
}

/// Le dossier du logiciel est un point de jonction : rien ne s'écrit ni ne s'efface là où il
/// mène.
#[test]
fn rien_a_travers_un_dossier_qui_est_un_lien() {
    let d = Dossier::new("jonction");
    let cible = d.0.join("ailleurs");
    fs::create_dir(&cible).unwrap();
    for nom in [JOURNAL, COPIES[0], ANCIEN, "journal-sel"] {
        fs::write(cible.join(nom), "à quelqu'un d'autre").unwrap();
    }
    let porte = d.0.join("porte");
    jonction(&porte, &cible);
    let disque = Arc::new(d.disque_dans(&porte));
    let bord = Arc::new(BordWindows::new());
    let mut p = Plume::new(Arc::<VraiDisque>::clone(&disque), bord, LOGICIEL, noms());
    assert!(!ecrire(&mut p, "un"));
    assert!(!p.appliquer(tourner(&noms())));
    assert!(!p.appliquer(journal_commun_coeur::tenue::effacer(&noms())));
    assert!(matches!(disque.lire(JOURNAL), Lu::Illisible));
    assert!(matches!(disque.lire_sel(), Lu::Illisible));
    assert!(disque.garder_sel("sel").is_err());
    assert!(disque.creer_sel("sel").is_err());
    let la: Vec<String> = fs::read_dir(&cible)
        .unwrap()
        .map(|e| fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert_eq!(la, ["à quelqu'un d'autre"; 4]);
}

/// Le dossier des déclarations aussi.
#[test]
fn aucune_declaration_a_travers_un_lien() {
    let d = Dossier::new("jonction-declaration");
    let cible = d.0.join("ailleurs");
    fs::create_dir(&cible).unwrap();
    fs::write(cible.join("essai.json"), "à quelqu'un d'autre").unwrap();
    jonction(&d.0.join(declaration::DOSSIER), &cible);
    let disque = d.disque();
    assert!(disque.poser_declaration("x").is_err());
    assert!(disque.retirer_declaration().is_err());
    assert!(matches!(disque.lire_declaration(), Lu::Illisible));
    assert_eq!(
        fs::read_to_string(cible.join("essai.json")).unwrap(),
        "à quelqu'un d'autre"
    );
}

/// Le journal lui-même est un lien : il n'est ni lu ni écrit, et c'est le lien qu'on met de côté ou
/// qu'on efface.
#[test]
fn rien_a_travers_un_journal_qui_est_un_lien() {
    let d = Dossier::new("lien");
    let cible = d.0.join("ailleurs.txt");
    fs::write(&cible, EN_TETE).unwrap();
    let journal = d.0.join(JOURNAL);
    if !lien(&journal, &cible) {
        // Windows ne laisse pas ce compte créer un lien vers un fichier : une jonction à la même
        // place, qui ne s'ouvre pas non plus.
        fs::remove_file(&cible).unwrap();
        fs::create_dir(&cible).unwrap();
        jonction(&journal, &cible);
        assert!(!ecrire(&mut plume(&d), "un"));
        assert!(matches!(d.disque().lire(JOURNAL), Lu::Etranger));
        return;
    }
    let disque = d.disque();
    assert!(!ecrire(&mut plume(&d), "un"));
    assert!(disque.commencer(JOURNAL, LOGICIEL).is_err());
    assert!(matches!(disque.lire(JOURNAL), Lu::Etranger));
    assert!(disque.dater(JOURNAL, 0).is_err());
    assert!(disque.renommer(JOURNAL, ANCIEN).is_ok());
    assert!(ecrire(&mut plume(&d), "un"));
    assert!(disque.effacer(ANCIEN).is_ok());
    assert_eq!(fs::read_to_string(&cible).unwrap(), EN_TETE);
    assert_eq!(d.texte(ANCIEN), None);
}

/// Le sel et la déclaration se remplacent d'un coup, même si un essai d'avant a été coupé net.
#[test]
fn le_sel_et_la_declaration_se_remplacent() {
    let d = Dossier::new("remplacer");
    let disque = d.disque();
    let lu = |l: Lu| match l {
        Lu::Texte(t) => Some(t),
        Lu::Absent | Lu::Etranger | Lu::Illisible => None,
    };
    assert!(matches!(disque.lire_sel(), Lu::Absent));
    assert!(matches!(disque.lire_declaration(), Lu::Absent));
    assert!(disque.retirer_declaration().is_ok());
    d.poser("journal-sel-neuf", "un reste");
    for texte in ["un", "deux"] {
        disque.garder_sel(texte).unwrap();
        disque.poser_declaration(texte).unwrap();
        assert_eq!(lu(disque.lire_sel()).as_deref(), Some(texte));
        assert_eq!(lu(disque.lire_declaration()).as_deref(), Some(texte));
    }
    let reste = fs::read_dir(d.0.join(declaration::DOSSIER)).unwrap().count();
    assert_eq!((reste, d.texte("journal-sel-neuf")), (1, None));
    disque.retirer_declaration().unwrap();
    assert!(matches!(disque.lire_declaration(), Lu::Absent));
}

/// Deux lancements créent le sel en même temps : un seul le crée, et chacun relit celui-là, entier.
/// Sans quoi chacun garderait le sien pour ce lancement, et le dirait au journal.
#[test]
fn deux_lancements_creent_le_meme_sel() {
    let d = Dossier::new("sel-a-deux");
    let lu = |l: Lu| match l {
        Lu::Texte(t) => Some(t),
        Lu::Absent | Lu::Etranger | Lu::Illisible => None,
    };
    for tour in 0..50 {
        fs::remove_file(d.0.join("journal-sel")).unwrap_or_default();
        let depart = Arc::new(Barrier::new(2));
        let fils = ["un", "deux"].map(|qui| {
            let (depart, disque) = (Arc::clone(&depart), d.disque());
            lancer(move || {
                depart.wait();
                let cree = disque.creer_sel(&format!("{qui} {tour}")).is_ok();
                (cree, lu(disque.lire_sel()))
            })
        });
        let lus: Vec<(bool, Option<String>)> = fils.map(|f| f.finir("un lancement")).to_vec();
        assert_eq!(lus.iter().filter(|(cree, _)| *cree).count(), 1, "tour {tour}");
        assert_eq!(lus[0].1, lus[1].1, "tour {tour}");
        assert!(
            lus[0]
                .1
                .as_deref()
                .is_some_and(|t| t.ends_with(&format!(" {tour}")))
        );
    }
    // Il ne remplace jamais celui qui est là.
    assert!(d.disque().creer_sel("autre").is_err());
}

/// Un fichier trop gros, ou qui n'est pas du texte, n'est pas à nous.
#[test]
fn un_fichier_abime_est_etranger() {
    let d = Dossier::new("abime");
    let disque = d.disque();
    d.poser("journal-sel", &"x".repeat(65));
    assert!(matches!(disque.lire_sel(), Lu::Etranger));
    d.poser(JOURNAL, &"x".repeat(3 * 1024 * 1024));
    assert!(matches!(disque.lire(JOURNAL), Lu::Etranger));
    // Un peu plus que sa taille limite : deux programmes qui ajoutent en même temps.
    let depasse = usize::try_from(TAILLE_LIMITE).unwrap() + 100 * 1024;
    d.poser(JOURNAL, &format!("{EN_TETE}{}", "x\n".repeat(depasse / 2)));
    assert!(matches!(disque.lire(JOURNAL), Lu::Texte(_)));
    fs::write(d.0.join(JOURNAL), [0xFF, 0xFE, b'a', b'\n']).unwrap();
    assert!(matches!(disque.lire(JOURNAL), Lu::Etranger));
    fs::write(d.0.join(JOURNAL), [b'a', 0xFF, b'\n']).unwrap();
    assert!(matches!(disque.lire(JOURNAL), Lu::Etranger));
    // Sauf dans une dernière ligne sans fin, qu'une coupure de courant a pu abîmer.
    fs::write(d.0.join(JOURNAL), [b'a', b'\n', 0xFF, 0xFE]).unwrap();
    assert!(matches!(disque.lire(JOURNAL), Lu::Texte(t) if t.starts_with("a\n")));
    // Un dossier à sa place n'est pas à nous non plus.
    fs::remove_file(d.0.join(JOURNAL)).unwrap();
    fs::create_dir(d.0.join(JOURNAL)).unwrap();
    assert!(matches!(disque.lire(JOURNAL), Lu::Etranger));
}

/// Un fichier qu'un autre programme tient seul : illisible pour l'instant, pas inconnu.
#[test]
fn un_fichier_tenu_seul_est_illisible() {
    let d = Dossier::new("tenu-seul");
    d.poser(JOURNAL, EN_TETE);
    let comment = &mut OpenOptions::new();
    let seul = comment.read(true).share_mode(0).open(d.0.join(JOURNAL)).unwrap();
    assert!(matches!(d.disque().lire(JOURNAL), Lu::Illisible));
    drop(seul);
    assert!(matches!(d.disque().lire(JOURNAL), Lu::Texte(_)));
}

/// Effacer ou renommer un fichier absent ne fait rien ; un fichier tenu sans le permettre refuse.
#[test]
fn effacer_ou_renommer_un_fichier_tenu_est_refuse() {
    let d = Dossier::new("efface-tenu");
    let disque = d.disque();
    assert!(disque.effacer(JOURNAL).is_ok());
    assert!(disque.renommer(JOURNAL, COPIES[0]).is_ok());
    d.poser(JOURNAL, EN_TETE);
    let comment = &mut OpenOptions::new();
    let tenu = comment.read(true).share_mode(1).open(d.0.join(JOURNAL)).unwrap();
    assert!(disque.effacer(JOURNAL).is_err());
    assert!(disque.renommer(JOURNAL, COPIES[0]).is_err());
    drop(tenu);
    assert!(disque.effacer(JOURNAL).is_ok());
    assert_eq!(d.texte(JOURNAL), None);
}

/// Une fin de fichier abîmée est retirée, si personne d'autre n'y écrit ; celle d'un fichier qui
/// n'est pas à nous est finie.
#[test]
fn une_fin_abimee_se_reprend() {
    let d = Dossier::new("fin");
    let mut abime = format!("{EN_TETE}x\n2001-02").into_bytes();
    abime.extend([0xC3, 0, 0]);
    fs::write(d.0.join(JOURNAL), &abime).unwrap();
    let autre = OpenOptions::new().append(true).open(d.0.join(JOURNAL)).unwrap();
    assert!(!ecrire(&mut plume(&d), "un"), "un autre y écrit");
    assert!(fs::read(d.0.join(JOURNAL)).unwrap() == abime);
    drop(autre);
    // Qui ne fait que le lire n'empêche pas de la retirer.
    let lecteur = OpenOptions::new().read(true).open(d.0.join(JOURNAL)).unwrap();
    assert!(ecrire(&mut plume(&d), "un"));
    drop(lecteur);
    let texte = d.texte(JOURNAL).unwrap();
    let suite = texte.strip_prefix(&format!("{EN_TETE}x\n")).unwrap();
    assert!(suite.ends_with("[INFO] essai : un\n") && suite.lines().count() == 1);

    fs::write(d.0.join(JOURNAL), [0; 4096]).unwrap();
    assert!(ecrire(&mut plume(&d), "un"));
    assert!(d.texte(JOURNAL).unwrap().starts_with(EN_TETE));

    let gros = "x".repeat(3 * 1024 * 1024);
    for etranger in ["une ligne", &gros] {
        d.poser(JOURNAL, etranger);
        d.disque().reprendre(JOURNAL, LOGICIEL).unwrap();
        assert!(d.texte(JOURNAL) == Some(format!("{etranger}\n")));
        d.disque().reprendre(JOURNAL, LOGICIEL).unwrap();
        assert!(d.texte(JOURNAL) == Some(format!("{etranger}\n")));
    }
}

/// L'adoption se note dans un fichier.
#[test]
fn l_adoption_se_note() {
    let d = Dossier::new("adoption");
    let disque = d.disque();
    assert!(!disque.adopte());
    disque.adopter().unwrap();
    assert!(disque.adopte());
    assert!(d.texte("journal-adopte").is_some());
}

/// Le temps écoulé depuis la mise de côté, aux dates que donne le bord.
#[test]
fn un_fichier_date_est_de_maintenant() {
    let d = Dossier::new("date");
    let disque = d.disque();
    let jour = 24 * 3600;
    let maintenant = BordWindows::new().secondes();
    assert!(disque.depuis(ANCIEN, maintenant).is_none());
    assert!(disque.dater(ANCIEN, maintenant).is_ok());
    d.poser(ANCIEN, "x");
    let vieux = std::time::SystemTime::now() - std::time::Duration::from_secs(90 * jour);
    let f = OpenOptions::new().append(true).open(d.0.join(ANCIEN)).unwrap();
    f.set_modified(vieux).unwrap();
    drop(f);
    assert!(disque.depuis(ANCIEN, maintenant).unwrap().as_secs() > 89 * jour);
    disque.dater(ANCIEN, maintenant).unwrap();
    assert!(disque.depuis(ANCIEN, maintenant).unwrap().as_secs() < jour);
    // Seules comptent les dates données ; une date à venir (l'horloge a reculé) compte pour
    // maintenant.
    let un_mois = std::time::Duration::from_secs(30 * jour);
    assert_eq!(disque.depuis(ANCIEN, maintenant + 30 * jour), Some(un_mois));
    assert_eq!(
        disque.depuis(ANCIEN, maintenant - jour),
        Some(std::time::Duration::ZERO)
    );
}

/// Un dossier du profil qui est un lien se cache aussi sous son vrai chemin.
#[test]
fn un_dossier_se_cache_sous_tous_ses_chemins() {
    let d = Dossier::new("formes");
    let vrai = d.0.join("Le vrai profil");
    fs::create_dir(&vrai).unwrap();
    let porte = d.0.join("porte");
    jonction(&porte, &vrai);
    let formes = formes(&porte);
    assert!(formes.contains(&porte));
    assert!(formes.iter().any(|f| f.ends_with("Le vrai profil")));
    assert!(
        formes
            .iter()
            .all(|f| f.is_absolute() && !f.to_str().unwrap().contains('?'))
    );
}
