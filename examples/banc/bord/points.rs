//! Les points de l'écran (gardés en mémoire, jamais écrits ni envoyés).

use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HGDIOBJ, ReleaseDC, SRCCOPY, SelectObject,
};

use super::Mesure;

/// Les points d'un rectangle de l'écran, en [r, g, b] : il y en a toujours au moins un, ou une
/// erreur (aucun point lu passerait pour « aucune encre », « rien n'a changé »).
pub fn points(r: [i32; 4]) -> Mesure<Vec<[u8; 3]>> {
    let (l, h) = (r[2] - r[0], r[3] - r[1]);
    if l <= 0 || h <= 0 {
        return Err("points de l'écran non lus (rectangle vide)".into());
    }
    let mut bits = vec![0u8; (l * h * 4) as usize];
    // SAFETY: contextes et image créés ici, rendus avant la fin ; tampon de la taille demandée
    // (32 bits par point, de haut en bas).
    let lus = unsafe {
        let ecran = GetDC(None);
        let memoire = CreateCompatibleDC(Some(ecran));
        let image = CreateCompatibleBitmap(ecran, l, h);
        let avant = SelectObject(memoire, HGDIOBJ(image.0));
        let copies = BitBlt(memoire, 0, 0, l, h, Some(ecran), r[0], r[1], SRCCOPY | CAPTUREBLT).is_ok();
        SelectObject(memoire, avant);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: l,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let lignes = GetDIBits(
            memoire,
            image,
            0,
            h as u32,
            Some(bits.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(HGDIOBJ(image.0));
        let _ = DeleteDC(memoire);
        ReleaseDC(None, ecran);
        copies && lignes == h
    };
    if !lus {
        return Err("points de l'écran non lus (refusés par Windows)".into());
    }
    Ok(bits
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[2], p[1], p[0]])
        .collect())
}

/// La clarté moyenne (0 à 255) de points lus ([`points`]).
pub fn clarte(p: &[[u8; 3]]) -> f64 {
    let s: f64 = p
        .iter()
        .map(|c| 0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2]))
        .sum();
    s / p.len() as f64
}

/// Les points de la teinte d'accent posée par le banc (un magenta qu'aucun thème n'a).
pub fn points_d_accent(p: &[[u8; 3]]) -> usize {
    p.iter()
        .filter(|c| {
            let (r, g, b) = (i32::from(c[0]), i32::from(c[1]), i32::from(c[2]));
            r >= 110 && b >= 70 && r > g + 60 && b > g + 40
        })
        .count()
}

/// L'encre : les points qui s'écartent de la couleur la plus fréquente.
pub fn encre(p: &[[u8; 3]]) -> usize {
    let mut compte = std::collections::HashMap::new();
    for c in p {
        *compte.entry(*c).or_insert(0usize) += 1;
    }
    let Some((fond, _)) = compte.into_iter().max_by_key(|(_, n)| *n) else {
        return 0;
    };
    p.iter()
        .filter(|c| {
            let d: i32 = (0..3).map(|i| (i32::from(c[i]) - i32::from(fond[i])).abs()).sum();
            d > 90
        })
        .count()
}

/// Une empreinte des points (pour dire « rien n'a changé »).
pub fn empreinte(p: &[[u8; 3]]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.hash(&mut h);
    h.finish()
}

/// La part des points qui changent nettement entre deux lectures du même rectangle (1 : tailles
/// différentes).
pub fn ecart(a: &[[u8; 3]], b: &[[u8; 3]]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let changes = a
        .iter()
        .zip(b)
        .filter(|(x, y)| {
            (0..3)
                .map(|i| (i32::from(x[i]) - i32::from(y[i])).abs())
                .sum::<i32>()
                > 60
        })
        .count();
    changes as f64 / a.len() as f64
}

/// Les points rouges (un refus) et verts (une réussite) d'une ligne d'avis.
pub fn rouges_verts(p: &[[u8; 3]]) -> (usize, usize) {
    let rouge = |c: &&[u8; 3]| c[0] > 150 && c[1] < 100 && c[2] < 100;
    let vert = |c: &&[u8; 3]| c[1] > 90 && c[0] < 90 && c[2] < 90;
    (p.iter().filter(rouge).count(), p.iter().filter(vert).count())
}
