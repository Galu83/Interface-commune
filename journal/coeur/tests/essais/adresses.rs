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
    ]);
}

#[test]
fn un_courriel_disparait() {
    verifier(&[
        ("de prenom.nom+x@example.com, à toi", "de <adresse>, à toi"),
        ("mailto:nom@example.com", "mailto:<adresse>"),
        ("<nom@example.com>", "<<adresse>>"),
        ("he\u{301}le\u{300}ne@example.com", "<adresse>"),
        ("nom@poste", "<adresse>"),
        ("\"nom caché\"@example.com", "\"nom caché\"<adresse>"),
        ("a@example.com;b@example.org", "<adresse>;<adresse>"),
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
        // Huit octets, une empreinte de certificat : plus longues, toujours masquées.
        ("02:00:00:aa:bb:cc:dd:ee", "<adresse>"),
        ("02:00:00:aa:bb:cc:dd:ee:ff:00:11:22:33:44 fin", "<adresse> fin"),
        ("bt-020000aabbcc", "bt-#*"),
    ]);
    rien_ne_reste("reçu 02:00:00:aa:bb:cc/02:00:00:aa:bb:cd", &["aa:bb", "cc", "cd"]);
}
