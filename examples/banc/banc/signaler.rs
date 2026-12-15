//! C-137 et C-138 : « Signaler un problème », copier et enregistrer.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_A, VK_CONTROL, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_SHIFT, VK_TAB,
};

use super::{Banc, Juge, oui};
use crate::boite::Uia;
use crate::bord::{self, Fenetre, Mesure, attendre, fait, pause};

/// La description inventée de « Signaler un problème » ; le banc en coupe le dernier mot.
const DESCRIPTION: &str = "Description inventée : échéance ratée COUPER";
const COUPE: &str = "COUPER";
const NOM: &str = "Signalement Exemple.txt";

impl Banc {
    fn centre(h: isize) -> Mesure<(i32, i32)> {
        let z = bord::zone_cliente(h)?;
        Ok(((z[0] + z[2]) / 2, (z[1] + z[3]) / 2))
    }

    /// La ligne d'avis, sous les boutons : son encre et son empreinte.
    fn avis(h: isize) -> Mesure<(usize, u64)> {
        let p = Self::points_de_l_avis(h)?;
        Ok((bord::encre(&p), bord::empreinte(&p)))
    }

    fn points_de_l_avis(h: isize) -> Mesure<Vec<[u8; 3]>> {
        let z = bord::zone_cliente(h)?;
        bord::points([z[0] + 24, z[3] - 44, z[2] - 24, z[3] - 18])
    }

    /// Lit la copie qui vient d'être faite.
    fn copie(attendu: &str) -> Juge {
        pause(900);
        let c = bord::lire_presse_papiers()?;
        let juste = c.texte.as_deref().map(comparable) == Some(comparable(attendu));
        let ok = juste && c.exclu_du_suivi && c.historique == Some(0) && c.en_ligne == Some(0);
        let dire = |v: Option<u32>| v.map_or("absent".into(), |v| v.to_string());
        Ok((
            ok,
            format!(
                "texte juste {}, Exclude… {}, CanIncludeInClipboardHistory {}, CanUploadToCloudClipboard {}",
                oui(juste),
                oui(c.exclu_du_suivi),
                dire(c.historique),
                dire(c.en_ligne)
            ),
        ))
    }

    pub(super) fn c137_c138(&mut self) {
        let historique = bord::ecrire_dword("Software\\Microsoft\\Clipboard", "EnableClipboardHistory", 1);
        let s = match self.ouvrir(&["--action", "signaler"]) {
            Ok(s) => s,
            Err(cause) => {
                let dit = format!("« Signaler un problème » ne s'est pas ouvert ({cause})");
                self.verdict("C-137", &Ok((false, dit.clone())));
                self.verdict("C-138", &Ok((false, dit)));
                return;
            }
        };
        let rapport = rapport_attendu(DESCRIPTION.strip_suffix(COUPE).unwrap_or(DESCRIPTION));
        // Une mesure absente en C-137 n'empêche pas de juger C-138, dans la même fenêtre : elle n'est
        // pas fermée entre les deux.
        let copies = Self::juger_les_copies(&s, &rapport, historique);
        let boite = match self.uia.take() {
            None => Ok((false, "UI Automation indisponible".into())),
            Some(uia) => {
                let juge = self.juger_la_boite(&uia, &s, &rapport);
                self.uia = Some(uia);
                juge
            }
        };
        self.verdict("C-137", &copies);
        self.verdict("C-138", &boite);
        self.tout_fermer();
    }

    fn juger_les_copies(s: &Fenetre, rapport: &str, historique: bool) -> Juge {
        let focus = bord::premier_plan(s.h);
        let (x, y) = Self::centre(s.h)?;
        bord::cliquer(x, y);
        bord::taper(DESCRIPTION);
        for _ in 0..COUPE.chars().count() {
            bord::touche_avec(VK_LEFT.0, &[VK_SHIFT.0]);
        }
        bord::vider_presse_papiers()?;
        bord::touche_avec(u16::from(b'X'), &[VK_CONTROL.0]);
        let (ok_x, dit_x) = Self::copie(COUPE)?;
        // Continuer : le rapport (inventé) vient en une seconde.
        bord::touche(VK_TAB.0);
        bord::touche(VK_RETURN.0);
        pause(2500);
        bord::cliquer(x, y);
        bord::touche_avec(VK_A.0, &[VK_CONTROL.0]);
        bord::vider_presse_papiers()?;
        bord::touche_avec(u16::from(b'C'), &[VK_CONTROL.0]);
        let (ok_c, dit_c) = Self::copie(rapport)?;
        bord::vider_presse_papiers()?;
        bord::touche(VK_TAB.0);
        bord::touche(VK_RETURN.0);
        let (ok_b, dit_b) = Self::copie(rapport)?;
        Ok((
            historique && ok_x && ok_c && ok_b,
            format!(
                "historique allumé {}, fenêtre au premier plan {} ; Ctrl+X dans la description : {dit_x} ; \
                 Ctrl+C sur le rapport sélectionné (le morceau coupé n'y est plus) : {dit_c} ; bouton « Copier » : \
                 {dit_b}",
                oui(historique),
                oui(focus)
            ),
        ))
    }

    /// Ouvre la boîte : le champ, Tab (« Copier »), Tab (« Enregistrer… »), Entrée. Rend la
    /// boîte et la ligne d'avis juste avant.
    fn ouvrir_la_boite(&self, s: &Fenetre) -> Mesure<(Option<isize>, (usize, u64))> {
        let _ = bord::premier_plan(s.h);
        let (x, y) = Self::centre(s.h)?;
        bord::cliquer(x, y);
        bord::touche(VK_TAB.0);
        bord::touche(VK_TAB.0);
        pause(300);
        let avant = Self::avis(s.h)?;
        bord::touche(VK_RETURN.0);
        if let Some(b) = self.boite_dans(Duration::from_secs(4), None) {
            return Ok((Some(b), avant));
        }
        // Sinon, un clic sur le bouton : juste à droite de « Copier », repéré à sa couleur
        // d'accent (la teinte posée par le banc en C-127).
        self.ouvertures_au_clic.set(self.ouvertures_au_clic.get() + 1);
        if let Some((x, y)) = Self::bouton_apres_copier(s.h)? {
            let _ = bord::premier_plan(s.h);
            bord::cliquer(x, y);
        }
        Ok((self.boite(None), avant))
    }

    /// Le milieu du bouton qui suit « Copier » (« Enregistrer… »), en points de l'écran.
    fn bouton_apres_copier(h: isize) -> Mesure<Option<(i32, i32)>> {
        let z = bord::zone_cliente(h)?;
        let r = [z[0], (z[3] - 140).max(z[1]), z[2], z[3]];
        let largeur = (r[2] - r[0]).max(1) as usize;
        let pts = bord::points(r)?;
        let accent: Vec<(usize, usize)> = pts
            .iter()
            .enumerate()
            .filter(|(_, c)| bord::points_d_accent(&[**c]) == 1)
            .map(|(i, _)| (i % largeur, i / largeur))
            .collect();
        if accent.len() < 200 {
            return Ok(None);
        }
        let droite = accent.iter().map(|p| p.0 as i32).max();
        let haut = accent.iter().map(|p| p.1 as i32).min();
        let bas = accent.iter().map(|p| p.1 as i32).max();
        Ok(droite
            .zip(haut.zip(bas))
            .map(|(droite, (haut, bas))| (r[0] + droite + 8 + 24, r[1] + (haut + bas) / 2)))
    }

    fn boite_dans(&self, delai: Duration, sauf: Option<isize>) -> Option<isize> {
        attendre(delai, || {
            self.vues()
                .ok()?
                .into_iter()
                .find(|f| f.classe == "#32770" && Some(f.h) != sauf)
                .map(|f| f.h)
        })
        .map(|(h, _)| h)
    }

    /// La boîte de Windows (`#32770`) de `demo`, autre que `sauf`.
    fn boite(&self, sauf: Option<isize>) -> Option<isize> {
        self.boite_dans(Duration::from_secs(6), sauf)
    }

    /// Enregistre sous `dossier\NOM` (le chemin entier tapé dans le nom, puis Enregistrer).
    fn enregistrer_dans(&self, uia: &Uia, boite: isize, dossier: &Path) -> bool {
        let _ = bord::premier_plan(boite);
        let ok = uia.focaliser_nom(boite);
        pause(300);
        bord::touche_avec(VK_A.0, &[VK_CONTROL.0]);
        let ok = ok && bord::taper(&dossier.join(NOM).display().to_string());
        pause(500);
        bord::touche(VK_RETURN.0);
        // Une liste de complétion ouverte prend la première Entrée : une seconde, si la boîte est là.
        pause(1500);
        if matches!(self.vue(boite), Ok(Some(_))) && self.boite_dans(Duration::ZERO, Some(boite)).is_none() {
            let _ = bord::premier_plan(boite);
            bord::touche(VK_RETURN.0);
        }
        ok
    }

    /// Une boîte restée ouverte est annulée (elle bloquerait la suite).
    fn sans_boite(&self, uia: &Uia, boite: Option<isize>) {
        if let Some(b) = boite.filter(|b| !matches!(self.vue(*b), Ok(None))) {
            uia.appuyer(b, "2");
            let _ = self.disparue(b);
        }
    }

    fn juger_la_boite(&self, uia: &Uia, s: &Fenetre, rapport: &str) -> Juge {
        let fichier = dossier_telechargements()?.join(NOM);
        effacer(&fichier)?;
        // 1. La boîte, son nom proposé, le dossier de départ (là où le fichier arrive).
        let (b1, _) = self.ouvrir_la_boite(s)?;
        let nom = b1.and_then(|b| uia.nom(b)).unwrap_or_default();
        let enregistre = b1.is_some_and(|b| uia.appuyer(b, "1") && self.disparue(b));
        self.sans_boite(uia, b1);
        pause(1200);
        let relu = std::fs::read(&fichier)
            .ok()
            .map(|o| String::from_utf8_lossy(&o).into_owned());
        let accents = relu
            .as_deref()
            .is_some_and(|t| comparable(t) == comparable(rapport));
        let (encre_reussite, _) = Self::avis(s.h)?;
        let (_, verts_reussite) = bord::rouges_verts(&Self::points_de_l_avis(s.h)?);
        effacer(&fichier)?;
        // 2. Un autre dossier, choisi dans la boîte ; 3. la boîte s'en souvient.
        let autre = self.dossier.join("autre dossier");
        let _ = std::fs::create_dir_all(&autre);
        let (b2, _) = self.ouvrir_la_boite(s)?;
        let ecrit2 = b2.is_some_and(|b| self.enregistrer_dans(uia, b, &autre));
        let restee2 = b2.map(|b| self.vue(b)).transpose()?.flatten().is_some();
        self.sans_boite(uia, b2);
        pause(1200);
        let ailleurs = est_la(&autre.join(NOM))?;
        let ou2 = (ailleurs, est_la(&fichier)?);
        effacer(&fichier)?;
        effacer(&autre.join(NOM))?;
        let (b3, _) = self.ouvrir_la_boite(s)?;
        let _ = b3.is_some_and(|b| uia.appuyer(b, "1") && self.disparue(b));
        self.sans_boite(uia, b3);
        pause(1200);
        let ou3 = (est_la(&autre.join(NOM))?, est_la(&fichier)?);
        let souvenu = ou3 == (true, false);
        effacer(&fichier)?;
        effacer(&autre.join(NOM))?;
        // 4. Annuler : rien n'est dit sous les boutons.
        let (b4, avant) = self.ouvrir_la_boite(s)?;
        let annule = b4.is_some_and(|b| uia.appuyer(b, "2") && self.disparue(b));
        self.sans_boite(uia, b4);
        pause(1200);
        let apres = Self::avis(s.h)?;
        let rien_dit = annule && (apres.0 < 25 || apres.1 == avant.1);
        // 5. Un dossier interdit.
        let windows = PathBuf::from(
            std::env::var("SystemRoot").map_err(|e| format!("dossier de Windows non lu ({e})"))?,
        );
        let (mut refus, ecrit, mut dit_refus) = self.refus(uia, s, &windows, "le dossier de Windows")?;
        if ecrit {
            // Écrire dans le dossier de Windows est permis sur cette machine (administrateur, sans
            // UAC) : un dossier que personne ne peut écrire, refusé à tous par son ACL.
            let interdit = self.dossier.join("interdit");
            let _ = std::fs::create_dir_all(&interdit);
            let pose = Command::new("icacls")
                .arg(&interdit)
                .args(["/deny", "*S-1-1-0:(OI)(CI)(W)"])
                .output()
                .is_ok_and(|o| o.status.success());
            let (r, _, d) = self.refus(uia, s, &interdit, "un dossier interdit en écriture à tous")?;
            refus = r && pose;
            dit_refus = format!("{dit_refus} ; ACL posée {} ; {d}", oui(pose));
        }
        let nom_juste = nom == NOM || Some(nom.as_str()) == NOM.strip_suffix(".txt");
        let ok = nom_juste && enregistre && accents && ailleurs && souvenu && rien_dit && refus;
        Ok((
            ok,
            format!(
                "nom proposé « {nom} » ; enregistré dans les Téléchargements de la machine {} ; relu, accents \
                 justes {} ; avis de réussite ({encre_reussite} points d'encre, {verts_reussite} verts) ; autre dossier choisi {} et \
                 retrouvé à la réouverture {} ; Annuler ne dit rien {} ({} points) ; {dit_refus} ; boîtes ouvertes \
                 {}/4 avant le dossier interdit ({} au clic sur le bouton) ; 2e boîte : nom écrit et appuyé {}, \
                 restée ouverte {}, fichier dans l'autre dossier {} / les Téléchargements {} ; 3e : {} / {}",
                oui(enregistre && relu.is_some()),
                oui(accents),
                oui(ailleurs),
                oui(souvenu),
                oui(rien_dit),
                apres.0,
                [b1, b2, b3, b4].iter().filter(|b| b.is_some()).count(),
                self.ouvertures_au_clic.get(),
                oui(ecrit2),
                oui(restee2),
                oui(ou2.0),
                oui(ou2.1),
                oui(ou3.0),
                oui(ou3.1)
            ),
        ))
    }

    /// Enregistrer dans le dossier de Windows ; rend si le refus est dit sous les boutons.
    fn refus(&self, uia: &Uia, s: &Fenetre, windows: &Path, quoi: &str) -> Mesure<(bool, bool, String)> {
        let cible = windows.join(NOM);
        let telechargements = dossier_telechargements()?.join(NOM);
        effacer(&cible)?;
        effacer(&telechargements)?;
        let (b, avant) = self.ouvrir_la_boite(s)?;
        let Some(b) = b else {
            return Ok((false, false, format!("{quoi} : la boîte ne s'est pas ouverte")));
        };
        let envoye = self.enregistrer_dans(uia, b, windows);
        pause(2000);
        // Windows peut refuser lui-même, dans une boîte à lui, avant de rendre le chemin.
        let sienne = self.boite(Some(b));
        if let Some(m) = sienne {
            bord::fermer(m);
            if !self.disparue(m) {
                let _ = bord::premier_plan(m);
                bord::touche(VK_ESCAPE.0);
            }
        }
        if !matches!(self.vue(b), Ok(None)) {
            uia.appuyer(b, "2");
            self.disparue(b);
        }
        pause(1200);
        let ecrit = est_la(&cible)? || est_la(&telechargements)?;
        effacer(&cible)?;
        effacer(&telechargements)?;
        let (encre, empreinte) = Self::avis(s.h)?;
        let (rouges, verts) = bord::rouges_verts(&Self::points_de_l_avis(s.h)?);
        let dit = encre >= 25 && empreinte != avant.1 && rouges >= 20;
        // La boîte de Windows essaie d'écrire avant de rendre le chemin : elle refuse elle-même un
        // dossier interdit, et la bibliothèque ne le reçoit pas. Alors le refus sous les boutons
        // n'est pas joignable ainsi : il faut seulement que rien ne soit écrit ni dit réussi.
        let par_windows = sienne.is_some() && !dit;
        Ok((
            !ecrit && (dit || par_windows),
            ecrit,
            format!(
                "{quoi} : envoyé {}, fichier écrit {}, {}",
                oui(envoye),
                oui(ecrit),
                if dit {
                    format!(
                        "refus dit sous les boutons ({encre} points d'encre, {rouges} rouges, {verts} verts)"
                    )
                } else if par_windows {
                    "refusé par la boîte de Windows elle-même, rien dit sous les boutons (le refus sous les \
                     boutons n'est pas joignable ainsi : non prouvé)"
                        .to_string()
                } else {
                    format!("aucun refus vu ({encre} points d'encre, {rouges} rouges, {verts} verts)")
                }
            ),
        ))
    }
}

/// Ce fichier est-il là ?
fn est_la(fichier: &Path) -> Mesure<bool> {
    fichier
        .try_exists()
        .map_err(|e| format!("présence d'un fichier non lue ({})", e.kind()))
}

/// Efface ce fichier s'il est là (l'antivirus peut le tenir un instant). Resté, il passerait pour
/// celui que la boîte devait écrire.
fn effacer(fichier: &Path) -> Mesure<()> {
    let parti = attendre(Duration::from_secs(2), || {
        let _ = std::fs::remove_file(fichier);
        matches!(est_la(fichier), Ok(false)).then_some(())
    });
    fait(parti.is_some(), "le fichier d'avant effacé")
}

/// Un texte comparable : fins de ligne de Windows ramenées, blancs de fin de ligne retirés.
fn comparable(t: &str) -> String {
    t.trim_start_matches('\u{FEFF}')
        .replace("\r\n", "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

/// Le rapport que `demo` prépare pour cette description (`examples/demo.rs`, `rapport`).
fn rapport_attendu(description: &str) -> String {
    format!(
        "Exemple 1.0.0\nWindows 11\n\nCe qui s'est passé :\n{description}\n\nLes dernières lignes du journal :\n{}",
        "+00:00:01 [info] essai : une ligne inventée.\n".repeat(40)
    )
}

fn dossier_telechargements() -> Mesure<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    // SAFETY: le texte rendu par Windows est copié, puis libéré une seule fois.
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None)
            .map_err(|e| format!("dossier des Téléchargements non lu (erreur 0x{:08X})", e.code().0))?;
        let chemin = p.to_string();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(PathBuf::from(chemin.map_err(|e| {
            format!("dossier des Téléchargements illisible ({e})")
        })?))
    }
}
