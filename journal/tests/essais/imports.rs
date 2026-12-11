//! Le journal n'amène aucune DLL du réseau : un logiciel qui promet « rien en ligne » refuse un exe
//! qui en importe une.

/// Les DLL du réseau, et celles qui demandent un nom au domaine.
const RESEAU: [&str; 16] = [
    "dnsapi.dll",
    "httpapi.dll",
    "iphlpapi.dll",
    "mswsock.dll",
    "netapi32.dll",
    "rasapi32.dll",
    "samcli.dll",
    "schannel.dll",
    "secur32.dll",
    "sspicli.dll",
    "urlmon.dll",
    "webio.dll",
    "winhttp.dll",
    "wininet.dll",
    "wsock32.dll",
    "ws2_32.dll",
];

#[test]
fn aucune_dll_du_reseau() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_journal-essai")).unwrap();
    let nomme = |dll: &str| {
        exe.windows(dll.len())
            .any(|m| m.eq_ignore_ascii_case(dll.as_bytes()))
    };
    // L'essai sait voir une DLL importée.
    assert!(nomme("kernel32.dll"));
    let trouvees: Vec<&str> = RESEAU.into_iter().filter(|dll| nomme(dll)).collect();
    assert!(trouvees.is_empty(), "{trouvees:?}");
}
