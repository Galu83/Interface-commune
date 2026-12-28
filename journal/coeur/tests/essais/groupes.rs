//! Un numéro ou un secret donné en groupe derrière la virgule d'une liste (`"SN", ('4C53', '0001')`) se
//! cache en entier, jusqu'à ce qui referme le groupe.

use proptest::prelude::*;

use super::{propre, rien_ne_reste, verifier};

/// Derrière la virgule d'une liste et un signe, une parenthèse passée n'ouvre pas un groupe et ne ferme
/// rien : tout ce qui la suit part avec elle.
#[test]
fn une_parenthese_derriere_une_virgule_et_un_signe_ne_ferme_rien() {
    verifier(&[
        (r#""SN", :[]4C530001234"#, r##""SN", :[#*"##),
        (r#""serial", : (usb) 4C530001234 fin"#, r##""serial", : (#*"##),
        (r#""serial", : [usb] 4C530001234"#, r##""serial", : [#*"##),
    ]);
}

/// Parenthèses, crochets, accolades, groupes imbriqués, enveloppes de Rust : tout part, et ce qui suit
/// le groupe se lit.
#[test]
fn un_numero_en_groupe_part_en_entier() {
    verifier(&[
        (
            r#""SN", ('4C53', '0001', '234') : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        (
            r#""serial", ["4C53", "0001"], "nom", "zorglub""#,
            r##""serial", [#*], "nom", "zorglub""##,
        ),
        (
            r#""serial", {"a": "4C53", "b": "0001"}; suite"#,
            r##""serial", {#*}; suite"##,
        ),
        (
            r#"("serial", [[52, 67], [83, 91]]) : disque plein"#,
            r##"("serial", [#*]) : disque plein"##,
        ),
        (
            r#"("serial", [Some(52), Some(67), Some(83)])"#,
            r##"("serial", [#*])"##,
        ),
        ("('serial', [(1, 52), (2, 67)])", "('serial', [#*])"),
        (
            r#"("serial", Some("4C530001234"), 3)"#,
            r##"("serial", Some(#*), 3)"##,
        ),
        (
            r#"("serial", Some(4C530001234)) : accès refusé"#,
            r##"("serial", Some(#*)) : accès refusé"##,
        ),
        (
            r#"[("SN", ['4C53', '0001']), ("port", 8080)]"#,
            r##"[("SN", [#*]), ("port", 8080)]"##,
        ),
        // Rien n'y coupe : ni `;`, ni `|`, ni un signe entre deux lettres.
        (
            r#""serial", (4C53; 0001 | 234;5) : disque plein"#,
            r##""serial", (#*) : disque plein"##,
        ),
        // Une option, avec ou sans chiffre.
        (
            r#""--token", ["ab", "cd"] : disque plein"#,
            r##""--token", [#*] : disque plein"##,
        ),
        (r#""--token", (;zorglub), 3"#, r##""--token", (#*), 3"##),
        (r#""--token", [[52, 67], [83, 91]]"#, r##""--token", [#*]"##),
        // Le mot d'une option peut être ordinaire (« key ») et son groupe ressembler à un numéro.
        (
            r#""--api-key", ("4C530001", "x; zorglub") : disque plein"#,
            r##""--api-key", (#*) : disque plein"##,
        ),
        (
            r#"["--license-key", ["4C53-0001 | zorglub"], "--port", "8080"]"#,
            r##"["--license-key", [#*], "--port", "8080"]"##,
        ),
    ]);
}

/// Un signe fermant écrit entre guillemets ne ferme pas le groupe ; une apostrophe entre deux lettres
/// n'en ouvre pas.
#[test]
fn un_signe_fermant_entre_guillemets_ne_ferme_pas_le_groupe() {
    verifier(&[
        (
            r#""SN", ['4C53', '00]01', '234'] : disque plein"#,
            r##""SN", [#*] : disque plein"##,
        ),
        (
            r#""SN", ("4C53", "00\"), 01", "234") : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        (r#""SN", ("4C53\\", "0001"), "nom""#, r##""SN", (#*), "nom""##),
        (
            r#"{\"SN\", [\"4C53\", \"0], 01\", \"234\"]} : disque plein"#,
            r##"{\"SN\", [#*]} : disque plein"##,
        ),
        (
            "\"SN\", (« 4C53), 0001 », `2),34`, “5),6”) : disque plein",
            "\"SN\", (#*) : disque plein",
        ),
        (
            r#""SN", ('4C53', de l'usb, b'0),1') : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        (
            "\"SN\", (‘4C53), l’usb), 0001’, ‹2),34›, „5),6“, ‚7),8‘) : disque plein",
            "\"SN\", (#*) : disque plein",
        ),
        (
            r#""SN", (rb'4C53), 1', '0001') : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        // Le `n` de `\n` n'est pas une lettre devant une apostrophe.
        (
            r#""SN", (\n'4C53), 1',\n'0001') : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        (
            r#""SN", (\nb'4C53), 1', '0001', 'a\n'b), 0001') : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        // Un guillemet plus échappé que celui du nom.
        (
            r#""SN", (\"b\\\"), 4C53\", 0001) : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
        // Dans un texte cité, l'antislash de Rust (`'\''`) est doublé, pas l'apostrophe.
        (
            r#"\"SN\", ['4', '\\'', ']', '0001'] : disque plein"#,
            r##"\"SN\", [#*] : disque plein"##,
        ),
        (
            r#"\"SN\", ['4C53\\\\', '0001'] : disque plein"#,
            r##"\"SN\", [#*] : disque plein"##,
        ),
        // Un fermant d'une autre sorte ne ferme rien.
        (
            r#""SN", (4C53], 0001) : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
    ]);
}

/// Un groupe jamais refermé part jusqu'au bout de la ligne ; le mot qui annonce la ligne d'après garde sa
/// valeur.
#[test]
fn un_groupe_jamais_referme_part_jusqu_au_bout() {
    verifier(&[
        (r#""SN", ['4C53', '0001 : zorglub"#, r##""SN", [#*"##),
        ("\"SN\", (4C53, (0001) ; zorglub\nfin", "\"SN\", (#*\nfin"),
        (r#""--token", ["ab", "cd : zorglub"#, r##""--token", [#*"##),
        ("\"serial\", (4C53, serial\nzorglub", "\"serial\", (#* serial\n#*"),
        // La fin d'un autre mot (`xserial`) n'arrête pas le groupe.
        ("\"serial\", (4C53 xserial\nzorglub", "\"serial\", (#*\n#*"),
        ("\"--token\", [\"ab\", --token:\nzorglub", "\"--token\", [#*\n#*"),
    ]);
}

/// Derrière un groupe non vide, un `|`, un tiret long, une flèche, ce qui referme la liste ou une fin de
/// ligne finit la valeur : ce qui suit se lit, même un nombre.
#[test]
fn ce_qui_suit_un_groupe_referme_se_lit() {
    verifier(&[
        (r#""SN", (usb) | erreur 1234"#, r##""SN", (#*) | erreur 1234"##),
        (r#""SN", (usb) – disque plein"#, r##""SN", (#*) – disque plein"##),
        (r#""SN", (usb) — disque plein"#, r##""SN", (#*) — disque plein"##),
        (r#""SN", (usb) → disque plein"#, r##""SN", (#*) → disque plein"##),
        (r#"<"SN", (usb)>; reste"#, r##"<"SN", (#*)>; reste"##),
        (r#"«"SN", (usb)»; reste"#, r##"«"SN", (#*)»; reste"##),
        (r#"“"SN", (usb)”; reste"#, r##"“"SN", (#*)”; reste"##),
        ("\"SN\", (usb) :\nerreur 1234", "\"SN\", (#*) :\nerreur 1234"),
        ("\"SN\", (usb)\nerreur 1234", "\"SN\", (#*)\nerreur 1234"),
        // Le `f` qui finit un mot n'est pas celui de Python (`f'…'`) : cette apostrophe n'ouvre rien.
        (
            r#""SN", (neuf'x) : disque plein"#,
            r##""SN", (#*) : disque plein"##,
        ),
    ]);
}

/// Un groupe refermé ne finit pas la valeur si ce qui le suit peut en être la suite : rien ne les
/// sépare, le groupe est vide, un autre s'ouvre, ou la suite ressemble à un numéro.
#[test]
fn la_suite_d_un_groupe_part_avec_lui() {
    for (suite, secrets) in [
        ("(usb) 4C530001234", &["4C530001234"][..]),
        ("(usb) zorglub", &["zorglub"]),
        ("(4C53) 0001234", &["4C53", "0001234"]),
        ("(usb)-4C53", &["4C53"]),
        ("(usb) -zorglub", &["zorglub"]),
        ("(usb)\\zorglub", &["zorglub"]),
        ("(usb)\\ zorglub", &["zorglub"]),
        ("(usb) \\\"zorglub\\\"", &["zorglub"]),
        ("(usb) : disque 4C530001234", &["4C530001234"]),
        // Un guillemet qui ouvre un texte ne referme pas la liste.
        ("(usb) \"4C53\"", &["4C53"]),
        ("(usb) \"zorglub\"", &["zorglub"]),
        ("(usb)'zorglub'", &["zorglub"]),
        ("(usb) \"; 4C530001234", &["4C530001234"]),
        ("[usb] `zorglub`) : fin", &["zorglub"]),
        ("(usb) (zorglub)", &["zorglub"]),
        ("(usb) : 4C530001234", &["4C530001234"]),
        ("(usb) = 06 12 34", &["06 12 34"]),
        ("[] zorglub", &["zorglub"]),
        ("[], \"zorglub\"", &["zorglub"]),
        ("Some(52), Some(67)", &["52", "67"]),
        ("(1, 52), (2, 67)", &["52", "67"]),
    ] {
        rien_ne_reste(&format!("\"serial\", {suite}"), secrets);
    }
    rien_ne_reste("(\"serial\", (usb)) 4C530001234", &["4C530001234"]);
    let loin = format!("\"serial\", (usb)) :{}4C530001234", " ".repeat(200));
    rien_ne_reste(&loin, &["4C530001234"]);
    // Le prix : sans rien pour la séparer du groupe, l'erreur part avec lui.
    verifier(&[(r#""SN", ('4C53') disque plein"#, r##""SN", (#*"##)]);
}

/// Une fin de ligne écrite `\n` sépare le groupe de l'erreur qui la suit.
#[test]
fn l_erreur_derriere_une_fin_de_ligne_ecrite_se_lit() {
    verifier(&[
        (
            r#""SN", Some("4C53")\nError: os error 5"#,
            r##""SN", Some(#*)\nError: os error 5"##,
        ),
        (
            r#""SN", ('4C53', 1)\t: disque plein"#,
            r##""SN", (#*)\t: disque plein"##,
        ),
        (
            r#""error: \"SN\", (4C53)\nErreur : disque plein""#,
            r##""error: \"SN\", (#*)\nErreur : disque plein""##,
        ),
    ]);
    rien_ne_reste(r#""SN", (usb)\n4C530001234"#, &["4C530001234"]);
}

/// Une marque déjà posée derrière un groupe n'est pas la suite du numéro, et un guillemet cité referme la
/// liste citée.
#[test]
fn une_marque_ou_un_guillemet_cite_derriere_un_groupe() {
    verifier(&[
        (
            r##""serial", (4C53) : voir #numéro-1a2b3c, disque plein"##,
            r##""serial", (#*) : voir #*, disque plein"##,
        ),
        (
            r#"app \"'serial', (4C53)\" disque plein"#,
            r##"app \"'serial', (#*)\" disque plein"##,
        ),
    ]);
}

/// Un groupe vide suivi d'un groupe d'une autre sorte part avec lui jusqu'au bout de la ligne : arrêté au
/// second, la marque posée changerait à chaque passage, et le nettoyage ne finirait pas à temps.
#[test]
fn un_groupe_d_une_autre_sorte_ne_ferme_pas_le_premier() {
    for forme in [
        r#""serial", [] (4C53, 0001), zorglub"#,
        r#"n° {'Service Tag' "X1Y"}, 'serial_number', [] [usb] "4C53",vec![13], (() 76, 77), “zorglub”"#,
        r#"clé (71 | [`serial_number`, [] {13; zorglub} ('usb-6') `4C53`; [usb] ("zorglub", 19)]"#,
    ] {
        rien_ne_reste(forme, &["4C53", "zorglub"]);
    }
}

/// Les limites que `docs/SECURITE.md` annonce : chacune laisse bien lire le secret. Une forme cachée un
/// jour se retire des deux.
#[test]
fn ce_qui_se_lit_encore_pres_d_un_groupe() {
    for forme in [
        r#""SN", "4C53", "zorglub""#,
        r#""SN", "4C53" zorglub"#,
        r#""SN", ('4C53'), "zorglub""#,
        r#""SN", "['4C53', 'zorglub']""#,
        r#""SN": ('4C53', 'zorglub')"#,
        "\"SN\", (\n    '4C53',\n    'zorglub',\n)",
        r#"("serial", (usb)) zorglub"#,
        r#""serial", (usb) : zorglub"#,
        r#""--token", () zorglub"#,
        r#"("x-api-key", "zorglub")"#,
        r#"["SN:", "zorglub"]"#,
        r#"["serial=", ("4C53", "zorglub")]"#,
        r#"["--token=", "zorglub"]"#,
        r#"["Numéro de série :", "4C53zorglub"]"#,
        r#""SN", (usb) : voir le zorglub"#,
        // Derrière un guillemet typographique vide, avec ou sans virgule.
        r#""SN", «» 4C53zorglub"#,
        r#""SN", “” 4C53zorglub"#,
        r#""--token", «» zorglub"#,
        "SN: «» 4C53zorglub",
        "SN “” 4C53zorglub",
        // Coupé par un `;` : un chemin a pris le premier mot annonceur, et le second s'arrête là.
        r#"D:\\Clé ("clé", "n° 4C53; zorglub")"#,
        // Un second mot annonceur, suivi d'un groupe vide.
        "'SN', S.N.() 4C53zorglub",
    ] {
        let lu = propre(forme);
        assert!(lu.contains("zorglub"), "{forme:?} se cache : {lu:?}");
    }
    // Une soixantaine de signes entre le groupe et le numéro : la lecture s'arrête avant lui.
    let loin = |n: usize| propre(&format!("\"SN\", (usb) : {}4C53zorglub", "*".repeat(n)));
    assert!(!loin(50).contains("zorglub"));
    assert!(loin(64).contains("zorglub"));
}

/// Un groupe équilibré tiré au hasard : des secrets, des groupes imbriqués, des fermants cités.
fn groupe() -> impl Strategy<Value = String> {
    let feuille = prop::sample::select(vec![
        "zorglub",
        "4C53",
        "\"zorglub\"",
        "'zorglub'",
        "'), zorglub'",
        "\"zorg'], \\\"zorglub\"",
        "« } zorglub »",
        "Some(\"zorglub\")",
        "a: zorglub",
        "zorglub; 4C53",
        "x | zorglub",
        "l'usb",
        "()",
    ])
    .prop_map(String::from);
    feuille.prop_recursive(4, 24, 4, |dedans| {
        (
            prop::sample::select(vec![("(", ")"), ("[", "]"), ("{", "}"), ("Ok(", ")")]),
            prop::collection::vec(dedans, 1..4),
            prop::sample::select(vec![", ", ",", " ", " ,  "]),
        )
            .prop_map(|((ouvre, ferme), morceaux, entre)| format!("{ouvre}{}{ferme}", morceaux.join(entre)))
    })
}

proptest! {
    #![proptest_config(super::proprietes::tirages())]

    /// Rien d'un groupe ne se lit, et ce qui suit, tiré ici sans numéro, se lit ; le second nettoyage ne
    /// change rien.
    #[test]
    fn un_groupe_au_hasard_ne_survit_pas(
        nom in prop::sample::select(vec![
            "\"SN\"", "'serial'", "`série`", "\"--token\"", "\"--serial\"", "\"--api-key\"", "'--key'",
        ]),
        virgule in prop::sample::select(vec![",", ", ", " , ", ",\t"]),
        dedans in groupe(),
        (ouvre, ferme) in prop::sample::select(vec![("(", ")"), ("[", "]"), ("{", "}"), ("Some(", ")")]),
        suite in prop::sample::select(vec!["", " : vouivre", "; vouivre", ", \"vouivre\"", "\nvouivre", " -> vouivre", ") : vouivre"]),
    ) {
        let texte = format!("app {nom}{virgule}{ouvre}4C53 {dedans}{ferme}{suite}");
        let lu = propre(&texte);
        prop_assert!(!lu.contains("zorglub") && !lu.contains("4C53"), "{:?} → {:?}", texte, lu);
        prop_assert!(lu.ends_with(suite), "{:?} → {:?}", texte, lu);
        prop_assert_eq!(propre(&lu), lu);
    }
}
