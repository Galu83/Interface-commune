# Le journal commun

Le fichier où chaque logiciel note ce qui lui arrive, tenu pour tous de la même façon : taille
bornée, rien de privé dedans, jamais de ralentissement ; et le texte de « Signaler un problème ».
La conception : [`docs/ORGANIGRAMME-JOURNAL.md`](../docs/ORGANIGRAMME-JOURNAL.md).

## Où on en est

| Paquet | Ce que c'est | État |
|---|---|---|
| `journal/coeur` (`journal-commun-coeur`) | ce qui décide : nettoyage, forme, répétitions, tenue, rapport ; ni disque, ni horloge, ni Windows, aucune dépendance | fait |
| `journal` (`journal-commun`) | ce qui écrit, et la façade que les projets prennent : `Journal` | fait |
| `src/signaler.rs` de l'interface commune | la fenêtre « Signaler un problème » | fait |

## Comment un projet le prend

Par Git, figé sur un commit, comme l'interface commune (`README.md`) ; le paquet `journal-commun`
seul, sans egui :

```toml
journal-commun = { git = "…", rev = "…" }
```

1. **Au tout début du programme**, avant d'ouvrir une fenêtre de l'interface commune (elle pose
   son crochet de plantage par-dessus le nôtre) :

   ```rust
   let reglages = Reglages::new("Exemple", env!("CARGO_PKG_VERSION"), dossier, "exemple.log")
       .copies(&["exemple.log.1"])        // les anciens journaux gardés : un ou deux
       .declarer("exemple", installe)     // seulement si KVMSoft doit le trouver
       .detaille(reglages_du_logiciel.detaille_depuis);
   let journal = match Journal::ouvrir(reglages) {
       Ok(journal) => Some(journal),
       Err(Refus::Eleve | Refus::Service) => None, // le logiciel continue sans journal
       Err(refus) => return Err(refus.into()),     // un nom de fichier écrit de travers
   };
   ```

   **Jamais dans un service de Windows, ni dans un programme lancé en administrateur** : le journal
   refuse de s'ouvrir (`Refus::Service`, `Refus::Eleve`), et le logiciel continue sans lui. Il
   écrirait et effacerait, avec des droits plus grands que ceux de l'utilisateur, dans un dossier
   que tout programme de l'utilisateur peut changer. (Un PC où la question « Voulez-vous
   autoriser… » de Windows est coupée n'est pas concerné.) Les autres refus sont un réglage écrit
   de travers, qui se voit au premier essai. Un disque qui refuse n'est pas une erreur.
2. **Une fois sûr d'être seul** (le contrôle de la seconde copie) : `journal.devenir_principal()`.
   Un programme d'appoint ne l'appelle jamais.
3. **Noter** : `journal.info("moteur", "…")`, `attention`, `erreur` ; une ligne venue d'un autre
   programme : `noter_a`. Le `Journal` se copie et se donne à qui en a besoin ; rien n'attend.
   Le nettoyage ne dispense pas de la discipline : jamais un titre de fenêtre, un texte de
   l'utilisateur, un mot de passe (« Ce que le nettoyage ne voit pas », plus bas).
4. **Les noms propres au logiciel** (appareils, réseaux, PC associés) : `journal.cacher(nom)`, avant
   d'en parler. Le nom de session, celui du compte, celui du PC et celui de son domaine le sont déjà,
   et gardent leur place même si le logiciel en donne trop (256) ; le nom de trop n'est pas caché,
   et le journal le note.
5. **Le mode détaillé** : `allumer_detaille(heure)` et `eteindre_detaille()` ; le logiciel garde
   l'heure dans ses réglages ; `journal.detaille("moteur", "…")` pour ce qui ne va que là.
6. **« Signaler un problème »** : `journal.rapport(description)` rend le texte que la fenêtre de
   l'interface commune montrera ; jamais sur le fil des fenêtres : il relit le disque (la fenêtre
   l'appelle déjà sur un fil à part). **« Effacer le journal »** : `journal.effacer()` ; s'il rend
   `false`, rien ne sera effacé (le journal ne tourne pas) : le dire à l'utilisateur.
7. **À la fin**, surtout avant `std::process::exit` : `journal.arreter()` (200 ms au plus).

À savoir :
- Pas de `panic = "abort"` : un plantage du fil du journal ne se rattraperait plus.
- À la première adoption, l'ancien journal est mis de côté (`<nom>-ancien`, 30 jours) et ses copies
  effacées : elles n'ont pas été nettoyées. C'est le premier lancement **principal** qui le fait ; le
  fichier `journal-adopte` le retient.
- Dans la première seconde, avant que Windows ait dit quoi cacher, un plantage n'est noté que par
  son lieu (« plantage, fichier:ligne »). De même, un programme très court (moins d'une seconde) qui
  finit avant cela perd ses lignes ; il en reste « n lignes perdues », si l'arrêt lui en laisse le
  temps. Si Windows ne le dit jamais (un plantage), aucun message ne s'écrit, mais « Effacer »,
  éteindre le mode détaillé et la déclaration marchent encore. Le nom affiché d'un compte de domaine,
  que Windows va chercher sur le réseau, n'est attendu que 2 s : au-delà, le journal s'écrit sans le
  cacher, le note, et le cache dès qu'il arrive.
- Une ancienne version du logiciel, relancée après l'adoption, écrit ses lignes à elle, **pas
  nettoyées**, dans un fichier encore déclaré. Le prochain lancement principal les voit et met le
  fichier de côté ; jusque-là, KVMSoft peut les lire.
- Dix plantages par minute sont notés ; les suivants sont comptés.
- Un dossier de données qui est lui-même un lien ou un point de jonction est refusé : rien n'est
  écrit. Ses dossiers parents ne sont pas contrôlés.
- Dans les essais du projet : `Reglages::bord(…)` impose l'heure, les noms et les dossiers (le trait
  `Bord`) ; rien n'est alors lu sur le PC. Derrière la fonctionnalité `essais`, à n'allumer que dans
  `[dev-dependencies]` :
  `journal-commun = { git = "…", rev = "…", features = ["essais"] }`.
- La désinstallation retire la déclaration et le dossier de données : c'est à l'installateur.

## Ce que le nettoyage ne voit pas

C'est à chaque projet de ne jamais le noter : un nom de fichier ou de dossier seul (sans son chemin),
un titre de fenêtre, le nom d'un réseau Wi-Fi ou d'un appareil qu'on ne lui a pas donné à cacher, un
numéro de téléphone, une adresse écrite en octets, un nom collé à d'autres lettres (`bonjourzoe`),
un texte de l'utilisateur, un mot de passe. Un chemin relatif dont chaque dossier, après le premier,
commence par `n`, `r`, `t` ou `0` (`prive\notes\travail`) passe aussi : il ressemble à une erreur sur
plusieurs lignes.

## Le cœur en deux mots

- `nettoyer` rend un `Nettoye`, que lui seul sait fabriquer, et `composer` n'accepte que lui : une
  ligne pas nettoyée ne se compile pas.
- L'appelant coupe un texte trop long (`borner`) avant de le déposer ; le nettoyage, lui, coupe
  toujours **après** avoir remplacé.
- `Caches` : les dossiers et les noms à cacher. Un nom en plusieurs mots est cherché entier : qui
  veut cacher aussi chaque mot les donne un par un.
- Un nom refusé (`NomRefuse` : trop court, trop courant) n'est pas une panne ; `TropNombreux`
  (plus de 256) doit se voir. Ceux du PC (`nom_du_pc`) ne comptent pas.
- Le temps et l'heure sont toujours donnés, jamais lus.

## Vérifier

`cargo test -p journal-commun-coeur -p journal-commun` ; `cargo clippy --all-targets -- -D
warnings`. Les essais écrivent dans `.local/essais/journal`, jamais dans le profil.

Une règle de nettoyage de plus : son fichier dans `coeur/src/nettoyage/`, son tableau dans
`coeur/tests/essais/`, et toujours l'essai de ce qu'elle ne doit **pas** prendre (`intact.rs`).
