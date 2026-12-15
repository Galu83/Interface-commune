//! Ce que le nettoyage ne doit pas prendre : sans cela, le journal ne servirait plus à rien.

use super::propre;

#[test]
fn les_lignes_ordinaires_ne_changent_pas() {
    for ligne in [
        "Exemplaire 0.22.0 démarre",
        "été à 12:30:45 — réglages remis d'un coup",
        "durée 00:12:31,123 ; reprise à 8:05",
        "charge 80 %, 12,5 % puis 100%",
        "appareil g502 (souris d'essai) : 80 %, Discharging",
        "erreur 0x8000FFFF, puis 0x80070005 (os error 5)",
        "code 1234567, octets 01 02 03 04 05 06 07",
        "niveaux 80 75 70 65 60 55 50",
        "HID++ 1.0, USB 3.0, USB-C, prise usb#3",
        "fichier.rs:12:5: attendu 3, lu 4",
        "src/nettoyage/chemins.rs:120:17",
        "std::io::Error, crate::forme::relire, Vec<u8>",
        "1B1C:0A51 branché ; 1532:00B7 parti",
        "liaison usb/bluetooth, hid/usb, oui/non",
        "a // b : commentaire",
        "version 10.0.26300 du 10/12/2026 ; 1.2.3-beta.4",
        "log.txt, journal.log, Cargo.toml, réglages.json",
        // « une série de 3 essais » et « serial channel: … » sont cachés : un mot annonceur cache
        // tout son champ (numeros::une_phrase_derriere_un_annonceur_est_cachee).
        "séries : 3 essais",
        "deserialize : raté ; désérialisé",
        "S-1 et SN, n° 4 sur 12",
        "C: plein, D: vide, le disque C:\\ aussi",
        "100 % : % et %a%",
        "l'icône n'est plus là ; aujourd'hui",
        "prix : 12 €, 3 × 4 = 12, a < b > c, #3, #abc",
        "« Ouvrir » | Fermer → fin…",
        "#a1b2c3 connu",
        "e-mail, www, http, ::, @",
        "cafe facade decade",
        "un\ndeux\ttrois",
        "",
    ] {
        assert_eq!(propre(ligne), ligne);
    }
}
