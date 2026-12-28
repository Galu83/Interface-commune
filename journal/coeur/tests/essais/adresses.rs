//! Les adresses Web, de courriel, IP et matérielles.

use super::{rien_ne_reste, verifier};

#[test]
fn une_adresse_web_disparait() {
    verifier(&[
        ("voir https://example.com/a?b=c#d.", "voir <adresse>."),
        ("(http://nom:motdepasse@192.0.2.1:8080/x)", "(<adresse>)"),
        (
            "HTTPS://EXAMPLE.COM, puis ftp://example.org !",
            "<adresse>, puis <adresse> !",
        ),
        ("\"ws://[2001:db8::1]:80/x\"", "\"<adresse>\""),
        ("www.example.com:443/x et poste-x.local", "<adresse> et <adresse>"),
        ("proxy=example.net", "proxy=<adresse>"),
        (
            "x.example.pt x.example.be x.example.it x.example.lu x.example.ch",
            "<adresse> <adresse> <adresse> <adresse> <adresse>",
        ),
        (
            "poste-x.home poste-x.corp, poste-x.intra poste-x.box",
            "<adresse> <adresse>, <adresse> <adresse>",
        ),
        ("<https://example.com>", "<<adresse>>"),
        (
            "unprotocolebeaucouptroplongpourenetreun://example.com/secret",
            "unprotocolebeaucouptroplongpourenetreun<adresse>",
        ),
    ]);
}

/// Une terminaison d'adresse qui est aussi un mot du code ne suffit pas.
#[test]
fn un_mot_du_code_n_est_pas_une_adresse() {
    verifier(&[
        (
            "self.info, niveau.us, a.se, script.pl",
            "self.info, niveau.us, a.se, script.pl",
        ),
        (
            "www.example.info https://example.se/x nom@example.pl",
            "<adresse> <adresse> <adresse>",
        ),
        // Un protocole seul ne désigne rien.
        ("préfixe https:// attendu", "préfixe https:// attendu"),
    ]);
}

#[test]
fn un_courriel_disparait() {
    verifier(&[
        ("de prenom.nom+x@example.com, à toi", "de <adresse>, à toi"),
        ("mailto:nom@example.com", "mailto:<adresse>"),
        ("<nom@example.com>", "<<adresse>>"),
        // Onze signes entre les chevrons, comme une marque de nom : ce n'en est pas une.
        ("<a@b.cd.efg>", "<<adresse>>"),
        ("he\u{301}le\u{300}ne@example.com", "<adresse>"),
        ("nom@poste", "<adresse>"),
        ("nom@mon-poste", "<adresse>"),
        // Un nom qui a l'air d'un serveur, et un mot annonceur dedans : l'adresse emporte tout.
        (r"Serno.-d.LU\to", "<adresse>"),
        ("s n.-à.eU D", "s <adresse>"),
        ("\"nom caché\"@example.com", "\"nom caché\"<adresse>"),
        ("a@example.com;b@example.org", "<adresse>;<adresse>"),
        // La ponctuation de la phrase reste ; un `@` sans rien derrière, ou sans point, n'en est pas.
        ("écrire à nom@example.com.", "écrire à <adresse>."),
        (
            "voir www.example.com. Puis x.example.fr.",
            "voir <adresse>. Puis <adresse>.",
        ),
        (
            "nom@ puis, @serveur et @example.com",
            "nom@ puis, @serveur et <adresse>",
        ),
    ]);
}

#[test]
fn une_adresse_ip_disparait() {
    verifier(&[
        ("de 192.0.2.1 à 198.51.100.7:8080.", "de <adresse> à <adresse>."),
        ("[192.0.2.1]", "[<adresse>]"),
        ("ip192.0.2.1", "ip<adresse>"),
        ("192.0.2.0/24", "<adresse>"),
        ("::1 et fe80::1%eth0", "<adresse> et <adresse>"),
        ("[2001:db8::7]:443", "[<adresse>]:443"),
        ("2001:0DB8:0000:0000:0000:0000:0000:0001", "<adresse>"),
        ("2001:db8::/32", "<adresse>"),
        ("::ffff:192.0.2.1 vu", "<adresse> vu"),
        ("ip=2001:db8::1, ok", "ip=<adresse>, ok"),
        ("adresse 2001:db8::1: absente", "adresse <adresse>: absente"),
        // Derrière un point, c'est la suite d'un autre nom.
        ("objet.1.2.3.4 et 1.2.3", "objet.1.2.3.4 et 1.2.3"),
        ("vu...192.0.2.1, .192.0.2.1", "vu...<adresse>, .<adresse>"),
        // Le deux-points de la phrase reste ; un chemin du code n'est pas une adresse.
        ("lu :1:2:3:4:5:6:7:8", "lu :<adresse>"),
        ("lu :1:2:3:4:5 vu", "lu :1:2:3:4:5 vu"),
        ("Self::bad, face::decode", "Self::bad, face::decode"),
    ]);
}

#[test]
fn une_adresse_materielle_disparait() {
    verifier(&[
        ("appareil 02:00:00:AA:BB:CC vu", "appareil <adresse> vu"),
        ("appareil 02-00-00-aa-bb-cc.", "appareil <adresse>."),
        (
            "dev-02:00:00:aa:bb:cc x02:00:00:aa:bb:cc",
            "dev-<adresse> x<adresse>",
        ),
        ("0200.00aa.bbcc", "<adresse>"),
        ("020000-aabbcc", "<adresse>"),
        ("02 00 00 aa bb cc", "<adresse>"),
        ("02_00_00_aa_bb_cc, 02.00.00.aa.bb.cc", "<adresse>, <adresse>"),
        ("2:0:0:a:b:c", "<adresse>"),
        // Deux adresses qu'un blanc sépare, la première écrite avec le même blanc.
        ("00 1A 2B 3C 4D 5E\u{a0}11:22:33:44:55:66 vu", "<adresse> vu"),
        ("00 1A 2B 3C 4D 5E 11-22-33-44-55-66 vu", "<adresse> vu"),
        // Huit octets, une empreinte de certificat : plus longues, toujours masquées.
        ("02:00:00:aa:bb:cc:dd:ee", "<adresse>"),
        ("02:00:00:aa:bb:cc:dd:ee:ff:00:11:22:33:44 fin", "<adresse> fin"),
        ("bt-020000aabbcc", "bt-#*"),
        // Une paire qui n'est pas hexadécimale coupe la suite : cinq paires n'en font pas une.
        (
            "ex:01:02:03:04:05, 02:00:00:aa:bb:g0, 02:00:00:aa:bb:cg",
            "ex:01:02:03:04:05, 02:00:00:aa:bb:g0, 02:00:00:aa:bb:cg",
        ),
        // Collée à une lettre derrière elle, une adresse en paires part quand même ; pas celle en
        // trois groupes.
        ("02:00:00:aa:bb:ccx", "<adresse>x"),
        (
            "02 00 00 aa bb ccx, 0200.00aa.bbccx",
            "<adresse>x, 0200.00aa.bbccx",
        ),
    ]);
    rien_ne_reste("reçu 02:00:00:aa:bb:cc/02:00:00:aa:bb:cd", &["aa:bb", "cc", "cd"]);
}

/// Entre les paires, des blancs de toutes sortes, autant qu'il y en a : l'adresse part aussi.
#[test]
fn une_adresse_materielle_aux_blancs_d_unicode_disparait() {
    verifier(&[
        (
            "vu 02\u{a0}00\u{a0}00\u{a0}aa\u{a0}bb\u{a0}cc ici",
            "vu <adresse> ici",
        ),
        ("vu 02\t00\t00\taa\tbb\tcc ici", "vu <adresse> ici"),
        ("vu 02  00  00  aa  bb  cc ici", "vu <adresse> ici"),
        (
            "vu 02 \u{2007}00\u{3000}00\u{202f}aa\u{2009}bb  cc ici",
            "vu <adresse> ici",
        ),
        // Jamais au-delà de la ligne ; des nombres sans lettre restent des nombres ; collée à un
        // mot devant elle, ce n'en est pas une.
        ("vu 02 00 00\naa bb cc", "vu 02 00 00\naa bb cc"),
        ("vu 10\t20\t30\t40\t50\t60", "vu 10\t20\t30\t40\t50\t60"),
        ("vu 02\t00\t00\taa\tbb\tccx", "vu <adresse>x"),
        ("vux1A 2B 3C 4D 5E 6F", "vux1A 2B 3C 4D 5E 6F"),
        // La lettre n'est demandée qu'entre des blancs : `_` et `.` n'en ont pas besoin.
        ("puce 10_20_30_40_50_60 vue", "puce <adresse> vue"),
    ]);
}
