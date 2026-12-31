# Le journal commun

Le fichier où chaque logiciel note ce qui lui arrive, tenu pour tous de la même façon : taille
bornée, rien de privé que le nettoyage reconnaisse, jamais de ralentissement ; et le texte de « Signaler un problème ».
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
   let reglages = ReglagesDuJournal::new("Exemple", env!("CARGO_PKG_VERSION"), dossier, "exemple.log")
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
   que tout programme de l'utilisateur peut changer. Deux cas ne se voient pas, et c'est assumé : sur
   un PC où la question « Voulez-vous autoriser… » de Windows est coupée, et sous le compte
   Administrateur fourni par Windows, un programme a tous les droits mais compte comme celui d'un
   utilisateur ordinaire : le journal s'ouvre. Les autres refus sont un réglage écrit
   de travers, qui se voit au premier essai. Un disque qui refuse n'est pas une erreur.
2. **Une fois sûr d'être seul** (le contrôle de la seconde copie) : `journal.devenir_principal()`.
   Un programme d'appoint ne l'appelle jamais.
3. **Noter** : `journal.info("moteur", "…")`, `attention`, `erreur` ; une ligne venue d'un autre
   programme : `noter_a`. Le `Journal` se copie et se donne à qui en a besoin ; rien n'attend.
   Le nettoyage ne dispense pas de la discipline : jamais un titre de fenêtre, un texte de
   l'utilisateur, un mot de passe (« Ce que le nettoyage ne voit pas », plus bas).
4. **Les noms propres au logiciel** (appareils, réseaux, PC associés) : `journal.cacher(nom)`, avant
   d'en parler. Le nom de session, celui du compte, celui du PC et celui de son domaine le sont déjà
   (sauf s'ils ont moins de trois lettres ou sont trop courants : `NomRefuse`, plus bas),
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
  son lieu (« plantage, fichier:ligne ») ; les lignes déjà notées attendent : elles s'écrivent si le
  logiciel survit (un plantage rattrapé), et sont perdues sinon. De même, un programme très court (moins d'une seconde) qui
  finit avant cela perd ses lignes ; il en reste « n lignes perdues », si l'arrêt lui en laisse le
  temps. Si Windows ne le dit jamais (un plantage), aucun message ne s'écrit, mais « Effacer »,
  éteindre le mode détaillé et la déclaration marchent encore.
- **Rien du réseau** : le journal n'importe aucune DLL réseau, et ne demande rien au domaine du PC.
  Le nom affiché de l'utilisateur vient de ce que Windows garde pour son écran de connexion. Si
  Windows ne l'y garde pas (une session ouverte par un autre moyen que cet écran), **ce nom n'est pas
  caché** : le logiciel qui le connaît le donne par `journal.cacher(nom)`.
- Une ancienne version du logiciel, relancée après l'adoption, écrit ses lignes à elle, **pas
  nettoyées**, dans un fichier encore déclaré. Le prochain lancement principal les voit et met le
  fichier de côté ; jusque-là, KVMSoft peut les lire.
- Le message d'un plantage n'est noté que s'il est écrit d'avance dans le code
  (`panic!("la file est pleine")`). Composé pendant la marche (`panic!("refusé : {texte}")`,
  `unwrap` d'une erreur, indice hors d'un tableau), il peut contenir un texte de l'utilisateur :
  seul le lieu est noté (« plantage, fichier:ligne, message non noté »). Rien à régler.
- Dix plantages par minute sont notés ; les suivants sont comptés.
- Un dossier de données qui est lui-même un lien ou un point de jonction est refusé : rien n'est
  écrit. Ses dossiers parents ne sont pas contrôlés.
- Dans les essais du projet : `ReglagesDuJournal::bord(…)` impose l'heure, les noms et les dossiers (le trait
  `Bord`) ; rien n'est alors lu sur le PC. Derrière la fonctionnalité `essais`, à n'allumer que dans
  `[dev-dependencies]` :
  `journal-commun = { git = "…", rev = "…", features = ["essais"] }`.
- La désinstallation retire la déclaration et le dossier de données : c'est à l'installateur.

## Avant de livrer un logiciel qui l'adopte

- Après une mise à jour, l'installateur relance le logiciel **sans droits élevés** ; sinon, il
  tourne sans journal. À vérifier en vrai.
- Quand le journal est refusé, « Signaler un problème » le dit, au lieu de montrer un rapport vide.
- Le premier à l'adopter l'essaie en vrai avant de livrer : la fenêtre à l'écran, « Enregistrer
  sous », un programme élevé ; un domaine, si un PC le permet. Le presse-papiers de l'utilisateur
  n'est jamais touché par un essai automatique. Ce qui n'a pas pu être essayé est écrit comme tel.

## Ce que le nettoyage ne voit pas

C'est à chaque projet de ne jamais le noter : un nom de fichier ou de dossier seul (sans son chemin),
un titre de fenêtre, le nom d'un réseau Wi-Fi ou d'un appareil qu'on ne lui a pas donné à cacher, un
numéro de téléphone, une adresse écrite en octets, un nom collé à d'autres lettres (`bonjourzoe`),
un texte de l'utilisateur, un mot de passe ou un jeton, sauf derrière une option (`--token …`, `--password=…`) ;
un numéro ou un secret dont le mot est collé à un signe qui n'annonce rien (`serial!: …`), séparé de lui par un `;`
(`S/N: ; …`), ou écrit en titre d'une colonne, sa valeur à une autre ligne (le détail : `docs/SECURITE.md`). Un chemin relatif dont
chaque dossier, après le premier, commence par `n`, `r`, `t` ou `0` (`prive\notes\travail`) passe aussi : il ressemble à une erreur sur
plusieurs lignes. D'un chemin sans lecteur, le dernier nom s'arrête à son premier blanc, ou à un signe comme
`,` ou `(` : `Documents\x\Mon plan.txt` devient `<chemin> plan.txt`.

**D'un chemin d'Unix**, se lisent encore (la même liste, avec le détail : `docs/SECURITE.md`, « Ce que le
nettoyage du journal laisse lire ») :

| Écrit ainsi | Ce qui se lit |
|---|---|
| `~nom/x`, `$HOME/x`, `${HOME}/x`, `$(HOME)/x`, `%h/x`, `$XDG_RUNTIME_DIR/x` | tout |
| `Documents/x`, `../x`, `./~/x` (un chemin relatif) | tout |
| `/usr/x`, `/etc/x`, `/dev/x`, `/proc/x`, `/sys/x`, un dossier posé à la racine (`/donnees/x`) | tout, sauf sous `/dev/disk`, `/dev/mapper`, `/dev/serial`, `/dev/v4l`, `/dev/snd/by-id`, `/dev/input/by-id` et `/etc/NetworkManager` |
| `/dev/vg-nom/x`, `/dev/cu.nom`, `/etc/wireguard/nom.conf`, `/etc/wpa_supplicant/x`, `/etc/cups/ppd/nom.ppd` | tout, donc le nom du disque, de l'appareil ou du réseau |
| `run-media-nom-Disque.mount`, `dev-disk-by\x2dlabel-Disque.device`, `Macintosh HD:Users:nom:x`, `mtp:host=Telephone_de_nom` (aucun `/`) | tout |
| `/usr/home/<nom>`, `/System/Volumes/Data/Users/<nom>` (un profil sous un autre dossier) | tout |
| `mot/home/<x>`, `mot//tmp/x`, `-I/home/<x>`, `-L/tmp/x`, `[32m/home/<x>` (collé à une lettre ou à un chiffre) | tout |
| `%2Fhome%2F<nom>` (des `/` codés) ; `/tmp/ x/y`, `/home/ x/y` (un nom qui commence par un blanc) | tout |
| `file://localhost/media/nom/Mon Disque/x`, `file:///D%3a/Mon Disque/x`, `file:////nas/Mon Disque/x`, `file:///%TEMP%x/Mon Disque/x` | ce qui suit le premier blanc |
| `/tmp/Projet: x/y` ; une tabulation, un retour à la ligne ou ` (os error` dans un nom | ce qui suit |
| `/tmp/Disque "x"` (`"`, `<`, `>`, `\|` ou `»` dans le dernier nom) | ce qui suit le signe |
| `\tmp\x:12 y` (écrit avec des `\`), `//usr/share/x 10:30:00 y`, `a\b/tmp/x 10:30:00 y`, `%TEMP%/var/x 10:30:00 y` | ce qui suit le `:` et son chiffre, ou un `"`, `<`, `>`, `\|`, `»` |
| `a:/tmp/x <Nom>/y`, `-v /data/a:/home/<nom>/x 10:30:00 y` (une lettre seule et `:` devant : lue comme un lecteur) | la même chose |
| `/home/<nom> \| n°/x.txt\/Mon Disque: numéro` (« n° » collé à un dossier) | ce qui suit le `:` et son blanc |

Un logiciel note donc le chemin complet que le système lui donne, jamais un chemin relatif ni une variable.

**Écrire ` : ` juste derrière un chemin** (`ouverture de /tmp/x : accès refusé`). Un nom de dossier peut
contenir des blancs et presque tous les signes : sans ce ` : `, la phrase qui suit part presque toujours avec
le chemin.
Derrière lui, l'erreur se lit, sauf si le chemin contient un mot qui annonce un numéro (« Clé », « key »,
« Série »…) et devient `<chemin>` (`/media/x/Clé : disque plein` devient `<chemin> : #numéro-…`,
`Documents\x\Clé : …` aussi), ou si ce mot suit un blanc, `,`, `;`, `(` ou le tiret d'une option
(`D:\Ma Clé : …`), ou si un chemin d'Unix
a un blanc (`/home/<nom>/Mon Dossier/Clé : …`) ou un signe dans son dernier nom (`/home/<nom>/api+key : …`),
ou si l'erreur a un code de quatre chiffres dans ses trois premiers mots (`D:\key : erreur 1920`).

**Ne jamais écrire un secret derrière un chemin ou une adresse.** Un mot annonceur dans un nom à
lecteur, à variable (`%ZORG%\…`), du réseau, d'un appareil, sous le profil ou dans une adresse
est pris pour un morceau de ce nom. Se lisent alors un secret sans chiffre, ou fait de morceaux de trois signes
au plus avec moins de quatre chiffres (`D:\x\api-key: secret`, `/home/<nom>/x/api-key: secret`,
`https://…/x?key: secret`), et un numéro après trois mots (`D:\Clé : valeur lue pour ce disque 4C53…`).

**Une option, elle, cache son secret**, sauf les formes écrites dans `docs/SECURITE.md` : `--api-key secret`, `--token=secret`, `--password: secret`, même
derrière un chemin (`D:\x --api-key: secret`). L'erreur écrite derrière elle part aussi (`--token : absent`). Se
lisent encore `-p secret`, `--tokens secret`, `--passwordsecret`, `/token secret`, et la fin d'un secret coupé
par `;` ou `|` (le détail : `docs/SECURITE.md`).

**Écrire le numéro juste derrière son mot** (`S/N : 4C53…`). Dans `S/N (usb) : 4C53…`, « usb » est pris pour
le numéro et `4C53…` se lit.

`GET /run/status 404` devient `GET <chemin>`, et `/tmp/x.rs:12:5: panne` devient `<chemin>: panne`, sans son
numéro de ligne. Un guillemet n'y suffit pas : si un `/` vient plus loin, le chemin d'Unix va jusqu'à lui.
`{"chemin":"/home/<nom>/x","erreur":"lecture/écriture refusée"}` devient `{"chemin":"%USERPROFILE%\…"}` : note
l'erreur avant le chemin, ou sur sa propre ligne.

## Le cœur en deux mots

- `nettoyer` rend un `Nettoye`, que lui seul sait fabriquer, et `composer` n'accepte que lui : une
  ligne pas nettoyée ne se compile pas.
- L'appelant coupe un texte trop long (`borner`) avant de le déposer ; le nettoyage, lui, coupe
  toujours **après** avoir remplacé.
- `Caches` : les dossiers et les noms à cacher. Un nombre seul (un numéro de série) se cache à
  partir de six chiffres. Un nom en plusieurs mots est cherché entier : qui
  veut cacher aussi chaque mot les donne un par un.
- Un nom refusé (`NomRefuse` : trop court, trop courant) n'est pas une panne ; `TropNombreux`
  (plus de 256) doit se voir. Ceux du PC (`nom_du_pc`) ne comptent pas.
- Le temps et l'heure sont toujours donnés, jamais lus.

## Vérifier

`cargo test -p journal-commun-coeur -p journal-commun` ; `cargo clippy --all-targets -- -D
warnings`. Les essais n'écrivent que dans le dossier de compilation (son `tmp/journal`).

Une règle de nettoyage de plus : son fichier dans `coeur/src/nettoyage/` et sa place dans `REGLES`
(`coeur/src/nettoyage.rs`), une marque neuve dans `MARQUES` (`nettoyage/marques.rs`) ; son tableau
dans `coeur/tests/essais/` (avec son `mod`), une donnée dans `SEULES` (`formes.rs`), ses déclencheurs
dans `DECLENCHEURS` (`proprietes.rs`), et toujours l'essai de ce qu'elle ne doit **pas**
prendre (`intact.rs`). Un oubli se voit : `docs/ORGANIGRAMME-JOURNAL.md` §11.
