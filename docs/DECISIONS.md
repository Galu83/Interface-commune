# Décisions

Les exceptions aux règles de propreté (`#[allow]`, `// VERROU`, états globaux) que `refonte` a
reçues, et pourquoi. Une branche qui en ajoute écrit ici ce qu'elle ajoute ; le compte est tenu
par `verifier-branche`.

## Le report de `main` (docs/REPORT.md)

1. **Lot 0, le journal commun**, repris tel quel (11 déc.) :
   - quatre `#[allow]` : deux dans ses programmes d'essai, où un plantage est l'échec voulu ;
     `unsafe_code` dans `bord/appels.rs`, le seul endroit qui appelle Windows ; `deprecated` sur
     `SipHasher`, le seul de la bibliothèque standard qui prend une clé (`nettoyage/caches.rs`) ;
   - deux `// VERROU` (`partage.rs`) : la file, que le crochet de plantage doit pouvoir vider, et
     les noms à cacher, ajoutés par le logiciel et lus par le fil « journal » et le crochet ;
   - trois états globaux : le verrou du crochet de plantage (`plantage.rs`), un seul pour tout le
     programme comme le crochet de Rust, et deux compteurs de son programme d'essai.
2. **Lot 2, la sonde et le thème** (11 déc.), les six états globaux de `main` ramenés à deux :
   - deux états globaux : `PARTAGE` (`bords/systeme/apparence/ecoute.rs`), la fenêtre qui reçoit
     le message de Windows et celles qui suivent le thème, sur des fils sans autre lien ; et
     `REVEILS_DE_LA_LOGIQUE` (`bords/fenetres/volet.rs`), un compteur « depuis le lancement », lu
     par une fonction publique sans poignée, comme `IMAGES_DESSINEES` ;
   - un `#[allow]` : `unsafe_code` dans `tests/theme_sur_message.rs`, qui envoie un vrai message de
     Windows à la fenêtre cachée de l'essai.
