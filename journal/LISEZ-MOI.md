# Le journal commun

Le fichier où chaque logiciel note ce qui lui arrive, tenu pour tous de la même façon : taille
bornée, rien de privé dedans, jamais de ralentissement ; et le texte de « Signaler un problème ».
La conception : [`docs/ORGANIGRAMME-JOURNAL.md`](../docs/ORGANIGRAMME-JOURNAL.md).

## Où on en est

| Paquet | Ce que c'est | État |
|---|---|---|
| `journal/coeur` (`journal-commun-coeur`) | ce qui décide : nettoyage, forme, répétitions, tenue, rapport ; ni disque, ni horloge, ni Windows, aucune dépendance | fait |
| `journal` (`journal-commun`) | ce qui écrit, et la façade que les projets prennent : `Journal` | fait |
| `src/signaler.rs` de l'interface commune | la fenêtre « Signaler un problème » | à faire |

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
   let journal = Journal::ouvrir(reglages)?;
   ```

   La seule erreur possible est un réglage écrit de travers (un nom de fichier) : elle se voit au
   premier essai. Un disque qui refuse n'en est pas une.
2. **Une fois sûr d'être seul** (le contrôle de la seconde copie) : `journal.devenir_principal()`.
   Un programme d'appoint ne l'appelle jamais.
3. **Noter** : `journal.info("moteur", "…")`, `attention`, `erreur` ; une ligne venue d'un autre
   programme : `noter_a`. Le `Journal` se copie et se donne à qui en a besoin ; rien n'attend.
   Le nettoyage ne dispense pas de la discipline : jamais un titre de fenêtre, un texte de
   l'utilisateur, un mot de passe.
4. **Les noms propres au logiciel** (appareils, réseaux, PC associés) : `journal.cacher(nom)`, avant
   d'en parler. Le nom de session, celui du PC et celui du compte le sont déjà.
5. **Le mode détaillé** : `allumer_detaille(heure)` et `eteindre_detaille()` ; le logiciel garde
   l'heure dans ses réglages ; `journal.detaille("moteur", "…")` pour ce qui ne va que là.
6. **« Signaler un problème »** : `journal.rapport(description)` rend le texte que la fenêtre de
   l'interface commune montrera. **« Effacer le journal »** : `journal.effacer()`.
7. **À la fin**, surtout avant `std::process::exit` : `journal.arreter()` (200 ms au plus).

À savoir :
- Pas de `panic = "abort"` : un plantage du fil du journal ne se rattraperait plus.
- À la première adoption, l'ancien journal est mis de côté (`<nom>-ancien`, 30 jours) et ses copies
  effacées : elles n'ont pas été nettoyées.
- Dans la première seconde, avant que Windows ait dit quoi cacher, un plantage n'est noté que par
  son lieu (« plantage, fichier:ligne »).
- Un dossier de données qui est lui-même un lien ou un point de jonction est refusé : rien n'est
  écrit. Ses dossiers parents ne sont pas contrôlés.
- Dans les essais du projet : `Reglages::bord(…)` impose l'heure, les noms et les dossiers (le trait
  `Bord`) ; rien n'est alors lu sur le PC.
- La désinstallation retire la déclaration et le dossier de données : c'est à l'installateur.

## Le cœur en deux mots

- `nettoyer` rend un `Nettoye`, que lui seul sait fabriquer, et `composer` n'accepte que lui : une
  ligne pas nettoyée ne se compile pas.
- L'appelant coupe un texte trop long (`borner`) avant de le déposer ; le nettoyage, lui, coupe
  toujours **après** avoir remplacé.
- `Caches` : les dossiers et les noms à cacher. Un nom en plusieurs mots est cherché entier : qui
  veut cacher aussi chaque mot les donne un par un.
- Un nom refusé (`NomRefuse` : trop court, trop courant) n'est pas une panne ; `TropNombreux`
  (plus de 256) doit se voir.
- Le temps et l'heure sont toujours donnés, jamais lus.

## Vérifier

`cargo test -p journal-commun-coeur -p journal-commun` ; `cargo clippy --all-targets -- -D
warnings`. Les essais écrivent dans `.local/essais/journal`, jamais dans le profil.

Une règle de nettoyage de plus : son fichier dans `coeur/src/nettoyage/`, son tableau dans
`coeur/tests/essais/`, et toujours l'essai de ce qu'elle ne doit **pas** prendre (`intact.rs`).
