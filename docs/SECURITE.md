# Sécurité de l'interface commune

Ce document tient l'analyse des menaces de la bibliothèque (paquets `interface-commune`, `ic-coeur`,
`journal-commun`, `journal-commun-coeur`), ses parades et la trace de ses relectures de sécurité.
On le relit à chaque grande fonction nouvelle, et à chaque changement dans une zone sensible
(liste plus bas).

## Ce qu'on protège, contre qui

La bibliothèque tourne **dans le processus du logiciel qui la prend**, avec les droits de
l'utilisateur, sur son PC. Elle n'a ni réseau, ni mise à jour, ni droits élevés, ni secret.

On protège :

- **les données privées de l'utilisateur** : ce qu'il tape dans les champs, ce qu'il copie, ses
  noms (compte, PC, domaine), ses dossiers, ses numéros de matériel ; ils ne doivent jamais finir
  dans le journal, un rapport « Signaler un problème » ou l'historique du presse-papiers sans qu'il
  l'ait voulu ;
- **le logiciel lui-même** : une donnée venue d'ailleurs (un autre programme, le presse-papiers,
  le registre, un fichier) ne doit ni le faire planter, ni lui faire lancer quoi que ce soit ;
- **les fichiers de l'utilisateur** : le journal n'écrit, ne renomme et n'efface que ses propres
  fichiers, dans son propre dossier, jamais à travers un lien.

Contre qui :

- **un autre programme de la même session, aux droits plus faibles** (une page web dans un
  navigateur bac à sable, un programme en « intégrité basse ») : il ne doit pas pouvoir piloter
  le logiciel ;
- **un autre programme ordinaire de la même session**, qui écrit dans le presse-papiers, poste des
  messages Windows, lance une seconde copie du logiciel avec des arguments de son choix, ou pose
  des liens dans un dossier : il ne doit pas pouvoir faire planter le logiciel par des données
  malformées, ni lui faire écrire ailleurs que prévu ;
- **une personne qui lit le journal ou un rapport** envoyé pour un dépannage : elle ne doit pas y
  trouver de quoi remonter à l'utilisateur ou à son PC.

## Les parades retenues, et l'essai qui vérifie chacune

### Arguments reçus d'une seconde copie (instance unique)

| Parade | Code | Essai |
|---|---|---|
| Un seul logiciel par session : verrou dans `Local\` (jamais `Global\`), qu'un second lancement ne garde pas vivant | `src/bords/unique.rs`, `prendre_le_verrou`, nom : `crates/ic-coeur/src/gestes/lancement.rs`, `nom_du_verrou` | `src/bords/unique/essais.rs`, `verrou_dans_la_session`, `crates/ic-coeur/src/gestes/lancement/essais.rs`, `noms_du_rendez_vous` |
| Bornes : 16 arguments, 4 096 octets en tout, aucun zéro dedans ; hors bornes, rien ne part | `crates/ic-coeur/src/gestes/lancement.rs`, `ARGUMENTS_MAX`, `ARGUMENTS_OCTETS_MAX`, `coder_arguments` | `crates/ic-coeur/src/gestes/lancement/essais.rs`, `arguments_du_second_lancement`, `bornes_exactes`, au hasard `tout_argument_fait_l_aller_retour_ou_ne_part_pas` |
| À l'arrivée, rien n'est lu sans la marque `ICAR`, ni au-delà de 4 096 octets, ni à une adresse nulle ; la taille est vérifiée **avant** de toucher aux octets | `src/bords/unique.rs`, `lire_arguments`, `crates/ic-coeur/src/gestes/lancement.rs`, `copie_a_lire` | `crates/ic-coeur/src/gestes/lancement/essais.rs`, `copie_a_lire_avec_prudence`, `src/bords/unique/essais.rs`, `copie_de_donnees_lue_avec_prudence`, au hasard `src/bords/unique/essais.rs`, `une_copie_quelconque_est_lue_avec_prudence` |
| Des octets quelconques ne font jamais planter le décodage ; ce qui est accepté se recode à l'identique (UTF-8 vérifié, zéro final exigé) | `crates/ic-coeur/src/gestes/lancement.rs`, `decoder_arguments` | au hasard : `crates/ic-coeur/src/gestes/lancement/essais.rs`, `des_octets_quelconques_ne_font_rien_de_mal`, `tout_argument_fait_l_aller_retour_ou_ne_part_pas` |
| Le journal ne note qu'une raison nommée, jamais les arguments | `crates/ic-coeur/src/gestes/lancement.rs`, `ligne_du_journal` | `crates/ic-coeur/src/gestes/lancement/essais.rs`, `traduction_pour_l_api`, `les_erreurs_se_disent` |
| Les messages internes de la fenêtre cachée (commande, menu de secours) exigent un jeton tiré au hasard au lancement : posté par un autre programme, ils sont ignorés | `src/bords/icone/decodage.rs`, `jeton`, `message_permis` | `src/bords/icone/decodage/essais.rs`, `un_message_interne_sans_le_jeton_est_ignore`, au hasard `un_jeton_au_hasard_ne_passe_pas` |
| Le filtre des messages de Windows n'est jamais baissé : un programme aux droits plus faibles ne peut pas envoyer `WM_COPYDATA` ni les messages de la fenêtre cachée | (aucun appel à `ChangeWindowMessageFilter…`) | `tests/securite.rs`, `le_code_livre_ne_lance_rien_et_n_ouvre_rien` |

### Presse-papiers

| Parade | Code | Essai |
|---|---|---|
| Le texte lu est borné à 100 000 unités, coupé au premier zéro, sans moitié de caractère ; une suite mal formée devient « � », jamais une panique | `crates/ic-coeur/src/gestes/presse_papiers.rs`, `texte_des_unites`, `src/bords/systeme/presse_papiers.rs`, `texte_ouvert` | `crates/ic-coeur/src/gestes/presse_papiers.rs`, `le_texte_s_arrete_au_zero_et_jamais_au_milieu_d_un_caractere`, `un_texte_mal_forme_passe_quand_meme`, au hasard `des_unites_quelconques_ne_font_rien_de_mal` |
| Le presse-papiers n'est touché que par un fil à part ; un programme figé n'est pas lu ; rien n'est collé après 2 s, ni dans une autre fenêtre, ni dans un autre champ | `src/bords/presse_papiers.rs`, `fil`, `arrivee` | `src/bords/presse_papiers/essais.rs`, `un_programme_lent_ne_fige_rien`, `le_champ_a_change_rien_n_est_colle`, `une_autre_fenetre_ne_prend_pas_le_texte`, `sans_champ_rien_n_est_lu` ; sur GitHub, `tests/presse_papiers_station.rs` (un vrai presse-papiers, dans une station de fenêtres à part) |
| Le texte copié ou collé n'est jamais écrit au journal | `src/bords/presse_papiers.rs`, `noter` | `src/bords/presse_papiers/essais.rs`, `un_programme_lent_ne_fige_rien` |
| Un champ de mot de passe ne laisse rien copier | egui | `src/bords/presse_papiers/essais.rs`, `un_mot_de_passe_ne_se_copie_pas` |
| Ce que copie « Signaler un problème » porte les trois marques « ni historique, ni presse-papiers en ligne » ; une marque refusée, rien n'est copié ; jamais par la copie ordinaire | `crates/ic-coeur/src/gestes/signaler/sortie.rs`, `copier` | `crates/ic-coeur/src/gestes/signaler/essais.rs`, `la_copie_porte_ses_trois_marques`, `une_marque_refusee_et_rien_n_est_copie`, `la_copie_ordinaire_n_a_aucune_marque` ; `src/bords/fenetres/signaler/essais.rs`, `ctrl_c_ne_passe_jamais_par_egui` ; `src/bords/presse_papiers/essais.rs`, `signaler_ne_passe_jamais_par_la_copie_ordinaire` |

### Fichiers écrits par « Signaler un problème »

| Parade | Code | Essai |
|---|---|---|
| Le rapport n'est écrit qu'à l'endroit choisi par l'utilisateur dans la boîte de Windows, qui demande avant de remplacer un fichier ; il n'entre pas dans les documents récents | `src/bords/systeme/enregistrer_sous.rs`, `preparer` | `src/bords/systeme/enregistrer_sous.rs`, `la_boite_propose_les_telechargements` (la boîte se prépare) ; `src/bords/fenetres/signaler/essais.rs`, `le_fichier_enregistre_octet_par_octet`, `un_refus_se_dit_et_annuler_ne_dit_rien` |
| Le nom proposé ne porte ni date ni nom de personne, ni caractère que Windows refuse | `crates/ic-coeur/src/gestes/signaler/sortie.rs`, `nom_propose` | `crates/ic-coeur/src/gestes/signaler/essais.rs`, `le_nom_propose_est_un_nom_de_fichier` |
| L'utilisateur relit le rapport à l'écran avant de le copier ou de l'enregistrer ; le fichier est exactement ce qu'il a vu (UTF-8, sans zéro) | `crates/ic-coeur/src/gestes/signaler/sortie.rs`, `octets_du_fichier` | `crates/ic-coeur/src/gestes/signaler/essais.rs`, `le_fichier_octet_par_octet` |

Les captures (`interface_commune::capture`) ne servent qu'à la documentation : elles sont
écrites là où le programmeur le dit, jamais pendant la marche du logiciel.

### Dossier choisi

| Parade | Code | Essai |
|---|---|---|
| Le sélecteur ne part que d'un dossier d'un disque fixe de ce PC, jamais d'un partage, d'un lecteur réseau ou amovible, ni à travers un lien ou une jonction | `src/bords/systeme/dossier.rs`, `dossier_de_depart`, `disque_local`, `sans_redirection` | `src/bords/systeme/essais.rs`, `chemins_reseau_reconnus`, `redirection_jamais_locale`, `disque_local_repond_vite` |
| Un dossier de départ quelconque (réglage modifiable à la main) ne fait jamais planter, et ne donne une racine que pour `X:\…` | `src/bords/systeme/dossier.rs`, `racine_de_lecteur` | au hasard : `src/bords/systeme/essais.rs`, `un_chemin_quelconque_ne_donne_une_racine_que_s_il_en_a_une` |
| Seulement des dossiers du disque (`FOS_FORCEFILESYSTEM`), pas d'emplacement virtuel | `src/bords/systeme/dossier.rs`, `choisir_dossier` | — (relu ; l'essai demanderait d'ouvrir la boîte) |

### Journal

| Parade | Code | Essai |
|---|---|---|
| Une ligne non nettoyée ne peut pas s'écrire : le type `Nettoye` ne se fabrique que dans le nettoyage | `journal/coeur/src/nettoyage.rs`, `Nettoye` | `journal/coeur/src/nettoyage.rs`, `Nettoye` (essai `compile_fail`) |
| Le nettoyage retire noms (compte, PC, domaine, ceux du logiciel ; pas un nom de moins de trois lettres ou trop courant, refusé même s'il est celui du PC), chemins du profil, adresses, numéros de série (hors « Ce qui n'est pas couvert ») ; il ne plante sur aucun texte ; son temps croît comme la longueur de la ligne **et comme le nombre de noms à cacher**, jamais comme leur carré, et il croît aussi avec la longueur de ces noms, que rien ne borne (un vidage d'octets `00 00 …` n'est relu que deux fois au plus, une suite de lettres illisibles d'un coup ; les chiffres, jusqu'à 256 noms : `docs/MUTATIONS.md`) ; une entrée est bornée à `ENTREE_MAX` octets, un message à `MESSAGE_MAX` caractères | `journal/coeur/src/nettoyage.rs` (`ENTREE_MAX`, `MESSAGE_MAX`), `journal/coeur/src/nettoyage/adresses.rs`, `depart_de_paires` | au hasard : `journal/coeur/tests/essais/proprietes.rs`, le bloc `proptest!`, de `nettoyer_deux_fois_ne_change_rien` à `un_numero_coupe_par_un_signe_ne_survit_pas` ; `journal/coeur/tests/essais/bornes.rs`, `une_ligne_piege_ne_fait_pas_trainer`, `une_suite_illisible_ne_fait_pas_trainer` et `une_suite_illisible_coute_comme_une_autre_ligne` (256 noms), `un_vidage_d_octets_ne_traine_pas` (le vidage d'octets) et `un_chemin_sans_fin_ne_traine_pas` (un début lu une fois, puis un signe répété) ; `journal/coeur/src/nettoyage/adresses.rs`, `un_vidage_d_octets_n_est_lu_que_deux_fois` (les paires lues, comptées) |
| **Un mot annonceur cache tout son champ** (décision de sécurité de l'Atelier Master, 12 déc. ; ses formes, décidées après la relecture du nettoyage ; les écritures qui se lisent encore : « Ce qui n'est pas couvert ») : les mots annonceurs et leur forme sont tous dans une seule table, `ANNONCEURS`, où un annonceur de plus s'ajoute ; les essais la lisent pour en tirer leurs formes. « série », « serial », « Seriennummer » (même collés derrière un mot : « deviceSerial » ; et suivis d'une de leurs `SUITES` : « serialNumber », « série n° »), « S/N », « SN », « S.N. », « SN. », « Ser. No. » annoncent toujours. « clé », « key », « numéro », « number », « N° », « Nº », « Service Tag », « Asset Tag », « Product ID » sont aussi des mots ordinaires : ils n'annoncent que suivis d'un signe `:` `=` `#` `→` `->` (même derrière le guillemet qui ferme le mot : `"productId":`), de `MOTS_MAX` mots au plus puis d'un signe (« clé de produit : … », « numéro de téléphone : … »), ou d'un blanc et de morceaux qui ressemblent à un numéro : parmi les `MORCEAUX` premiers (jusqu'au blanc suivant), l'un a un chiffre et au moins `MORCEAU_MIN` signes (lettres, chiffres ou `-`), ou ils ont ensemble au moins `CHIFFRES_MIN` chiffres, de toute écriture (« clé USB 4C4C4544-0047 », « numéro 06 00 00 00 00 », « numéro (555) 000-0000 » sont cachés ; « la clé USB 3.0 », « le numéro 3 sur 12 », « numéro 2 », « clé de voûte » restent lisibles : un numéro de clé ou de matériel a presque toujours un chiffre et quatre signes, ou quatre chiffres, une phrase ordinaire rarement). Ces morceaux peuvent aussi être derrière ce qui ferme le mot, dans la case suivante d'un tableau (plus bas), ou à la ligne suivante. « is » n'est pas un signe : « product key is X » est caché parce que X ressemble à un numéro, « product key is missing » reste. « key », « number » et les trois en deux mots annoncent aussi collés derrière un mot, suivis d'un signe (`ProductKey=…`, `phoneNumber: …`) ; « clé », « numéro » collés, jamais (« oncle : », « article: 12 »). **Un chiffre collé** derrière n'importe quel annonceur, mot entier ou abréviation, se pèse exactement comme derrière un mot ordinaire et un blanc (`SN42` reste, `SN 42` part), par la même règle des morceaux (`ressemble_a_un_numero` : `MORCEAUX`, `MORCEAU_MIN`, `CHIFFRES_MIN` ; décision de l'Atelier Master après le quatrième audit de suivi) : `n°12345678`, `n°06 12 34 56 78`, `N°12 345 678`, `SN7XYZ1234`, `Serial7XYZ1234`, `serie12345678`, `SerialNumber7XYZ1234` sont cachés ; « n°2 », « page n°3 sur 12 », `serial0`, `key1` restent lisibles. Le prix : un nom du code qui ressemble à un numéro part aussi (`key2048`, `serial8250` deviennent `key#numéro-…`, `serial#numéro-…`). **Une lettre collée** derrière un annonceur écrit avec un signe (`S/N`, `N°`, `Nº`, `S.N.`, `Ser. No.` : `ecrit_avec_un_signe`) se pèse de même : aucune lettre ne le prolonge en un autre mot (`N°ABC123`, `S/NABC123`, `S.N.ABC123` sont cachés ; `N°ABC`, `S/NABC` restent). Derrière un annonceur fait de lettres seules, une lettre collée le prolonge en un autre mot (« SNMP », « serialize ») : ce n'est plus lui. **Le point final** d'un mot de la table (« S.N. », « Ser. No. », donc aussi « SN. ») vaut un point juste derrière l'annonceur, qui annonce toujours : ce qui le suit, collé ou non, est caché (`S.N.ABCDEFGH`, `S.N.123`, `Ser.No.ABCDEFGH`, `SN.7`, comme `S.N. ABCDEFGH` ; `finit_par_un_point`). Quand deux mots de la table sont écrits au même endroit, le premier qui annonce l'emporte. **Un point, un tiret, un souligné, ce qui ouvre une valeur** (`(`, `[`, `{`, `<`, un guillemet, `„`, `‚`), **`>` ou `\`** (une balise, un guillemet échappé) juste derrière l'annonceur valent un blanc, pour tout annonceur et sans exception (`SEPARE_LA_VALEUR` ; pour le point, décision de l'Atelier Master après le cinquième audit de suivi) : un mot ordinaire pèse sa valeur comme derrière un blanc (`numéro-12345678`, `N°-12345678`, `clé-12345678`, `N°. 12345678`, `numéro-AB12CD`, `n°(12345678)`, `n°{12345678}`, `numéro"12345678"`, `numéro\"12345678\"`, `<numero>12345678</numero>`, `<key>ABCD-1234-EFGH</key>`, `N°«12345678»` sont cachés ; « la clé-de-voûte », `numéro-ABCD`, `n°(3)` restent) ; un annonceur qui annonce toujours cache tout, comme derrière un blanc (`S/N. ABCDEFGH`, `S/N. 123`, `Serial. 123`, `SN.ABC123`, `serial<7XYZ1234>`, `<serial>7XYZ1234</serial>` sont cachés ; le prix : « fin de la série. Ensuite » devient « fin de la série. #numéro-… », comme « une série de 3 essais »). Derrière une virgule collée au mot, rien n'est annoncé (`SN, n° 4`), sauf si le mot finit par un point (`S.N.,4C53…` part) ou si un guillemet le ferme : un mot ordinaire y pèse sa valeur (`"clé", "4C53…"`), un mot qui annonce toujours la cache toute ; c'est une liste (`"serial", "…"`, `virgule_d_une_liste`), et un groupe y part en entier (`groupes::bout`, `journal/coeur/src/nettoyage/groupes.rs`). Cette virgule compte aussi derrière le signe que le nom porte dans ses propres guillemets (`["SN:", "4C53…"]`, `["clé:", "…"]`, `["--token:", "…"]` ; `liste_derriere_un_signe`), et la valeur finit alors à son guillemet, si c'est celui du nom (`["SN:", "4C53…", "vu"]` garde `vu`) ; sinon, tout part jusqu'à la fin du champ (`["SN:", '4C53…', "vu"]`). **Un mot fermé** par `”`, `»`, `’`, `›`, `)` ou `]` (`FERMANTS`) annonce comme s'il finissait là (`“serial”: AB12 3456`, `‘serial’: AB12 3456`, `«série» : AB12-3456`, `‹série› : AB12-3456`, `(série) AB12-3456`, `[SerialNumber] 7XYZ123`), si ce qui suit peut suivre un mot annonceur (`«série», vue` reste), ou si ce qui est collé derrière le fermant, chiffre ou lettre, ressemble à un numéro, pour tout annonceur (`(n°)12345678`, `[SN]7XYZ1234`, `«série»12345678`, et aussi `[SN]ABC123`, alors que `SNABC123` reste : la lettre y prolonge « SN », sont cachés ; `(n°)2`, `«série»2`, `(série)suite` restent). **`}` et `*` ferment aussi le mot** (`{serial}: 4C53…`, `**Serial**: 4C53…`, `**serial** 4C53…`, `numéro* 4C53…` ; `ferme_par_une_paire`), si ce qui suit annonce encore ; sinon ils partent avec la valeur (`Serial *4C53…`). **Dans un tableau**, un mot qui finit sa case annonce la suivante, sur la même ligne (`| Serial | 4C53… |`, `Serial | 4C53…`, `S.N.|4C53…` ; `case_suivante`, `valeur_d_une_case`) : quoi qu'elle contienne derrière un mot qui annonce toujours, une option, ou un mot ordinaire suivi aussitôt de son signe (`| Clé : | … |`, `| **Clé :** | … |`, `| Clé -> | … |`) ; seulement si elle ressemble à un numéro derrière un mot ordinaire nu (`| clé | 4C53… |`), ou que `}` ou `*` ferme avant son signe (`| **Clé** : | 4C53… |`). Un groupe ouvert derrière la virgule d'une liste part en entier, `|` compris, derrière un mot qui annonce toujours ou une option (`"serial", (|4C53…| 0001`), sauf si `}` ou `*` ferme ce nom (`"**serial**", (|4C53…| 0001` se lit : « Ce qui n'est pas couvert »). Un mot annonceur écrit dans cette case peut y garder son nom (`| Serial | Clé: x |` ne cache que `x`). Un annonceur qui annonce toujours, rencontré parmi ces mots ou ces morceaux, prend la valeur pour lui (« numéro de série : X »). Échappés ou mal lus (`SÃ©rie`, `s%C3%A9rie`, `num?ro`), ils se reconnaissent comme les noms ; un mot de moins de `MAL_LU_MIN` lettres, seulement tel quel. Derrière un annonceur, tout ce qui suit part, jusqu'à la fin du champ, quoi qu'il contienne (lettres, chiffres, blancs de toutes sortes, signes) : on ne cherche plus où finit le numéro. La fin du champ : la fin de la ligne ; `;` ou `|` (aussi pour la case d'un tableau, qui finit au `|` suivant) ; ce qui ferme la valeur si elle s'est ouverte (`"…"`, `«…»`, `(…)`, `[…]` ; derrière la virgule d'une liste, un guillemet, ou ce qui referme tout le groupe, `('4C53', '0001')`, si la suite n'est pas celle du numéro) ; le mot annonceur suivant, derrière un blanc, sauf dans la balise qui ferme (`</serial>` part avec la valeur) ; collé à la valeur par un signe, il en fait partie (`clé "serial", "…"` part en entier), sauf s'il annonce la ligne d'après. Un signe collé entre deux lettres ou chiffres (`AB12;34`, `"AB12"34`, `4C53|COM3`) ne la finit pas. Une valeur annoncée de loin (« série du casque : X ») part avec les mots d'entre deux. **Seul au bout de sa ligne** (derrière lui, rien que des blancs et des `_ - ° .`, puis au plus un signe permis, et des blancs : « série. » en fin de ligne aussi), un annonceur cache la première ligne non vide qui suit, en entier (`;` et `|` compris), et rien de plus (`SerialNumber\r\n7XYZ123`) ; un mot ordinaire sans signe, seulement si cette ligne commence par des morceaux qui ressemblent à un numéro ; une ligne qui commence par un annonceur qui annonce toujours est à lui. Sans signe, la valeur commence au premier morceau, guillemets et parenthèses compris. Une empreinte déjà posée seule dans son champ reste ; suivie d'autre chose, le tout est refait, et la forme du résultat (le nombre de codes) ne dépend pas du sel. Le mot d'une marque (`#numéro-…`) n'annonce rien, et la fin du champ passe une marque en entier : nettoyer deux fois ne change rien, sauf de rares lignes (« Ce qui n'est pas couvert » : `S/N:\4C53" série"`). **Le prix, accepté** : une phrase ordinaire derrière un mot annonceur est cachée aussi (« une série de 3 essais » devient « une série #numéro-… », et derrière un mot fermé : « (voir la série) suite » devient « (voir la série) #… ») ; au doute, on cache trop plutôt que pas assez. Seuls les numéros que rien n'annonce (un compte `S-1-…`, une suite hexadécimale d'au moins `HEXA_MIN` chiffres, un identifiant unique `8-4-4-4-12` caché en entier) se reconnaissent à leur forme | `journal/coeur/src/nettoyage/numeros.rs`, `ANNONCEURS`, `DERRIERE_LA_CLE`, `SEPARE_LA_VALEUR`, `FERMANTS`, `champ`, `valeur_annoncee`, `ligne_suivante`, `cle_valable`, `finit_par_un_point`, `annonce_derriere`, `suite`, `signe_apres_des_mots`, `ressemble_a_un_numero`, `annonce_toujours`, `morceau`, `fin_du_champ`, `apres_la_cle`, `ecrit_avec_un_signe`, `mot_ecrit`, `hexadecimal`, `guid` ; `journal/coeur/src/nettoyage/entourage.rs`, `ferme_le_mot`, `case_suivante`, `liste_derriere_un_signe` ; `journal/coeur/src/nettoyage/numeros/derriere.rs`, `Derriere`, `ferme_par_une_paire`, `valeur_d_une_case` ; `journal/coeur/src/nettoyage/marques.rs`, `mot_d_une_marque` | `journal/coeur/tests/essais/numeros.rs`, `tout_le_champ_annonce_part`, `un_mot_ordinaire_suivi_d_un_numero_l_annonce`, `la_fin_du_champ_arrete_la_valeur`, `un_signe_colle_ne_coupe_pas_un_numero`, `le_sel_ne_change_pas_le_nombre_d_empreintes`, `une_phrase_derriere_un_annonceur_est_cachee` (le prix), `ce_qui_n_est_pas_vraiment_annonce_reste`, `une_longue_suite_hexadecimale_devient_son_empreinte` (l'identifiant unique), `trois_morceaux_sont_regardes`, `un_annonceur_seul_sur_sa_ligne_annonce_la_suivante`, `un_annonceur_colle_suivi_d_un_signe_compte`, `des_mots_entre_l_annonceur_et_son_signe`, `les_autres_annonceurs`, `un_annonceur_echappe_ou_mal_lu_annonce`, `un_chiffre_colle_a_un_annonceur_se_pese` (un chiffre collé, `key2048` et `serial8250` compris), `un_point_ou_un_tiret_derriere_l_annonceur_vaut_un_blanc` (le point derrière un annonceur qui annonce toujours compris), `une_ouverture_collee_vaut_un_blanc`, `une_balise_ou_une_accolade_vaut_un_blanc`, `le_point_final_d_un_annonceur_vaut_un_point_derriere_lui`, `un_chiffre_colle_derriere_un_mot_ferme_se_pese`, `une_lettre_collee_derriere_une_abreviation_a_signe_se_pese`, `un_annonceur_entre_guillemets_ou_parentheses_annonce`, `la_suite_d_un_annonceur_reste_avec_lui` ; `journal/coeur/tests/essais/entourage.rs`, `un_mot_entre_deux_signes_annonce_sa_valeur`, `la_case_qui_suit_le_mot_se_cache`, `une_liste_dont_le_nom_porte_son_signe_cache_sa_valeur`, `un_signe_de_la_valeur_part_avec_elle`, `ce_qui_n_annonce_rien_se_lit` ; au hasard, dans `journal/coeur/tests/essais/proprietes.rs` : `un_champ_annonce_ne_survit_pas` (une valeur tirée au hasard derrière chaque forme d'annonce ; les formes sont faites d'après la table `ANNONCEURS` elle-même, par `formes` : chaque annonceur sous toutes ses écritures, suivi d'un signe, d'un blanc, d'un tiret, d'un souligné ou d'un point, de mots puis d'un signe, entre guillemets ou parenthèses (`‘…’` et `‹…›` compris), fermé puis suivi d'un chiffre collé, seul au bout de sa ligne, suivi d'un chiffre collé, d'une ouverture collée (`>` et `\` compris, pour un mot ordinaire ; `{ < „ ‚`, pour tout annonceur), dans une balise (`<mot>…</mot>`), d'une lettre collée (un annonceur écrit avec un signe), collé derrière un mot s'il le permet ; puis quelques écritures que la table ne donne pas (accents, échappés, mal lus) : rien n'en survit, et ce qui suit le champ reste intact ; lancée avec `PROPTEST_CASES=20000`), `chaque_annonceur_a_ses_formes` (chaque forme de chaque annonceur annonce), `un_mot_ordinaire_laisse_la_phrase` (sans ces conditions, la phrase reste, pour chaque mot ordinaire de la table, suivi d'un blanc, d'un tiret, d'un souligné ou d'un point ; tout annonceur suivi d'un morceau collé qui ne ressemble pas à un numéro aussi, sauf un mot qui finit par un point ; et les phrases de `LISIBLES`, dont « n°2 », « page n°3 sur 12 », `serial0`, `key1`, `N°ABC`, `[SN]7`, `n°(3)` ; lancée avec `PROPTEST_CASES=20000`), `un_numero_de_serie_ne_survit_pas`, `un_numero_coupe_par_un_signe_ne_survit_pas`, `le_sel_ne_change_que_les_codes` |
| Une donnée coupée par un autre blanc que l'espace, ou par plusieurs, se cache comme coupée par une espace. « Un blanc » : tout blanc d'Unicode qui ne finit pas la ligne (`blanc_de_ligne` : l'espace, la tabulation, l'insécable, U+2000 à U+200A, U+202F, U+205F, U+3000…), jamais `\n` ni `\r`. Une exception : la tabulation finit un chemin (`D:\Zorg`, une tabulation, `lub\x` laisse lire `lub\x`). Un numéro annoncé (`série\u{a0}:\u{a0}AB12\t3456` : son champ, ci-dessus) ; un nom en plusieurs mots (`Hélène  Inventée`, `Hélène - Inventée`, mal lu compris) ; un nom de dossier (`Documents\Mon\u{a0}dossier\…`, une clé du registre) ; une adresse matérielle en paires (`AA\tBB\t…`, `AA  BB  …`) | `journal/coeur/src/texte.rs`, `blanc_de_ligne`, `modele_de_dossier` et `modele_de_nom` (une jointure, seule ou plusieurs, dans les modèles), `tel_quel` ; `journal/coeur/src/texte/mal_lu.rs`, `avancer` ; `journal/coeur/src/nettoyage/numeros.rs`, `valeur`, `fin_du_champ` ; `journal/coeur/src/nettoyage/chemins.rs`, `dans_la_phrase`, `separateurs` ; `journal/coeur/src/nettoyage/adresses.rs`, `paires` | `journal/coeur/tests/essais/numeros.rs`, `tout_le_champ_annonce_part`, `journal/coeur/tests/essais/noms.rs`, `un_nom_aux_jointures_doublees_est_cache`, `journal/coeur/tests/essais/chemins.rs`, `un_chemin_aux_blancs_d_unicode_disparait`, `journal/coeur/tests/essais/adresses.rs`, `une_adresse_materielle_aux_blancs_d_unicode_disparait` ; au hasard, des blancs tirés un à un et mêlés : `journal/coeur/tests/essais/proprietes.rs`, `un_champ_annonce_ne_survit_pas`, `un_nom_aux_blancs_doubles_ne_survit_pas`, `un_chemin_aux_blancs_d_unicode_ne_survit_pas`, `une_adresse_materielle_aux_blancs_d_unicode_ne_survit_pas` (lancées avec `PROPTEST_CASES=20000`) |
| Un nom reste caché quand une lettre illisible (`�`, ou le `?` que Windows met pour une lettre que sa page de code n'a pas) s'y glisse en plus, ou un signe qui ne s'affiche pas (les « ignorables » d'Unicode : U+200B, U+FE0F, U+3164…), ou un signe posé sur une lettre | `journal/coeur/src/texte/mal_lu.rs`, `suit`, `unite` ; `journal/coeur/src/texte.rs`, `accent_a_part`, `invisible` | `journal/coeur/tests/essais/noms.rs`, `un_signe_invisible_ne_coupe_pas_un_nom`, `un_nom_accentue_mal_lu_est_cache` ; au hasard `journal/coeur/tests/essais/proprietes.rs`, `un_nom_ou_s_est_glisse_un_signe_ne_survit_pas` |
| `\\?\UNC` seul (sans serveur derrière) n'est ni un chemin réseau ni un appareil : il reste tel quel | `journal/coeur/src/nettoyage/appareils.rs`, `apres_le_prefixe`, `journal/coeur/src/nettoyage/reseau.rs`, `peut_commencer` | `journal/coeur/tests/essais/chemins.rs`, `un_prefixe_reseau_seul_reste` ; au hasard `journal/coeur/tests/essais/proprietes.rs`, `un_prefixe_reseau_seul_reste` |
| **Tout ce qu'une règle reconnaît, seule, dans le texte d'origine est caché dans le résultat.** Chaque règle lit le texte d'origine ; les morceaux qui se chevauchent sont réunis, puis remplacés d'un coup : aucune règle ne peut découvrir ce qu'une autre cachait (`...\\Mon Dossier\\x`, `\\Nom Prénom`, `50%\\00:11:…`, `mot?\\serveur`, `Nom Prénom\a\b`). Trois exceptions, nommées : `morceau_d_un_nom` (`D:\Série : accès refusé` se lit, `D:\Série : AB12 3456` est caché) ; une marque que le texte d'origine écrivait déjà (`C:\… Zorglub\x`, `#numéro-1a2b3c\Zorglub\x` : rien ne commence dans la marque, voir « Ce qui n'est pas couvert ») ; et la fin d'une donnée qui commence dans une autre de la même sorte, à plus de 1 024 lettres de la fin de celle-ci (`RELUES`, même endroit). `\\?\UNC\serveur` se cache toujours, même collé à un mot | `journal/coeur/src/nettoyage.rs`, `REGLES`, `tout_reperer`, `morceau_d_un_nom` ; `journal/coeur/src/texte.rs`, `reperer`, `reunir`, `poser` | la garantie elle-même, chaque règle essayée à chaque lettre : `journal/coeur/src/nettoyage/essais.rs`, `tout_ce_qu_une_regle_reconnait_est_cache`, au hasard `tout_ce_qu_une_regle_reconnait_est_cache_au_hasard` ; les deux premières exceptions, des deux côtés (la troisième n'a pas d'essai) : `un_mot_qui_annonce_dans_un_nom_laisse_lire_l_erreur`, `une_marque_du_texte_d_origine_laisse_lire_ce_qui_la_suit` ; chaque règle a sa donnée dans la liste : `chaque_regle_a_sa_donnee_dans_la_liste` ; la liste des formes : `journal/coeur/tests/essais/formes.rs`, vérifiée par `journal/coeur/tests/essais/coupees.rs`, `rien_ne_reste_d_une_donnee_collee`, `ce_que_le_hasard_a_trouve_ne_revient_pas` ; au hasard : `une_donnee_collee_n_est_jamais_coupee` ; le texte exact : `journal/coeur/tests/essais/chemins.rs`, `une_donnee_n_est_jamais_coupee`, `un_signe_colle_ne_cache_pas_un_chemin_reseau` |
| Chaque règle du nettoyage est tirée au hasard par les propriétés : une règle sans ses déclencheurs fait échouer l'essai | `journal/coeur/tests/essais/proprietes.rs`, `DECLENCHEURS`, `piege` | `journal/coeur/tests/essais/proprietes.rs`, `chaque_regle_est_tiree` |
| Aucun message n'est écrit tant que les noms à cacher ne sont pas connus ; d'un plantage, son lieu seulement ; et le nombre de lignes perdues. Aucune des voies du journal (la file, le plantage, l'arrêt, le détaillé, l'ajout seul) n'évite le nettoyage | `journal/src/ecrivain.rs`, `message` | `journal/src/essais/prive.rs`, `rien_de_prive_par_aucun_chemin`, `rien_avant_de_savoir_quoi_cacher`, `un_nom_de_plus_est_cache_aussitot`, `un_nom_cache_ne_se_dit_pas` |
| Un plantage n'écrit son message que s'il est tout entier dans le code (sinon, fichier et ligne seulement) | `journal/src/plantage.rs` | `journal/coeur/tests/essais/plantage.rs` ; `journal/tests/essais/plantages.rs` |
| Les noms sont remplacés par un code (SipHash-2-4 à clé, la clé tirée par Windows et gardée dans `journal-sel`) ; un sel abîmé est refait ; deux lancements qui le créent en même temps n'en gardent qu'un, et s'en servent tous deux (le fichier est créé, jamais remplacé s'il est bon, et tenu seul le temps de l'écrire) | `journal/coeur/src/nettoyage/caches.rs`, `empreinte`, `journal/src/sel.rs`, `lire`, `journal/src/ecrivain.rs`, `sel`, `journal/src/disque/vrai.rs`, `creer_sel` | `journal/coeur/src/nettoyage/caches.rs`, `le_calcul_est_siphash` (la valeur des auteurs de SipHash, écrite en dur) ; `journal/src/essais/sel.rs`, `aller_et_retour_et_refus_d_un_fichier_abime`, `le_sel_abime_est_refait`, `le_sel_cree_par_un_autre_lancement_sert` ; `journal/src/essais/vrai_disque.rs`, `deux_lancements_creent_le_meme_sel` |
| Le journal ne touche qu'à ses noms de fichiers, dans son dossier (et à sa déclaration, dans le sien) : de simples noms (ni `..`, ni `:`, ni nom réservé), le dossier absolu | `journal/src/reglages.rs`, `simple`, `journal/src/disque/vrai.rs`, `chemin` | `journal/src/reglages.rs`, `les_noms_sont_de_simples_noms_de_fichier` ; `journal/src/essais/vrai_disque.rs`, `un_nom_inattendu_est_refuse` |
| Jamais à travers un lien : le dossier et chaque fichier sont refusés s'ils sont un point de redirection (les dossiers au-dessus ne sont pas regardés) ; le fichier est ouvert sans suivre le lien, puis contrôlé une fois ouvert ; un remplacement passe par un fichier neuf (`create_new`) renommé | `journal/src/disque/vrai.rs`, `vrai_dossier`, `ouvrir_fichier`, `remplacer` | `journal/src/essais/vrai_disque.rs`, `rien_a_travers_un_dossier_qui_est_un_lien`, `aucune_declaration_a_travers_un_lien`, `rien_a_travers_un_journal_qui_est_un_lien` |
| Fichiers bornés : 2 Mio pour un journal (256 Kio de plus que cela, il n'est plus à nous), 64 octets pour le sel, 4 Kio pour la déclaration ; rotation à 1 Mio | `journal/src/disque/vrai.rs`, `JOURNAL_MAX`, `SEL_MAX`, `lire_octets` ; `journal/coeur/src/tenue.rs`, `TAILLE_MAX` | `journal/src/essais/vrai_disque.rs`, `un_fichier_abime_est_etranger` ; `journal/src/essais/fichiers.rs`, `le_journal_plein_devient_l_ancienne_copie`, `un_journal_qui_ne_peut_pas_tourner_continue_puis_compte` |
| Plusieurs processus du même logiciel : chaque ligne entière, aucune perdue par le partage (celles d'une file pleine ou d'un disque qui refuse sont comptées), une seule première ligne ; seul le lancement principal fait tourner et déclare | `journal/src/disque/vrai.rs`, `commencer` | `journal/tests/essais/a_plusieurs.rs`, `deux_processus_ne_se_perdent_aucune_ligne`, `l_autre_processus_suit_le_journal_qui_tourne`, `seul_le_principal_declare` ; `journal/src/essais/vrai_disque.rs`, `une_seule_premiere_ligne`, `deux_lancements_creent_le_meme_sel` |
| Le journal détaillé est à part, et s'éteint seul | `journal/src/ecrivain.rs`, `eteindre` | `journal/src/essais/detaille.rs`, `le_detaille_a_son_fichier_a_part`, `le_detaille_s_eteint_seul`, `a_l_ouverture_le_detaille_eteint_s_efface` |
| Aucun journal pour un programme lancé en administrateur ni pour un service, sauf deux cas que Windows ne montre pas (`journal/LISEZ-MOI.md`) | `journal/src/reglages.rs`, `accepter` | `journal/src/essais/prive.rs`, `pas_de_journal_avec_plus_de_droits` |
| La déclaration (le fichier qui dit où est le journal) ne se pose que si toutes ses lignes ont été nettoyées ; une déclaration quelconque déjà là ne fait pas planter | `journal/coeur/src/tenue/declaration.rs` | `journal/coeur/tests/essais/declaration.rs`, `la_declaration_se_pose_quand_le_journal_est_sur`, `la_declaration_se_retire_au_moindre_doute_mais_jamais_celle_d_un_autre`, au hasard `tout_chemin_se_relit`, `aucune_declaration_ne_fait_planter` |

### Autres données venues d'ailleurs

| Parade | Code | Essai |
|---|---|---|
| Le thème lu dans le registre de l'utilisateur : des valeurs quelconques ne font jamais planter ; la palette n'est prise que complète ; le tampon de lecture est borné | `crates/ic-coeur/src/theme/registre.rs`, `nuances`, `src/bords/systeme/registre.rs`, `lire_octets` | `crates/ic-coeur/src/theme/registre.rs`, `la_palette_donne_sept_nuances`, au hasard `des_valeurs_quelconques_du_registre` |
| Le code livré ne lance aucun programme, n'ouvre aucune adresse, ne charge aucune bibliothèque par son nom, ne demande aucune élévation | — | `tests/securite.rs`, `le_code_livre_ne_lance_rien_et_n_ouvre_rien` |
| Aucune crate qui ouvrirait une adresse ou le réseau (`webbrowser`, `open`, `tokio`, `mio`…) : un lien d'egui reste sans effet ; `tokio`, tiré par winit pour le web seulement, n'est permis que sans autre dépendance que `pin-project-lite` (`CRATES_PERMISES`) | `Cargo.toml` (eframe sans ses options) | `tests/securite.rs`, `aucune_crate_n_ouvre_d_adresse_ni_de_connexion` |
| Une police à laquelle manque un caractère dessine un carré, jamais une panique (réglage d'egui par défaut, jamais changé) | — | relu (aucun `MissingGlyphPolicy` dans le code) |

### Clics demandés par un autre programme (lecteurs d'écran)

Avec la fonction `accesskit` d'eframe (pas encore activée : `docs/ETAT.md`, « le lecteur d'écran »),
tout programme de la session peut, par UI Automation, demander « clique ce bouton » sans souris ni
clavier. egui change cette demande en clic quand il crée le bouton. La garde est posée avant.

| Parade | Code | Essai |
|---|---|---|
| Un bouton sensible ne reçoit ni le « clic » d'un autre programme, ni aucune action qui agit à la place de l'utilisateur (changer une valeur, ouvrir, remplacer un texte) ; dès la première image, sans marque à retenir ; la souris et le clavier marchent toujours, et les autres boutons reçoivent leurs demandes | `src/dessin/controles/sensible.rs`, `sensible`, `vaut_un_clic` | `tests/boutons_sensibles.rs`, `un_programme_ne_clique_que_les_boutons_ordinaires`, `l_utilisateur_clique_les_deux`, `la_garde_tient_des_la_premiere_image`, `les_autres_actions_qui_agissent_sont_refusees` |
| Une action nouvelle d'AccessKit ne compile pas tant qu'on n'a pas décidé si elle vaut un clic | `src/dessin/controles/sensible.rs`, `vaut_un_clic` (un `match` sans `_`) | le compilateur |
| Sur un bouton sensible, Entrée et Espace ne font rien pendant 500 ms après : un focus posé par un autre programme (une nouvelle demande fait repartir le délai ; une demande qu'egui écarte n'efface jamais le délai ; si elle vise le contrôle qui a déjà le focus, elle le fait repartir, sans danger : l'utilisateur attend un peu plus) ; le moment où le contrôle qui a le focus **devient** sensible ; le retour de la fenêtre au premier plan. Sinon, le focus de l'utilisateur (Tab, souris) n'attend pas. **500 ms est un choix raisonné, pas une mesure** | `crates/ic-coeur/src/gestes/refus.rs`, `DELAI_DU_FOCUS`, `touche_refusee`, `src/dessin/controles/sensible/focus.rs`, branché par `src/bords/systeme/apparence.rs`, `appliquer` | `tests/boutons_sensibles.rs`, `le_focus_d_un_programme_fait_attendre_entree_et_espace`, `le_focus_redemande_en_boucle_fait_repartir_le_delai`, `le_focus_demande_pendant_que_le_bouton_est_cache`, `le_focus_de_l_utilisateur_n_attend_pas`, `le_delai_ne_vaut_que_dans_sa_fenetre` ; `tests/boutons_sensibles/delai.rs`, `une_demande_sans_effet_ne_referme_pas_le_delai`, `deux_demandes_ensemble_la_derniere_compte`, `le_delai_part_quand_le_controle_devient_sensible`, `le_delai_repart_chaque_fois_que_le_controle_devient_sensible`, `le_retour_compte_avant_le_premier_bouton_sensible`, `revenu_par_tab_rien_n_attend`, `deux_fenetres_gardent_chacune_leur_delai` |
| Une touche **tenue** ne clique qu'une fois un bouton sensible, d'où que vienne le focus ; tenue depuis une autre fenêtre, elle ne le clique pas si sa première répétition arrive dans les 500 ms du retour | les mêmes | `tests/boutons_sensibles.rs`, `une_touche_tenue_ne_clique_pas_apres_le_delai` ; `tests/boutons_sensibles/delai.rs`, `une_touche_tenue_ne_clique_qu_une_fois`, `une_touche_tenue_depuis_une_autre_fenetre_ne_clique_pas` |
| Un « oui » n'a ni le numéro, ni le focus de sa question ; un bouton sensible n'a pas ceux du bouton ordinaire dont il prend la place (« Installer maintenant » et « Rechercher »), ni ceux d'un bouton d'une autre page. Une question des Paramètres ouverte au clavier donne le focus à « Non » ; la réponse donnée au clavier, il revient au bouton de la question, une fois la touche relâchée : tenue, elle ne la rouvre pas | `src/dessin/controles/sensible.rs`, `sensible`, `src/dessin/parametres/general.rs`, `bouton_non`, `bouton_qui_demande`, `src/dessin/parametres.rs`, `page_montree`, `src/dessin/toutes_faites/simple.rs`, `boutons` | `tests/boutons_sensibles/delai.rs`, `un_bouton_sensible_ne_prend_pas_le_focus_de_celui_qu_il_remplace`, `parametres_le_oui_n_a_pas_le_focus_de_sa_question`, `parametres_apres_la_reponse_le_focus_revient_a_la_question`, `parametres_une_touche_tenue_ne_rouvre_pas_la_question`, `parametres_installer_n_a_pas_le_focus_de_rechercher`, `parametres_les_pages_n_ont_pas_de_numero_commun`, `fenetre_simple_un_bouton_ne_prend_pas_le_focus_d_un_autre`, `fenetre_simple_une_touche_tenue_ne_confirme_jamais` |
| Dans une fenêtre simple, Entrée valide le bouton d'accent de partout. S'il est sensible : pas pendant 500 ms après un focus posé par un autre programme n'importe où dans la fenêtre, ni après que le bouton a paru ou que la fenêtre est revenue au premier plan, et jamais par une touche tenue | `src/dessin/toutes_faites/simple.rs`, `valider`, `src/dessin/controles/sensible/focus.rs`, `entree_valide` | `tests/boutons_sensibles.rs`, `fenetre_simple_entree_de_loin_attend_aussi` ; `tests/boutons_sensibles/delai.rs`, `fenetre_simple_le_champ_quitte_n_efface_pas_le_delai`, `fenetre_simple_un_accent_sensible_qui_parait_attend`, `fenetre_simple_un_accent_sensible_revenu_attend_de_nouveau` ; `src/dessin/toutes_faites/simple.rs`, `rouverte_un_accent_sensible_attend_de_nouveau` |
| Un bouton sensible n'annonce plus aux lecteurs d'écran les actions qu'il refuse (« cliquer ») ; il annonce toujours le focus | `src/dessin/controles/sensible.rs`, `taire_les_actions` | `tests/boutons_sensibles.rs`, `un_bouton_sensible_n_annonce_plus_cliquer`, `src/dessin/controles/sensible.rs`, `on_n_annonce_plus_que_ce_qui_marche` |
| Un champ de mot de passe d'egui ne donne que des points à un lecteur d'écran, aussi pendant la frappe | egui (`TextEdit::password`) | `tests/boutons_sensibles.rs`, `un_mot_de_passe_ne_se_lit_pas_dans_l_arbre` |
| Sont sensibles dans la bibliothèque : « Installer maintenant » (Paramètres et fenêtre « est prête »), « Redémarrer maintenant », « Conserver », « Oui, effacer » (le journal), « Oui, rétablir » (les réglages), l'interrupteur des recherches de mises à jour (le couper retient les corrections de sécurité), « Annuler » un réglage (il peut rendre un accès que l'utilisateur vient de couper), le bouton qui confirme l'alerte du volet, les boutons rouges d'une fenêtre simple (« Confirmer » compris) et ceux que le logiciel marque (`BoutonSimple::sensible`) | `src/dessin/parametres/mise_a_jour.rs`, `bulles.rs`, `general.rs`, `src/dessin/alerte.rs`, `src/dessin/toutes_faites/simple.rs`, `prete.rs` | `tests/boutons_sensibles.rs`, `parametres_…`, `volet_confirmer_est_sensible`, `fenetre_simple_les_boutons_rouges_sont_sensibles`, `fenetre_simple_un_bouton_marque_est_sensible` |
| Un bouton rouge (`Genre::Danger`) ajouté sans `sensible` ne passe pas : chaque ligne de `src/` qui nomme ce genre est dans un `sensible(…)`, ou dans une liste de huit lignes, chacune avec sa raison (celles qui ne font que poser la question, et le dessin lui-même) | `src/dessin/` | `tests/boutons_rouges.rs`, `aucun_bouton_rouge_hors_de_sensible`, `un_bouton_rouge_oublie_se_voit` |
| Un interrupteur ajouté aux pages communes des Paramètres sans `sensible` ne passe pas : chacun est dans un `sensible(…)`, ou dans une liste de trois, avec sa raison (démarrer avec Windows, notifications, journal détaillé) | `src/dessin/parametres/` | `tests/oublis_des_parametres.rs`, `aucun_interrupteur_oublie`, `un_interrupteur_oublie_se_voit` |
| Une question restée ouverte (« effacer ? », « rétablir ? ») se referme quand la page change par la navigation, par `aller_a`, par `aller_a_par_recherche`, ou parce que la page montrée a disparu : son « oui » n'attend pas sur une page qu'on ne regarde plus. Pas tenu : un logiciel qui écrit lui-même le champ public `Parametres::page` laisse la question ouverte ; il passe par `aller_a` | `src/dessin/parametres.rs`, `montrer_la_page` | `tests/boutons_sensibles.rs`, `la_question_effacer_se_referme_en_changeant_de_page`, `la_question_retablir_se_referme_en_changeant_de_page` ; la page disparue : `tests/sans_fenetre_parametres/navigation.rs`, `une_page_disparue_referme_les_questions` |
| Pendant les premiers instants du volet, aucun geste ne compte, réglages compris | `src/bords/fenetres/volet.rs`, `gestes_permis`, `src/bords/fenetres/volet/app.rs`, `ui`, `src/dessin/volet.rs`, `volet` | `src/bords/fenetres/volet/essais_de_la_garde.rs`, `la_garde_retient_aussi_les_reglages`, `src/bords/fenetres/volet/demandes/essais.rs`, `la_fenetre_ne_laisse_changer_un_reglage_que_la_garde_levee` |
| Le pont lui-même n'est pas activé ici : aucune crate `accesskit_…` dans `Cargo.lock`. Un logiciel qui l'activerait de son côté n'est pas vu par cet essai, mais refusé par `verifier-branche` (VB-45), dans son `Cargo.lock` et ses `Cargo.toml` | `Cargo.toml`, `Cargo.lock` | `tests/securite.rs`, `le_pont_des_lecteurs_d_ecran_n_est_pas_active` |
| Le refus va au journal sans dire le bouton, son texte ni le programme ; un programme qui insiste ne remplit pas le journal (une ligne au premier refus, puis quand le total double) | `crates/ic-coeur/src/gestes/refus.rs`, `ligne_du_journal`, `src/bords/systeme/apparence.rs`, `appliquer` | `tests/boutons_sensibles.rs`, `un_refus_va_au_journal_sans_le_texte_du_bouton`, `crates/ic-coeur/src/gestes/refus.rs`, `le_premier_refus_puis_chaque_doublement` |

### Code sûr par défaut

- `unsafe` interdit dans tout l'espace de travail, autorisé seulement dans les bords, chaque bloc
  commenté (`[workspace.lints]` de `Cargo.toml`, `undocumented_unsafe_blocks`) ; le cœur et le
  dessin n'appellent jamais Windows (`tests/etages.rs`).
- `unwrap`, `expect`, `panic`, l'indexation et le découpage de chaînes sans contrôle sont refusés
  hors des essais (clippy, `-D warnings`, sur GitHub à chaque envoi).

## Ce qui n'est pas couvert

Dit franchement :

- **Un programme malveillant qui tourne déjà avec les droits de l'utilisateur peut presque
  tout faire** : lire et modifier les fichiers du logiciel, son journal et son sel, son registre,
  ses réglages ; arrêter le logiciel ; injecter du code dans son processus. Aucune parade ici ne
  vise ce cas.
- **Prise du verrou à l'avance** : un programme de la session qui crée `Local\<nom>-une-seule`
  avant le logiciel l'empêche de démarrer (déni de service), et une fenêtre de classe
  `<nom>-principal` à lui recevrait les arguments des seconds lancements. Les arguments ne doivent
  donc jamais porter de secret.
- **Les arguments transmis sont du texte non fiable** : la bibliothèque les borne et les vérifie,
  mais c'est le logiciel qui les interprète (`Horloge::recevoir_arguments`) ; il doit les traiter
  comme une ligne de commande tapée par n'importe qui (liste de ce qui est permis, aucun chemin
  ni commande exécutés tels quels). Un `WM_COPYDATA` capturé peut être rejoué : il n'est ni signé
  ni daté.
- **Un plantage dans le code du logiciel appelé par la fenêtre cachée arrêtait tout le
  processus** (relecture du 12 décembre 2026, constat 1) : corrigé, et toutes les procédures
  que Windows appelle sont désormais gardées (voir plus bas).
- **Ce que le nettoyage du journal laisse lire** (les trois premiers sont nommés dans
  `journal/coeur/tests/essais/coupees.rs`, `exception`, qui échoue si l'un ne sert plus) :
  - un lecteur, un nom ou un compte collé à une lettre ou à un chiffre, devant lui (`motC:\x`, `motNom`)
    ou, pour un nom, derrière lui (`Nomhttp:`) : c'est un autre mot ;
  - un serveur derrière un mot et ses séparateurs (`mot\\serveur`, `mot//serveur/partage`). Avec un
    partage écrit avec `\`, c'est un chemin relatif : il part, jusqu'au dernier `\` de la phrase ;
  - une adresse IPv4 derrière un mot et son point (`objet.1.2.3.4`) ;
  - `//serveur` seul, sans partage : `//mot` est un commentaire ;
  - un dossier ou un fichier que rien ne dit être un chemin : un seul `\` avant la fin de la phrase ou un
    signe comme `,`, `:`, `(` ou `=` (`dossier\x`, et `'~\dossier'` entre apostrophes), un chemin depuis la
    racine dont le premier dossier a un blanc (`\Mon dossier\x`), ou un chemin relatif dont chaque dossier,
    après le premier, commence par `n`, `r`, `t` ou `0` (`prive\notes\travail`) : il ressemble à une erreur
    sur plusieurs lignes ;
  - la fin du **dernier** nom d'un chemin de Windows sans lecteur, derrière son premier blanc ou son premier
    signe hors de `._-~$&+@!#{}')` : `Documents\x\Mon plan.txt` devient `<chemin> plan.txt`,
    `Documents\x\Plan,zorglub.txt` devient `<chemin>,zorglub.txt`, `HKCU\Software\Zorg,lub` devient
    `HKCU\<chemin>,lub` (rien ne dit où ce nom finit et où la phrase reprend ; un nom suivi d'un autre `\`
    part en entier) ;
  - ce qui suit une tabulation dans un chemin : elle le finit ;
  - **un chemin d'Unix**, dans les formes qui suivent, et elles seules à notre connaissance (figées par
    `ce_qui_se_lit_encore_d_un_chemin_d_unix`, `la_fin_qui_se_lit_encore_d_un_chemin_d_unix` et
    `ce_qui_se_lit_encore_derriere_une_lettre_et_deux_points`, `journal/coeur/tests/essais/chemins.rs`) :
    - *en entier*, le dossier personnel écrit autrement que `~/` ou `/home/` : `~nom/x`, `$HOME/x`,
      `${HOME}/x`, `$(HOME)/x`, `%h/x`, `$XDG_RUNTIME_DIR/x` ;
    - *en entier*, un chemin relatif : `Documents/x`, `../x`, `./~/x` (sauf ce qui y suit un dossier de
      `RACINES` derrière un signe, ou un `\`) ;
    - *en entier*, un chemin hors des dossiers de `RACINES` : `/usr/x`, `/etc/x` (sauf
      `/etc/NetworkManager`), `/dev/x` (sauf les dossiers de `RACINES` : `/dev/disk/by-…`,
      `/dev/mapper`…), `/proc/x`, `/sys/x`, et tout dossier posé à la racine du disque (`/donnees/x`), même s'il mène à un profil
      (`/usr/home/<nom>`, `/System/Volumes/Data/Users/<nom>` d'un Mac), et même s'il porte le nom d'un
      disque, d'un appareil ou d'un réseau : `/dev/vg-nom/x`, `/dev/cu.nom`, `/etc/wireguard/nom.conf`,
      `/etc/wpa_supplicant/x`, `/etc/cups/ppd/nom.ppd` ;
    - *en entier*, un chemin écrit sans aucun `/` : une unité de systemd
      (`run-media-nom-Disque.mount`, `dev-disk-by\x2dlabel-Disque.device`), l'écriture à deux-points d'un Mac
      (`Macintosh HD:Users:nom:x`), le nom d'un partage seul (`mtp:host=Telephone_de_nom`) ;
    - *en entier*, un chemin dont les `/` sont codés (`%2Fhome%2F<nom>`), ou dont le premier dossier connu est
      suivi d'un blanc (`/tmp/ x/y`, `/home/ x/y`) : c'est la phrase qui reprend ;
    - *en entier*, un dossier connu collé à une lettre ou à un chiffre : `mot/home/<x>`, `mot//tmp/x`,
      `-I/home/<x>`, `-L/tmp/x`, ou la couleur d'un terminal (`[32m/home/<x>`) ;
    - *la fin*, derrière un blanc, d'une adresse qui n'a pas trois `/` :
      `file://localhost/media/nom/Mon Disque/x` devient `<adresse> Disque/x` (`file:///media/nom/Mon Disque/x`
      part en entier, sous tout dossier) ; et de `file:///D%3a/Mon Disque/x`, `file:////nas/Mon Disque/x` et
      `file:///%TEMP%x/Mon Disque/x`, qui sont de Windows ;
    - *la fin*, derrière ce qui finit la phrase, même dans un nom : `:` et un blanc (`/tmp/Projet: x/y`),
      ` (os error`, une tabulation ou un retour à la ligne ;
    - *la fin*, derrière un `"`, `<`, `>`, `|` ou `»` du **dernier** nom : `/tmp/Disque "x"` devient
      `<chemin> "x"`. Suivi d'un `/` dans la même phrase, ce signe n'arrête rien ;
    - *la fin*, derrière `:` et un chiffre, `"`, `<`, `>`, `|` ou `»`, d'un chemin qui suit les règles de
      Windows : un dossier d'Unix écrit avec des `\` seuls (`\tmp\x:12 y`, et le blanc de son dernier nom ; `\/tmp\/x`, l'écriture du JSON,
      part en entier), un chemin qui commence par deux `/` hors de `RACINES` (`//usr/share/x 10:30:00 y`),
      une racine d'Unix collée à un mot dans un chemin de Windows (`a\b/tmp/x 10:30:00 y`) ou derrière une
      variable de Windows (`%TEMP%/var/x 10:30:00 y`) ;
    - à l'inverse, **un chemin d'Unix emporte la phrase qui le suit** jusqu'à un `:` et un blanc, dès qu'un `/`
      vient plus loin, même derrière un guillemet : `{"chemin":"/home/<nom>/x","erreur":"lecture/écriture"}`
      devient `{"chemin":"%USERPROFILE%\…"}`. Rien ne se lit de trop ; c'est l'erreur qui manque. Un chemin de
      Windows qui contient une racine d'Unix derrière un signe fait de même (`C:\Mes docs (a)/tmp/x:12 panne`
      devient `C:\…`) ;
    - *la fin*, d'après les mêmes règles, d'un dossier d'Unix derrière une lettre seule et `:` :
      `a:/tmp/x <Nom>/y` se lit comme sur le lecteur `a:` de Windows, et `-v /data/a:/home/<nom>/x 10:30:00 y`
      (un dossier donné à un conteneur) devient `-v /data/%USERPROFILE%\…:30:00 y`. Rien ne dit lequel des
      deux c'est ;
    - *la fin*, derrière `:` et un blanc, de deux assemblages où le mot annonceur n'annonce rien de plus :
      « n° » collé à un dossier (`/home/<nom> | n°/x.txt\/Mon Disque: numéro`), et « S/N » ou « série » devant une
      parenthèse ou un crochet (le point suivant). Avant que le chemin d'Unix parte en entier, un autre
      mot annonceur de la ligne cachait parfois cette fin, par hasard ;
  - derrière « S/N », « SN », « serial » ou un autre mot qui annonce toujours, derrière une option, et derrière
    un mot ordinaire suivi de son signe (`numéro: (usb) : 4C53…`, `clé: (usb) : 4C53…`), ce qui suit une
    parenthèse ou un crochet refermé : seul le dedans est pris pour le numéro (sauf si un mot ordinaire
    d'avant pèse aussi la suite : `serial number (usb) : 4C53…` part). `S/N (usb) : 4C53…` devient
    `S/N (#numéro-…) : 4C53…`, et `/tmp/x api-key S/N (usb) : 4C53…`
    devient `<chemin> : 4C53…`, même si un autre mot annonceur vient avant, derrière un blanc ; collé à un signe
    (`"api-key" (S/N [usb]) : 4C53…`), tout part, comme derrière la virgule d'une liste
    (`"serial", (usb) 4C53…`) ;
  - derrière un mot ordinaire entre guillemets et une virgule, une valeur dont les trois premiers mots ne
    ressemblent pas à un numéro (`("x-api-key", "zorglub")`), et la seconde valeur d'une liste, avec ou sans virgule
    (`"SN", "4C53…", "4C54…"`, `"SN", "4C53" 0001`, `"SN", ('4C53'), '0001'`) : la virgule n'y annonce
    qu'une valeur ou qu'un groupe, derrière un mot qui annonce toujours ou une option ; derrière un mot
    ordinaire, seulement ce qui ressemble à un numéro ;
  - toute valeur derrière un nom entre guillemets typographiques fermés par `»`, `”`, `’` ou `›` et une
    virgule (`«SN», "4C53…"`, `“serial”, "4C53…"`) ; et la seconde valeur d'une liste dont le nom porte son
    signe dans ses propres guillemets (`["SN:", "4C53", "0001"]` laisse lire `0001` ; la première se cache) ;
  - tout ce qui suit un mot annonceur, ou le nom d'une option, **collé à un signe qui ne le ferme pas et
    n'annonce rien**, même si un `:` ou un `=` vient ensuite (`ce_qui_se_lit_encore_derriere_un_signe_colle`,
    `journal/coeur/tests/essais/numeros.rs`), sauf derrière un mot qui finit par un point (« S.N. », « SN. »,
    « Ser. No. »), et sauf si le tout a une autre forme connue (`SN@4C53…` devient `<adresse>`).
    Au clavier, ce sont `!` (`serial!: 4C53…`), `$`, `%`, `&`, `+`, `,`, `/`, `;`, `?`, `@`, `^` et `~` ;
    ailleurs, tout autre signe (`…`, `•`, `·`, `–`, `—`, `™`…). Aucun n'est dans `DERRIERE_LA_CLE`
    (`journal/coeur/src/nettoyage/numeros.rs`), la liste de ce qui peut suivre le mot. Un signe de cette liste ne
    suffit pas si un autre signe le suit : `(SN), 4C53…` se lit. `}` et `*` ferment le mot, comme `)` et `]`
    (`{serial}: 4C53…`, `**Serial**: 4C53…`, `**--token:** secret` se cachent), et `|` finit sa case (le point
    suivant) ;
  - ce qui suit un `;` derrière un mot annonceur ou le nom d'une option, même derrière un blanc, son `:`
    (`S/N: ; 4C53…`) ou la virgule d'une liste (`["SN:",;4C53…`) : ce signe finit un champ ;
  - **dans un tableau**, ce qui n'est pas la case juste à droite du mot, sur la même ligne
    (`ce_qui_se_lit_encore_dans_un_tableau_ou_une_liste`, `journal/coeur/tests/essais/entourage.rs`) :
    `| Serial | 4C53… |` se cache, mais se lisent la case d'après, si un blanc la sépare de la valeur
    (`| Serial | 4C53 | 0001 |` laisse lire `0001`), même derrière une case vide (`| Serial | | 4C53… |`), celle d'à
    côté si autre chose suit le mot dans la sienne (`| Serial / Nom | 4C53… |`), et toute valeur à une autre ligne que le
    titre de sa colonne (`| Nom | Serial |`, puis `| usb | 4C53… |`) ;
  - à l'inverse, **des cases collées, sans blanc, partent ensemble** : un `|` collé entre deux lettres ou chiffres
    fait partie de la valeur. `INFO|serial|port ouvert|COM3` devient `INFO|serial|#numéro-…` : un journal en colonnes
    collées, dont une case est un mot qui annonce toujours, perd toute la fin de sa ligne
    (`la_case_qui_suit_le_mot_se_cache`) ;
  - de même, **la case à droite d'un mot qui annonce toujours part, même si ce n'est pas sa valeur** :
    le titre voisin (`| Serial | Nom |` cache `Nom`), et ce qui suit un `|` écrit pour autre chose
    (`app --token | grep x` cache `grep x`) ; un mot qui y annonce sa propre valeur reste lisible
    (`| Serial | Clé: x |` ne cache que `x`). Derrière un mot ordinaire nu, seulement ce qui ressemble à un numéro
    (`| clé | usb branchée |` se lit), de même s'il est fermé par `}` ou `*` avant son signe (`| **Clé** : | absente |`,
    `{key}: | absente` se lisent) ; suivi aussitôt de son signe, ou en option, tout (`| Clé : | absente |`,
    `| **Clé :** | absente |`, `| --key | usb |`) ;
  - **la case derrière une flèche, si `}` ou `*` ferme le mot avant elle** : `{SN}->|4C53…` et
    `| **Serial** => | 4C53… |` se lisent (`SN => | 4C53…` et `| **Serial** : | 4C53… |` se cachent) ;
  - **la case derrière deux signes dont une flèche, ou derrière un `\`** : `| Clé := > | 4C53… |`,
    `| Clé ==> | 4C53… |` et `S.N.\|4C53…` se lisent (audit n° 23, R23-1 et R23-2) ;
  - **un groupe qui commence par un `|`, derrière la virgule d'une liste, si `}` ou `*` ferme le nom** :
    `"**serial**", (|zorglub| 4C530001234`, `"{serial}", [|zorglub| 0001` et `"**--token**", (|zorglub| 0001` se
    lisent en entier (audit n° 23, A23-1) ; de même derrière une option suivie d'un groupe vide
    (`"--token", ()|4C530001234`). `"serial", (|zorglub| 4C530001234` se cache ;
  - **la case d'une liste dont le nom porte son signe, si un groupe nommé, un `>` ou un `\` la sépare de la virgule** :
    `["SN:", Some(|zorglub`, `["SN:", ok(|4C530001234|)`, `["SN:",>|zorglub` et `["SN:",\|zorglub` se lisent (audit
    n° 23, A23-2) ; `["SN:",|zorglub` se cache. Aucun essai ne fige encore ces trois derniers points ;
  - **le prix de `}` et de `*`** : la phrase qui suit un mot qui annonce toujours part, comme derrière `)` et `]`
    (`{serial} manquant dans le gabarit` devient `{serial} #numéro-…`, `**Série** terminée en 3 s` devient
    `**Série** #numéro-…`) ;
  - une valeur derrière une parenthèse ou un crochet vides (`SN: () 4C53…`, `SN: [] 4C53…`, `"SN" () 4C53…`),
    sauf derrière la virgule d'une liste (`"SN", () 4C53…` se cache ; audit n° 19, A19-1). Un mot ordinaire sans
    signe pèse, lui, tout ce qui suit : `numéro () 4C53…` se cache ;
  - la fin d'une valeur derrière un nom de chemin qui porte un mot annonceur, si un second mot suit et
    qu'un `;` ou un `|` coupe la valeur (`D:\\Clé ("clé", "n° 4C53; 0001234")` laisse lire `0001234`) ; et
    un numéro derrière deux mots annonceurs dont le second est suivi d'un groupe vide
    (`'SN', S.N.() 4C53…`) ;
  - la suite d'**un numéro donné en groupe** (`ce_qui_se_lit_encore_pres_d_un_groupe`,
    `journal/coeur/tests/essais/groupes.rs`) si le groupe est écrit sur plusieurs lignes, est cité dans un
    texte (`"SN", "['4C53', '0001']"`), ou vient derrière un signe et non une virgule
    (`"SN": ('4C53', '0001')`), ou commence par un `|` derrière un mot ordinaire ou un nom qui porte son signe
    (`"clé", (|4C530001234| 0001` et `["SN:", (|4C53| 0001` laissent lire `0001`) ; et, derrière un
    groupe refermé et un signe, un texte dont les trois premiers mots ne ressemblent pas à un numéro
    (`"serial", (usb) : zorglub`, `("serial", (usb)) zorglub`, `"serial", (usb) : a b c 4C53…`), ou un numéro
    derrière une soixantaine de signes
    (`"SN", (usb) : ****…4C53…`) ;
  - derrière un nom déjà caché qui contient, collé à lui ou derrière un simple blanc, le mot qui annonce un
    numéro : une valeur dont les trois premiers mots ne ressemblent pas à un numéro. Sans cela, l'erreur
    écrite là ne se lirait plus. Les noms concernés, hors des cas du point suivant : un chemin à lecteur (`D:\Série : ABC`,
    `D:\x api-key: secret`), du réseau (`\\nas\x\api-key: secret`), sous le profil de Windows
    (`C:\Users\exemple\api-key: secret`), ou une adresse (`nas-serial.example.com : ABC`,
    `https://…/x?key: secret`), une variable (`%ZORG%\api-key: secret`), un appareil de Windows
    (`\Device\x\api-key: secret`) ou un appareil (`hid#zorg-serial: ABC`). Un chemin d'Unix, seulement si
    le mot est dans le nom lui-même, sans blanc (`/home/<nom>/x/api-key: secret`, `file:///data/Clé: secret`),
    même si un dossier d'avant a un `:` (`/home/<nom>/a.rs:12:5/api-key: secret`), ou si un chemin de Windows
    écrit avant lui l'a pris (`C:\x.txt vers /tmp/x/api-key: secret`). **Le secret d'une option se cache**
    derrière ces noms comme ailleurs (le point « un secret derrière un mot qui n'annonce pas un numéro » et ses
    exceptions). Se lit donc :
    - *en entier*, **un secret sans aucun chiffre** (`D:\x\api-key: secret`), ou fait de morceaux de trois
      signes au plus avec moins de quatre chiffres (`D:\x\api-key: a1b`, `D:\x\api-key: a1b c2d`) ;
    - *en entier*, un vrai numéro après trois mots : `D:\Clé : valeur lue pour ce disque 4C530001234` ;
  - à l'inverse, **l'erreur derrière un nom caché qui contient un mot annonceur part**, en `#numéro-…` :
    - derrière un chemin sans lecteur, de Windows ou d'Unix, caché en `<chemin>` : `Documents\x\Clé : disque plein`,
      `/media/x/Clé : disque plein`, `/var/lib/x/id.key : accès refusé`. Rien ne dit si le mot est un nom ou
      la phrase que le chemin a avalée ;
    - derrière un chemin d'Unix, s'il a un blanc, où que ce soit (`/home/<nom>/Mon Dossier/Clé : disque plein`),
      ou un signe dans son dernier nom (`/home/<nom>/api+key : refus`). Un nom du réseau dont le serveur
      s'appelle comme un dossier d'Unix en est un (`//media/films/Mon Dossier/Clé : disque plein`), et une
      adresse où un tel dossier ou un `|` s'écrit aussi (`https://…/home/<x>?key: refus`,
      `https://…/a|key: refus`) ;
    - derrière tout nom, si un blanc, `,`, `;` ou `(` précède ce mot (`D:\Ma Clé : disque plein`), si
      l'erreur a un code de quatre chiffres dans ses trois premiers mots (`D:\key : erreur 1920` ;
      `erreur 12` se lit), ou si le nom continue plus de 1 024 signes après lui (sauf si un `/` suit ce mot).
      Sans lecteur, ou d'un appareil (`hid#…`), un nom de plus de 1 024 signes avant ce mot fait de même ;
    - derrière un mot annonceur, un mot sans blanc de plus de 1 024 signes passe pour un numéro : le lire en
      entier à chaque annonceur (`n°n°n°…`) prendrait un temps qui croît comme le carré de la ligne. De
      même, derrière un nom caché qui contient ce mot, une erreur de plus de 1 024 signes sans `:` ni `=` ;
  - une donnée derrière une marque que le texte d'origine écrivait déjà : la marque passe telle
    quelle, et rien ne commence dedans. Relire nos propres marques effacerait la phrase derrière un
    chemin déjà caché. Un logiciel n'écrit donc jamais lui-même une de nos marques
    (`docs/MIGRATION.md`). Ce qui se lit alors, et que l'essai de la garantie excuse, rien de plus
    (`exception_declaree`, `journal/coeur/src/nettoyage/essais.rs`) :
    - derrière un chemin abrégé (`C:\…`, `%TEMP%\…`) et un blanc, `:` ou un autre signe qu'un
      séparateur : `C:\… Zorglub\plan.txt`, `C:\…:8080\Zorglub`, `C:\…-Zorglub\plan.txt` ;
    - derrière `#numéro-…`, une donnée collée, même par un séparateur :
      `#numéro-1a2b3c\Zorg\lub\plan.txt` ;
    - derrière un dossier du profil (`%USERPROFILE%`, `%LOCALAPPDATA%`, `%APPDATA%`, `%TEMP%`), une
      donnée collée sans séparateur, en partie : `%USERPROFILE%zorglub@example.com` devient
      `%USERPROFILE%zorglub@<adresse>`.
    La donnée est cachée derrière `#numéro-…` ou un dossier du profil et un blanc
    (`%TEMP% Zorg\lub\plan.txt`), et collée par un séparateur à toute autre marque que `#numéro-…`
    (`C:\…\Zorglub\x`, `%TEMP%\Zorglub\x`, `<réseau>\Zorglub\x`) ;
  - le nom d'une machine que le logiciel n'a pas donné à cacher, seul ou avec un port
    (`zorglub:8080`, `qarvo.example`) ; le nom d'un dossier, d'un fichier ou d'un appareil seul ; un
    numéro de téléphone que rien n'annonce (aussi dans `journal/LISEZ-MOI.md`) ;
  - un secret derrière un mot qui n'annonce pas un numéro (`token: secret`, `password: secret`), **sauf dans
    le nom d'une option** : derrière `--api-key`, `--token`, `--password`, `--passphrase`, `--client-secret`
    (`option`, `journal/coeur/src/nettoyage/numeros.rs`), ce qui suit se cache avec ou sans chiffre, avec
    `:`, `=` ou un blanc, hors des formes de la liste ci-dessous.
    Le nom d'une option commence par `-`, derrière un blanc, le début du
    texte ou l'un des signes `"`, `'`, `` ` ``, `(`, `[`, `{`, `,`, `;`, `=`, `|`, `*`. Un mot annonceur écrit
    dans le secret ne le coupe pas (`D:\x --password: D:\Clé : secret`). Se lisent donc encore
    (`ce_qui_se_lit_encore_pres_d_une_option`, `journal/coeur/tests/essais/options.rs`) :
    - une option d'une lettre (`-p secret`, `-k secret`), au pluriel ou d'un autre nom (`--tokens secret`,
      `--bearer secret`, `--credential secret`) ;
    - un secret collé au nom de l'option (`--passwordsecret`) ;
    - une option écrite avec un tiret long (`–token secret`) ou à la façon de Windows (`/token secret`),
      collée à un autre signe (`args:--token=secret`, `<--token secret>`), collée devant un signe qui ne la
      ferme pas (`--token!: secret` ; le point plus haut), coupée (`--pass-word secret`,
      `--api key secret`), ou dont le mot n'est pas le dernier du nom (`--user:token secret`,
      `--token/secret`, `--x-token[0]=secret`) ; un nom d'option de plus de 1 024 signes ; une option derrière
      un `\n` écrit en toutes lettres (`x\n--token secret`) ;
    - un secret fait seulement de signes, ou les signes qui le commencent ; un secret que seul sépare du nom un
      signe de contrôle ou qui ne s'affiche pas ;
    - un secret derrière une virgule sans guillemet (`--token,secret`, `[--token, secret]`) ;
    - un secret qui ne ressemble pas à un numéro, à la ligne suivante, si ni `:`, ni `=`, ni la virgule d'une
      liste ne finit la première (`--token`, ou `--cle number`, puis `secret` à la ligne) ; tout secret, si la
      première finit par un `\`, un accent grave, un guillemet ouvert (`--token \`, `--token=\`, `--token "`) ou
      un autre signe (`(`, `[`, `{`, `,` sans guillemet, `;`, `|`, `*`, `&`) ; et la suite d'un secret écrit sur
      plusieurs lignes ;
    - un secret derrière un signe qui n'annonce rien (`--token&secret`, `--token%20secret`), ou
      dont une liste JSON sépare le nom (`{"key":"--token","value":"secret"}`) ;
    - la fin d'un secret qu'un `;`, un `|` ou son propre guillemet coupe (`--password=zorg|$secret`,
      `--password "zorg\" secret"`), et tout un secret qui commence par un `;`
      (`--password=;secret`) ou par ce qui se referme aussitôt (`--password=()secret`, et derrière la virgule d'une
      liste, `"--token", () secret`, `"--token", {} secret`) ;
      de même la suite d'une
      parenthèse, d'un crochet ou d'un guillemet refermé (`--password=(ab) secret`, `--serial (usb) : secret`) ;
    - dans trois de ces cas, parfois plus que derrière le même mot sans tiret. Seul se lit ce qui vient
      après la valeur de l'option, jamais la valeur elle-même (`journal/coeur/tests/essais/options.rs`) :
      - ce qui suit un groupe derrière la virgule d'une liste : derrière `"cle", (4C530001234) : zorglub`,
        tout part ; `"--cle", (4C530001234) : zorglub` laisse lire `zorglub`, que 852a269 cachait. L'option
        prend le groupe, et lui seul, comme le fait `"SN"` (`une_option_laisse_lire_ce_qui_suit_son_groupe` ;
        audit n° 20, A20-1) ;
      - la suite d'une valeur refermée : derrière `cle "ab" zorglubserial--token`, tout part ;
        `--cle "ab" zorglubserial--token` laisse lire `zorglub`. Sans tiret, `cle` n'annonce rien au premier
        passage ; la marque posée derrière `--token` le fait annoncer au second. L'option, elle, a déjà pris
        `"ab"` ;
      - la ligne suivante : `cle number`, puis `zorglub --serial x` à la ligne. La marque posée derrière
        `--serial` y fait annoncer `number` (et non `cle`) au second passage. Derrière `--cle`, comme derrière
        toute option (`--token number`), `number` est la valeur et il est déjà caché : `zorglub` se lit.
      Dans les deux derniers exemples, `zorglub` partait avant ce changement (852a269), par ce seul hasard ;
      mais la valeur, elle, se lisait dans `--cle number`, et dans `--cle "ab" zorglub`, sans autre mot
      (`une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot` ; audit n° 19, A19-3) ;
  - un numéro à la ligne suivante, si le mot est entre guillemets droits sans signe (`"SN"`, puis `4C53…`), ou si
    la première ligne finit par une ouverture, un second signe ou `;` (`S/N (`, `S/N: "`, `S/N = :`, `S/N;`) ;
  - à l'inverse, l'erreur derrière un groupe part si aucun signe ne l'en sépare
    (`"SN", ('4C53') disque plein`), si le mot est ordinaire (`"clé", ('4C53') : disque plein`), si elle
    ressemble à un numéro (`: erreur 1234`), si le groupe n'est
    jamais refermé, s'il n'a ni lettre ni chiffre (`"serial", ['***'] : accès refusé`), ou s'il contient
    un autre mot annonceur, ou parfois un chemin (`"SN", ("série 4C53", 1) : disque plein`) ;
  - de même, **l'erreur derrière une option part** (`--token : absent`, `--key-file x : introuvable`,
    `--no-password : refusé`), comme celle d'un nom où le mot suit un tiret, lui-même derrière un blanc
    ou l'un des signes ci-dessus (`D:\Mon --Série : accès refusé`, `D:\a,-clé : absent`,
    `https://…/a?b=-key : absent`). Un secret sans guillemet emporte les options qui le suivent
    (`--password secret --serial 12`), et `"--token=secret"` le reste de sa liste d'arguments ;
  - un chemin relatif au dossier courant d'un lecteur (`C:Zorglub\plan.txt`) ;
  - derrière un chemin et ` : `, un dossier à un seul `\` (`C:\A : Zorglub\x`) : c'est la phrase
    qui reprend, et ce dossier est celui du cas d'au-dessus, que rien ne dit être un chemin ;
  - la fin d'une donnée qui commence dans une autre de la même sorte, à plus de 1 024 lettres de la
    fin de celle-ci (`RELUES`, `journal/coeur/src/texte.rs`) : tout relire prendrait un temps qui
    croît comme le carré de la ligne.
  Rien ne s'y lit, mais **quelques lignes sur un million environ**, faites de mots annonceurs, de guillemets
  ou de marques collés, changent encore au second nettoyage : l'empreinte change, ou davantage est caché
  (`S/N:\4C53" série"`, `S/N://-<adresse>;<adresse>` ; `ce_qui_change_encore_au_second_nettoyage`,
  `journal/coeur/tests/essais/numeros.rs`).
  L'audit n° 18 en trouve 4 sur 1 600 000 lignes tirées au hasard, contre 224 avant ce changement. Un message
  coupé à `MESSAGE_MAX` (16 000 signes) change aussi si la coupe tombe au milieu d'une marque : l'empreinte
  abrégée passe pour un numéro et en reçoit une autre (même essai ; audit n° 19, A19-2).
  Ce que nos tirages montrent, et rien de plus (`docs/MUTATIONS.md`, « Comparer deux versions ») :
  sur 24 810 810 lignes tirées avec trois graines, 2 laissent lire une donnée que 8a7287d (avant la
  refonte) cachait. Dans les deux, un nom collé à un mot, que 8a7287d emportait par hasard avec le
  chemin voisin. D'autres tirages en trouvent d'autres : l'audit n° 9, avec ses propres formes, 42 sur
  300 000, toutes des données collées bout à bout sans rien entre elles.
  De même, un mot privé derrière un mot ordinaire sans signe, qui ne ressemble pas à un numéro (`numéro zorglub`,
  `clé` puis `zorglub` à la ligne suivante), se lit ; a66359f le cachait parfois, par la marque d'un
  numéro voisin, dont les chiffres le faisaient annoncer au passage suivant. Ce hasard change avec chaque forme
  neuve (`docs/MUTATIONS.md`, « Après le vingtième audit de suivi »).
- **Le temps du nettoyage sur une ligne hostile** : une ligne faite d'un mot annonceur et d'un signe répétés
  (`serial*serial*…`, `n°*n°*…`) prend jusqu'à onze fois plus de temps depuis que `}`, `*` et `|` comptent (audit
  n° 21 : 269 ms contre 33 pour 64 000 signes de `serial*`). Le temps reste proportionnel à la longueur, et un message
  est coupé à `MESSAGE_MAX` (16 000 signes). Aucun budget écrit ne le mesure.
- **Un `WM_POWERBROADCAST` fabriqué** par un programme de la même session, avec une adresse
  fausse, ferait lire une adresse invalide (`src/bords/icone/horloge/principal.rs`, `ICONE`) : le
  logiciel s'arrêterait. Windows ne le permet pas à un programme aux droits plus faibles ; un
  programme aux mêmes droits peut de toute façon arrêter le logiciel.
- **Le sel est rangé à côté du journal** : qui lit le dossier peut essayer un nom deviné et voir
  s'il donne le même code (6 chiffres hexadécimaux). Le sel protège le journal ou le rapport qui
  part sans lui (dépannage), pas le dossier lui-même.
- **La déclaration du journal** contient le chemin complet du journal (donc le dossier du
  profil). Elle reste sur le PC ; le programme qui la lit (aujourd'hui KVMSoft) doit vérifier que
  le chemin déclaré est bien un journal attendu avant de le lire ou de l'envoyer ailleurs.
- **Les mots qui annoncent un numéro** ne sont écrits dans la table qu'en français et en anglais (et
  « Seriennummer »), et ne sont reconnus que s'ils sont dans la table `ANNONCEURS`, ou `SECRETS` dans le nom d'une
  option (`journal/coeur/src/nettoyage/numeros.rs`). Écrits en pleine chasse (`ＳＮ`, `：`), avec une
  lettre d'un autre alphabet qui leur ressemble (un s cyrillique), en code du Web (`num&eacute;ro`) ou avec le
  signe `№`, ils ne sont pas reconnus : les
  messages sont écrits par le logiciel et par Windows, pas par un adversaire, et un message
  traduit dans une autre écriture n'emploie de toute façon aucun mot de la table (relecture du
  nettoyage, plus bas, constat 7). Les chiffres d'une autre écriture, eux, comptent
  (`CHIFFRES_MIN`). De même, une adresse e-mail écrite avec l'arobase en pleine chasse (`nom＠domaine`) se lit : seul
  `@` fait une adresse (`journal/coeur/src/nettoyage/adresses.rs`). Un numéro que rien n'annonce n'est caché que s'il a la forme d'un compte,
  d'une longue suite hexadécimale ou d'un identifiant unique. Restent aussi, volontairement : une
  lettre collée derrière un annonceur fait de lettres seules (`SNABC123`, `SerialABC123`,
  `numéroABC123`) : elle le prolonge en un autre mot (« SNMP », « serialize », « numérotation »),
  ce n'est plus l'annonceur (derrière un annonceur écrit avec un signe, `N°ABC123`, elle se pèse
  comme un chiffre) ; ce qui est collé derrière un annonceur, ou derrière le guillemet ou la
  parenthèse qui le ferme, et dont les morceaux ne ressemblent pas à un numéro (`n°123`,
  `serial0`, `key1`, `N°ABC`, `[SN]7` ; mais pas derrière un mot qui finit par un point : `S.N.123`
  est caché) : un choix assumé, la règle des morceaux
  (`ressemble_a_un_numero`) appliquée au collé, pour que les noms du code (`serial0`, `key1`) et
  les petits numéros (« n°2 », « page n°3 sur 12 ») restent lisibles ; ce n'est pas « comme
  derrière un blanc » pour un annonceur qui annonce toujours, qui derrière un blanc cache tout
  (`serial 0` est caché) ; derrière un point, un tiret, un souligné, `>`, `\` ou une ouverture (`(`, `[`, `{`, `<`,
  un guillemet) collés à un mot ordinaire de la table, une valeur dont les morceaux ne ressemblent
  pas à un numéro (`numéro-ABCD`, `n°(3)`, `n°{3}`, `numéro>2`), lisible comme derrière un blanc ; une valeur
  derrière une virgule collée au mot, sans guillemet (`S/N, 7XYZ1234`), sauf derrière un mot qui finit par un
  point : une virgule sépare une énumération (`SN, n° 4`) ; des écritures absentes de
  la table, rares (`Ser No 12345` sans son point, `N.º 12345678`, `S / N : AB`, `S-N: AB`), et des chiffres tous séparés
  (`numéro 0 6 1 2 3 4 5 6 7 8` : trois morceaux d'un chiffre) ; ce qui suit un champ ouvert après
  un signe par un guillemet ou une parenthèse, et refermé (`numéro : (555) 000-0000` garde
  `000-0000` : la fin du champ du constat 8). Et un annonceur que prolonge une lettre n'est plus
  le même mot : `séries : AB12-3456` reste lisible, parce que le pluriel prolonge « série » (fixé
  par `journal/coeur/tests/essais/numeros.rs`, `ce_qui_n_est_pas_vraiment_annonce_reste`). Le
  reconnaître obligerait à accepter un « s » derrière chaque mot annonceur : « clés : 3 »,
  « numéros : 4 », « séries : 3 essais » seraient cachés aussi. Un annonceur au pluriel annonce
  presque toujours une phrase ou un compte ; un numéro de série, lui, s'annonce au singulier.
- **Un nom écrit avec un signe visible au milieu** n'est pas reconnu : une espace insécable
  (`Hél ène`), un saut de paragraphe (U+2028), un signe braille vide (U+2800). Ils s'affichent
  (ou coupent la ligne) : ce n'est plus le même mot à l'écran, comme `Hél-ène`. Seuls sont sautés les
  signes qu'Unicode dit « à ignorer », ceux d'annotation (U+FFF9 à U+FFFB), ceux de contrôle, un accent
  posé, et une lettre illisible (`?`, `�`).
- **Le rapport enregistré** : entre le choix du fichier et son écriture, un programme de la
  session pourrait remplacer le fichier choisi par un lien ; l'écriture suivrait ce lien. Même
  cas que le premier point.
- **Une copie ordinaire depuis un champ** (Ctrl+C) entre dans l'historique du presse-papiers de
  Windows, comme dans tout logiciel, et l'ancien contenu n'est pas remis : c'est ce que demande
  l'utilisateur (C-142). Un champ qui montre un secret doit être un champ de mot de passe, que
  egui refuse de copier ; c'est au logiciel de le choisir.
- **Les boutons sensibles** (plus haut) n'arrêtent que les demandes venues par le pont des lecteurs
  d'écran. Restent :
  - les vrais clics fabriqués (`SendInput`), que rien ne distingue de la souris : seules les gardes
    de temps (`GARDE`, le délai de l'alerte) les gênent ;
  - le **focus** : un autre programme peut le poser sur un bouton sensible (un lecteur d'écran en a
    besoin). Entrée et Espace n'y font rien pendant 500 ms ; **après**, un appui de l'utilisateur qui
    croit être ailleurs fait partir le bouton. Le contour de focus se voit ;
  - une touche **tenue depuis une autre fenêtre** dont la première répétition arrive plus de 500 ms après
    le retour (un délai de répétition plus long que celui d'origine, réglé dans Windows) : egui n'a pas vu l'appui et la prend
    pour neuve. Un bouton ordinaire, lui, la prend toujours pour neuve : au pire, une question s'ouvre ;
  - deux contrôles **sensibles** d'un logiciel dessinés tour à tour à la même place : ils ont le même
    numéro, donc le même focus et le même délai. De même une ligne de liste qui prend la place de celle qu'on
    vient d'effacer, et, dans une fenêtre simple, une même clé pour un autre objet. Donner à chacun le
    sien (`docs/MIGRATION.md`) ;
  - un logiciel qui pose **lui-même** le focus sur un bouton sensible : aucun délai. La bibliothèque ne le
    fait jamais, et `docs/MIGRATION.md` l'interdit ;
  - ce qui n'est pas marqué : les briques du volet, les lignes du petit menu (« Quitter » compris)
    et les interrupteurs des Paramètres sont ordinaires, pour qu'un lecteur d'écran s'en serve, sauf
    celui des recherches de mises à jour (le couper retient les corrections de sécurité). Un logiciel
    marque les siens, s'ils donnent un accès ou coupent une protection.
    Dans le volet et le petit menu, `GARDE` les refuse pendant les 250 premières millisecondes,
    quelle que soit l'origine du clic, réglages compris (`src/dessin/volet.rs`, `volet` ;
    `la_garde_retient_aussi_les_reglages`) ; après, ils comptent. Un logiciel ne peut pas marquer
    une brique : celle qui doit l'être passe par
    `Brique::ChoixIllustre` avec `confirmer` ; le petit bouton d'une brique « appareil » se marque par
    `PlusAppareil::bouton_sensible` (`volet_le_bouton_d_un_appareil_se_marque`) ;
  - un bouton sensible **oublié**, s'il n'est pas rouge. `tests/boutons_rouges.rs` refuse un
    `Genre::Danger` hors de `sensible` ; il ne peut rien dire d'un bouton qui installe, redémarre,
    conserve ou confirme dans une autre couleur, ni d'un rouge peint sans ce genre. Pour ceux-là, rien
    que la relecture, et les changements types n° 4 et 5 de `docs/ORGANIGRAMME.md` (§15). De même,
    `tests/oublis_des_parametres.rs` voit un interrupteur oublié dans les pages communes, pas un menu ni un
    bouton qui couperait une protection. Chez un logiciel, aucun
    essai d'ici ne cherche ses boutons, rouges ou non ;
  - la **lecture** : le pont activé, tout programme de la session pourra lire les textes des fenêtres (un
    rapport « Signaler un problème », un code montré). **Accepté** (Atelier Master, 16 déc.) : un lecteur
    d'écran a besoin de tout lire, et un programme de la session peut déjà photographier l'écran. Un
    secret ne s'affiche donc jamais en clair : il va dans un champ de mot de passe ;
  - l'**écriture** : le pont activé, tout programme de la session pourra remplacer le texte d'un champ
    (`SetValue`), sans lui donner le focus, et déplacer un curseur. Ici : la recherche des Paramètres, le
    champ d'une fenêtre simple, le texte d'un rapport que l'utilisateur relit. Aucun n'agit sans
    un bouton. Chaque logiciel dit, pour les siens, ce qu'un texte changé peut faire et si un bouton
    sensible le valide (`docs/MIGRATION.md`, « Les boutons sensibles »). Un champ placé dans
    `sensible` refuse cette écriture (`un_champ_sensible_ne_s_ecrit_que_par_l_utilisateur`) ;
  - un contenu sensible qui **lit lui-même** Entrée ou Espace : il ne les voit pas tant qu'ils sont retenus
    (pendant un délai, répétés, ou quand le contrôle qui a le focus reste à dessiner). Ils reprennent leur
    place, dans l'ordre, pour le reste de la fenêtre ;
  - un **vrai lecteur d'écran** n'a pas été essayé. Un bouton sensible n'annonce plus « cliquer » : si un
    lecteur n'active un bouton que par cette demande, et jamais par la touche, le bouton lui devient
    inaccessible. À essayer avant d'activer le pont, et à revoir si c'est le cas.
- **Les polices** sont lues dans le dossier de Windows (retrouvé par `WINDIR`) et analysées par
  egui et skrifa, sans essai au hasard de notre part.
- **Les bibliothèques système** chargées par les dépendances (OpenGL) suivent l'ordre de recherche
  de Windows : le logiciel doit être installé dans un dossier où l'utilisateur ordinaire ne peut
  pas écrire (règle de l'installateur, hors de cette bibliothèque).
- Les essais du verrou et des fenêtres cachées tournent sur ce PC ; l'essai du vrai presse-papiers
  et celui des vraies fenêtres ne tournent que sur GitHub.

## Les zones sensibles

| Zone | Fichiers | Pourquoi |
|---|---|---|
| Arguments d'un autre programme | `src/bords/unique.rs`, `crates/ic-coeur/src/gestes/lancement.rs` (bornes, décodage, ce qui se dit), `src/bords/icone/horloge/principal.rs` (réception), `src/bords/icone/decodage.rs` (jeton) | donnée d'un autre processus, lue à une adresse donnée par Windows (`unsafe`) |
| Messages Windows de la fenêtre cachée | `src/bords/icone/zone.rs`, `src/bords/icone/horloge/principal.rs` | n'importe quel programme de la session peut poster ou envoyer un message |
| Presse-papiers | `src/bords/presse_papiers.rs`, `src/bords/systeme/presse_papiers.rs`, `crates/ic-coeur/src/gestes/presse_papiers.rs`, `crates/ic-coeur/src/gestes/signaler/sortie.rs` | contenu écrit par n'importe quel logiciel (aussi celui d'un autre PC, par un KVM) ; texte privé qui sort |
| Fichiers écrits | `src/bords/fenetres/signaler/sortie.rs`, `src/bords/systeme/enregistrer_sous.rs`, `src/dessin/capture.rs` | écriture sur le disque |
| Dossier choisi | `src/bords/systeme/dossier.rs` | chemin venu des réglages et de l'utilisateur |
| Journal | `journal/` (tout) ; surtout `journal/src/disque/vrai.rs`, `journal/src/sel.rs`, `journal/src/ecrivain.rs`, `journal/src/plantage.rs`, `journal/coeur/src/nettoyage/` | données privées, fichiers partagés entre processus, liens |
| Clics d'un autre programme | `src/dessin/controles/sensible.rs`, `sensible/focus.rs`, `crates/ic-coeur/src/gestes/refus.rs`, et chaque bouton qui installe, efface ou confirme | tout programme de la session peut en demander un, dès que le pont des lecteurs d'écran est activé |
| Registre | `src/bords/systeme/registre.rs`, `crates/ic-coeur/src/theme/registre.rs`, `journal/src/bord/appels.rs` | valeurs modifiables par l'utilisateur |

**Zones de très haute sensibilité (règles de sécurité, point 17) : aucune aujourd'hui.** La
bibliothèque ne tourne jamais avec des droits élevés (le journal refuse même d'écrire pour un
programme administrateur ou un service), ne reçoit rien du réseau ni d'un autre PC (le
presse-papiers rempli par un KVM est lu comme n'importe quel presse-papiers, borné et vérifié),
ne télécharge ni n'installe rien, et ne manipule aucun secret (le sel du journal n'ouvre aucun
compte). Cela change dès qu'une de ces quatre choses entre dans la bibliothèque.

## Les briques à surveiller

Dépendances du code livré (`Cargo.toml`, versions figées par `Cargo.lock`) :

| Brique | Pourquoi la surveiller |
|---|---|
| `egui`, `epaint`, `eframe`, `egui-winit`, `egui_glow` 0.37 | tout le texte affiché, les champs (collage), les polices ; un lien d'egui ne doit jamais ouvrir d'adresse (option `links` coupée) |
| `winit` 0.30, `raw-window-handle` 0.6 | les fenêtres et leurs messages |
| `windows` 0.62 | toutes les fonctions de Windows appelées (`unsafe`) |
| `skrifa` 0.44 | lit les fichiers de polices du PC |
| `image` 0.25 (PNG seulement) | n'écrit que les captures de documentation ; ne lit aucune image venue d'ailleurs |
| `std::hash::SipHasher` (dans Rust) | marqué « déprécié » ; le calcul des codes du journal en dépend (`journal/coeur/src/nettoyage/caches.rs`, son `use std::hash::SipHasher`) |

Essais seulement : `proptest`.

Contrôle automatique (`deny.toml`, lancé sur GitHub à chaque envoi) : toute faille connue et toute
version retirée bloquent ; crates.io seulement (ni Git ni autre registre) ; licences de la liste
verte seulement ; versions jokers refusées.

Projets d'inspiration à surveiller : aucun pour l'instant.

## Relectures

### 12 décembre 2026 — relecture de sécurité de la refonte (audit A12-2)

- **Par** : Claude Opus, dans une session qui n'a pas écrit ce code (relecture « attaquant »).
- **Relu** : `src/bords/unique.rs`, `src/bords/unique/codage.rs` et ses essais ;
  `src/bords/icone/decodage.rs`, `src/bords/icone/zone.rs` (procédure de la fenêtre cachée),
  `src/bords/icone/horloge/principal.rs` (réception des messages) ; `src/bords/presse_papiers.rs`,
  `src/bords/systeme/presse_papiers.rs`, `crates/ic-coeur/src/gestes/presse_papiers.rs`,
  `crates/ic-coeur/src/gestes/signaler/sortie.rs` ; `src/bords/fenetres/signaler/sortie.rs`,
  `src/bords/systeme/enregistrer_sous.rs`, `src/dessin/capture.rs` ;
  `src/bords/systeme/dossier.rs` ; `src/bords/systeme/registre.rs`,
  `crates/ic-coeur/src/theme/registre.rs`, `src/bords/systeme/polices.rs` ; `journal/src/sel.rs`,
  `journal/src/disque/vrai.rs`, `journal/src/ecrivain.rs` (chemin d'écriture),
  `journal/src/plantage.rs` (début), `journal/src/reglages.rs` (noms permis),
  `journal/src/bord/ce_pc.rs`, `journal/coeur/src/nettoyage.rs`,
  `journal/coeur/src/nettoyage/caches.rs` (le code des noms),
  `journal/coeur/src/tenue/declaration.rs` (début) ; la liste des essais du journal ; `Cargo.toml`,
  `Cargo.lock` (recherche d'une crate qui ouvrirait une adresse), `deny.toml`. Recherche dans tout
  le code livré : lancement de programme, ouverture d'adresse, chargement de bibliothèque,
  écriture de fichier, lecture du registre et de l'environnement.
- **Trouvé** (aucun défaut élevé : rien ne donne la main sur le PC, rien de privé ne fuit, aucune
  donnée extérieure ne fait planter le code de la bibliothèque) :
  1. *Moyen.* Les fonctions du logiciel appelées depuis la procédure de la fenêtre cachée
     (`Horloge::recevoir_arguments`, `src/bords/icone/horloge/principal.rs`, `bibliotheque` ; de même les
     messages transmis au logiciel) ne sont pas protégées contre une panique. La procédure est une
     fonction `extern "system"` (`src/bords/icone/zone.rs`, `appeler_le_complement`) : une panique qui la traverse
     arrête tout le processus. Des arguments hostiles qui font paniquer le code du logiciel
     arrêtent donc le logiciel entier. Correction proposée : appeler `f(args)` sous
     `catch_unwind(AssertUnwindSafe(…))`, répondre 0 et noter l'échec au journal (comme la boucle
     des fenêtres le fait déjà, `src/bords/fenetres/boucle.rs`, `surface`) ; de même pour le récepteur
     des messages. Pas corrigé ici (hors des fichiers de cette relecture, et pas élevé).
  2. *Faible.* La prise du verrou par un autre programme, et la fenêtre de même classe qui
     recevrait les arguments (voir « Ce qui n'est pas couvert »). Gardé tel quel : le nom du
     verrou est une promesse entre deux versions.
  3. *Faible.* Un `WM_POWERBROADCAST` fabriqué fait lire une adresse fausse
     (`src/bords/icone/horloge/principal.rs`, `ICONE`). Windows ne laisse pas un programme aux droits plus
     faibles l'envoyer ; gardé tel quel.
  4. *Faible.* Le sel est à côté du journal (voir « Ce qui n'est pas couvert »).
  5. *Aucun essai* ne vérifiait le jeton des messages internes, ni un essai au hasard sur les
     arguments reçus, le texte du presse-papiers, le dossier de départ et les valeurs du registre.
- **Corrigé** : aucun défaut du code. Ajoutés, les essais qui manquaient :
  `src/bords/icone/decodage/essais.rs`, `un_message_interne_sans_le_jeton_est_ignore` et `un_jeton_au_hasard_ne_passe_pas` (jeton) ; trois essais au hasard dans `src/bords/unique/essais.rs`
  (déplacés depuis, voir plus bas) ; `crates/ic-coeur/src/gestes/presse_papiers.rs`, `des_unites_quelconques_ne_font_rien_de_mal` (au hasard) ;
  `src/bords/systeme/essais.rs`, `un_chemin_quelconque_ne_donne_une_racine_que_s_il_en_a_une` (au hasard) ; `crates/ic-coeur/src/theme/registre.rs`, `des_valeurs_quelconques_du_registre` (au
  hasard) ; `tests/securite.rs` (ni programme lancé, ni adresse ouverte, ni filtre des messages
  baissé). Ce document est créé.
- **Depuis** : le code relu de `src/bords/unique/codage.rs` et ses essais sont passés sans
  changement de logique dans `crates/ic-coeur/src/gestes/lancement.rs` et `lancement/essais.rs` (`99fc771`, les
  règles du second lancement au cœur ; `44527ba`, `Decision` renommé `QueDire`). Mêmes bornes,
  même `copie_a_lire`, même `decoder_arguments` : l'audit de suivi du 12 déc. a relu ce
  déplacement et n'y voit pas de nouvelle relecture à faire. Les renvois du tableau des parades
  pointent sur la nouvelle place ; les essais au hasard ajoutés alors dans `src/bords/unique/essais.rs`
  sont aujourd'hui `crates/ic-coeur/src/gestes/lancement/essais.rs`, `des_octets_quelconques_ne_font_rien_de_mal`, `tout_argument_fait_l_aller_retour_ou_ne_part_pas` et
  `src/bords/unique/essais.rs`, `une_copie_quelconque_est_lue_avec_prudence`.
- **Reste à faire** : le constat 1 (corrigé plus bas) ; l'essai manuel « Win+V n'a rien gardé » de C-137
  (`docs/COMPORTEMENTS.md`).

### 12 décembre 2026 — correction du constat 1 (une panique du logiciel)

- **Par** : Claude Opus, dans une autre session que la relecture.
- **Corrigé** (commit « Sécurité : une panique du logiciel ne traverse plus la procédure de la
  fenêtre cachée ») : dans `src/bords/icone/zone.rs`, l'appel au code du logiciel (récepteur des
  messages, `recevoir_arguments`), sa fonction de fin de session et toute la procédure
  `extern "system"` passent sous `catch_unwind` ; une panique est notée au journal, Windows
  reçoit 0, et le code du logiciel reste en place pour les messages suivants.
- **Essai** : `un_recepteur_qui_panique_ne_fait_pas_tomber_la_procedure`.
- **Vu en même temps, pas un défaut** : une liste d'arguments vide (`cbData = 0`) arrive bien
  (l'adresse envoyée n'est jamais nulle), essayé entre deux processus.
- **Reste à faire** : d'autres procédures `extern "system"` (`src/bords/signe.rs`,
  `src/bords/systeme/echelle.rs`) n'ont pas cette garde ; elles n'appellent pas le code du
  logiciel, à revoir à la prochaine relecture (fait : voir plus bas).

### 12 décembre 2026 — toutes les procédures que Windows appelle sont gardées

- **Par** : Claude Opus, dans la session de l'audit de suivi (racine).
- **Corrigé** : une seule garde, `sans_panique` (`src/bords/garde.rs`), pour les procédures
  `extern "system"` qui ne l'avaient pas : la sous-classe du signe de vie
  (`src/bords/signe.rs`), celle du changement d'échelle (`src/bords/systeme/echelle.rs`) et la
  recherche d'une fenêtre par son titre (`src/bords/systeme/fenetre.rs`, `fenetre_du_fil`). Une
  panique y est notée au journal de la sonde ; Windows reçoit une réponse sûre : 0 (message
  traité) pour les deux sous-classes, « arrêter » pour la recherche (rien trouvé).
- **Relu** : la procédure de la fenêtre cachée (`src/bords/icone/zone.rs`), sa procédure de
  plus et sa fonction de fin de session passent aussi par `sans_panique` (le code du logiciel
  reste en place) ; de même les procédures des essais (`src/bords/systeme/essais.rs`).
- **Essai** : `une_panique_ne_traverse_pas_la_garde` (`src/bords/garde.rs`) ;
  `chaque_procedure_de_windows_passe_par_la_garde` (`tests/etages.rs`) exige la garde dans
  chaque `extern "system" fn` de `src/`.

### 12 décembre 2026 — relecture de sécurité du nettoyage du journal

- **Par** : Claude Opus, une session neuve, qui n'a pas écrit ce code (relecture « attaquant »).
- **Relu**, en entier : tous les changements du nettoyage depuis `0fece72` jusqu'à `ec7b119`
  (`journal/coeur/src`, `journal/coeur/tests`), surtout `d119499` (signe collé, invisibles, mal
  lu), `8d57f8d` (les blancs d'Unicode : numéros, noms, chemins, adresses), `1d641de`
  (guillemets) et `72973e3` (le principe des annonceurs) ; le code tel qu'il est à `ec7b119`, puis la règle des quatre mots de `5d5e0e1` (recalée à `dcc2723`) :
  `journal/coeur/src/nettoyage.rs`, chaque règle de `journal/coeur/src/nettoyage/`,
  `journal/coeur/src/texte.rs` et `texte/mal_lu.rs` ; ce document (« Journal ») et
  `docs/ORGANIGRAMME-JOURNAL.md` §11.
- **Méthode** (`securite.md`, points 12 et 17) : pour chaque règle, chercher en attaquant une
  donnée inventée qui survit (séparateurs, Unicode : pleine chasse, lettres d'un autre
  alphabet, signes posés ; casse ; annonceurs écrits autrement ; fin de champ trompeuse ; valeur
  très longue ; nettoyage passé deux fois) et une entrée qui fait planter, boucler ou traîner.
  Une sonde de plus de soixante messages inventés, lancée par la file (en version optimisée et
  en mise au point), chaque résultat nettoyé une seconde fois ; des lignes pièges de 64 Kio
  chronométrées. Aucun plantage, aucune boucle ; tous les messages essayés restent stables au
  second nettoyage.
- **Constats** :
  1. *Moyen, corrigé* (`0ca24cd`). Un identifiant unique (GUID) ne perdait que ses douze
     derniers chiffres, et ses trois groupes du milieu passaient pour une adresse :
     `MachineGuid 6f1c2b3a-1234-4abc-9def-0123456789ab` devenait
     `MachineGuid 6f1c2b3a-<adresse>-#numéro-…`. Les 32 bits du premier groupe, tirés au hasard,
     suffisent à reconnaître une machine. La règle des suites hexadécimales le reconnaît
     désormais en entier (`8-4-4-4-12`), même collé à un mot. Essai :
     `journal/coeur/tests/essais/numeros.rs`, `une_longue_suite_hexadecimale_devient_son_empreinte`
     (`une_longue_suite_hexadecimale_devient_son_empreinte`).
  2. *Moyen à élevé, corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `un_annonceur_seul_sur_sa_ligne_annonce_la_suivante` `un_annonceur_seul_sur_sa_ligne_annonce_la_suivante`). Un annonceur seul au bout de sa ligne n'annonce rien : la valeur
     écrite sur la ligne suivante reste. C'est la forme même de la sortie des commandes qui
     lisent le numéro de série du PC, citée dans un message : `SerialNumber\r\n7XYZ123`,
     `SerialNumber  \nABC1234` restent tels quels. L'essai `la_fin_du_champ_arrete_la_valeur`
     (`série\nAB12` reste) le fixe exprès : c'est un choix, que l'Atelier Master tranche.
     Recommandé : un annonceur qui n'a rien derrière lui sur sa ligne (blancs et signes
     seulement) prend pour champ la première ligne non vide qui suit.
  3. *Moyen, corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `un_annonceur_colle_suivi_d_un_signe_compte` `un_annonceur_colle_suivi_d_un_signe_compte`). « key », « number », « clé », « numéro » collés derrière un autre mot
     n'annoncent rien (seuls « serial » et « série » se reconnaissent collés) :
     `ProductKey=AAAA1-BBBB2-CCCC3-DDDD4-EEEE5`, `licenseKey: ABCD-1234`,
     `phoneNumber: 0612345678`, `deviceNumber=AB12XY` restent. Pas corrigé : c'est la condition
     des annonceurs, que la règle des quatre mots (ci-dessous) vient de changer. Recommandé : les accepter collés
     quand un signe les suit (`:` `=` `#` `→` `->`), comme `serialNumber=`.
  4. *Moyen, corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `des_mots_entre_l_annonceur_et_son_signe` `des_mots_entre_l_annonceur_et_son_signe` ; « is » n'est pas un signe, la règle des morceaux suffit : `journal/coeur/tests/essais/numeros.rs`, `trois_morceaux_sont_regardes`). Un signe qui arrive après des mots d'entre deux n'annonce rien pour
     « clé », « key », « numéro », « number » : `clé de produit : AAAA1-BBBB2-CCCC3-DDDD4-EEEE5`,
     `numéro de téléphone : 0612345678`, `product key is AAAA1-BBBB2-CCCC3-DDDD4-EEEE5` restent
     (la règle des quatre mots, ci-dessous, n'y change rien). « série du casque : X » est
     déjà annoncé de loin ; recommandé : de même pour ces quatre mots, jusqu'à trois mots avant
     le signe.
  5. *Faible, corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `les_autres_annonceurs` `les_autres_annonceurs`). Des numéros qu'aucun mot de la liste n'annonce, et qui n'ont pas la forme
     d'un numéro : `Service Tag: 7XYZ123`, `Asset Tag: ABC123`,
     `Product ID: 00330-80000-00000-AA123`, `N° ABC123`, `S.N.: ABC123`, `SN. ABC123`,
     `Ser. No. ABC123`, `Seriennummer: ABC123`. La liste est un choix ; recommandé d'y ajouter au
     moins « tag » et « product id » suivis d'un signe, et « S.N. ». Écrit dans « Ce qui n'est
     pas couvert ».
  6. *Faible, corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `un_annonceur_echappe_ou_mal_lu_annonce` `un_annonceur_echappe_ou_mal_lu_annonce`). Un annonceur écrit échappé ou mal lu n'est pas reconnu, alors qu'un nom
     l'est : `s\u00e9rie : ABC123`, `SÃ©rie : ABC123`, `s%C3%A9rie=ABC123` restent (« serial »
     n'a pas d'accent et n'est pas touché). Recommandé : chercher « série », « numéro », « clé »
     comme les noms, accents mal lus compris (`texte::suit`).
  7. *Sans suite.* Annonceurs en pleine chasse ou en lettres d'un autre alphabet (`ＳＮ: ABC123`,
     `ѕerial: ABC123` avec un s cyrillique, `serial：ABC123`, `S∕N: ABC123`) : les messages sont
     écrits par le logiciel et par Windows, pas par un adversaire, et un message traduit dans
     une autre écriture n'emploie de toute façon aucun mot de la liste. Écrit dans « Ce qui
     n'est pas couvert ».
  8. *Sans suite.* Ce qui suit la fin d'un champ reste : `serial: AB12 ;CD34`,
     `serial: (AB12) 3456`, `serial: 'AB12' CD34`, `serial = AB12\u{2029}CD34`. C'est la fin du
     champ telle que la parade la décrit (un autre champ) ; un signe collé entre deux morceaux,
     lui, ne la finit pas.
  9. *Moyen (lenteur), corrigé* (`e6af95d`, essais `journal/coeur/src/nettoyage/adresses.rs`, `un_vidage_d_octets_n_est_lu_que_deux_fois` `un_vidage_d_octets_n_est_lu_que_deux_fois`, qui compte les paires lues, et `journal/coeur/tests/essais/bornes.rs`, `un_vidage_d_octets_ne_traine_pas` `un_vidage_d_octets_ne_traine_pas` ; le motif `00 ` dans `PIEGES`). Une ligne de nombres de deux chiffres séparés par des blancs
     (`00 00 00 …`, un vidage d'octets sans lettre, sur les 64 Kio que permet `ENTREE_MAX`) fait
     relire à `paires` (`journal/coeur/src/nettoyage/adresses.rs`, `paires`) toute la suite à chaque
     paire : mesuré 0,9 s en version optimisée, 14 s en mise au point (12 ms quand une lettre
     précède). Ni plantage ni boucle, mais quadratique, et sous le seuil de 20 s de
     `une_ligne_piege_ne_fait_pas_trainer`. Pas une fuite, donc pas corrigé ici. Correction
     proposée, étroite : en blancs, ne pas recommencer sur une paire précédée de blancs et d'une
     paire toute en chiffres elle-même précédée d'un blanc (ce départ-là, qui la contenait, a
     déjà échoué) ; et le motif `00 ` dans `PIEGES`, avec un seuil plus serré.
- **La règle des quatre mots « clé », « key », « numéro », « number ».** Le choix d'origine (un
  signe juste derrière, pour garder « la clé USB ») laissait fuir des cas plausibles :
  `numéro 4C4C4544-0047`, `clé WXYZ-1234-ABCD`, `clé AAAA1-BBBB2-CCCC3-DDDD4-EEEE5` restaient
  tels quels. La règle décidée par l'Atelier Master le 12 déc., jugée telle qu'elle est écrite
  à `dcc2723` (`ressemble_a_un_numero`, `journal/coeur/src/nettoyage/numeros.rs:121`, et
  `MORCEAU_MIN`) : suivis d'un blanc juste derrière eux, ils annoncent aussi quand le premier
  morceau (jusqu'au blanc suivant) a un chiffre ASCII et au moins `MORCEAU_MIN` signes (lettres
  ou chiffres d'Unicode, et `-`). Elle ferme ces trois cas, et tient sur ce qu'on craignait :
  le morceau va jusqu'au blanc suivant, de toute sorte, et compte sans s'arrêter à `/`, `.` ou
  `_` (`clé AB1/CD2/EF3` est caché) ; un guillemet devant ne la trompe pas (`clé "AB12-CD"`) ;
  le blanc est exigé juste derrière le mot, si bien que notre propre marque `#numéro-1a2b3c`
  (« numéro », un `-`, six signes) n'annonce rien au milieu d'un champ, et le second nettoyage
  ne change rien (`série : x #numéro-1a2b3c 3456` essayé). Ses trous, essayés sur le code
  recalé :
  - un premier morceau de 3 signes, ou sans chiffre, avant le vrai numéro :
    `clé USB 4C4C4544-0047`, `numéro BIOS 7XYZ123` restent ;
  - le chiffre seulement dans le second morceau : `clé ABCD EFGH-1234`, une clé de produit tapée
    avec des espaces dont le premier groupe n'a que des lettres (`clé BCDFG HJKMP Q2RTV`)
    restent ;
  - des groupes courts, un numéro de téléphone : `numéro 06 12 34 56 78`,
    `numéro +33 6 12 34 56 78` (premier morceau `06`, `+33` : 2 signes),
    `numéro (555) 123-4567` (`(555)` : 3 signes) restent ;
  - un chiffre d'une autre écriture : le chiffre est cherché en ASCII seulement,
    `key ４Ｃ４Ｃ-４５` (pleine chasse) reste (faible, comme le constat 7) ;
  - un séparateur collé qui n'est ni un blanc ni un signe : `numéro-AB12CD` reste (faible) ;
  - restent hors de la règle : les constats 3 et 4 (`ProductKey=…`, `clé de produit : …`).

  Recommandé : regarder les trois premiers morceaux, et annoncer si l'un compte au moins
  `MORCEAU_MIN` signes dont un chiffre, **ou** s'ils comptent ensemble au moins 4 chiffres
  (`char::is_numeric`). Les trois premiers trous et le quatrième se ferment ; « la clé USB 3.0 »
  (2 chiffres) et « le numéro 3 sur 12 » (3) restent lisibles.
  *Corrigé* (`698b72e`, essai `journal/coeur/tests/essais/numeros.rs`, `trois_morceaux_sont_regardes` `trois_morceaux_sont_regardes`) ; restent `numéro-AB12CD`
  (« Ce qui n'est pas couvert »).
- **Verdict** : rien ne donne la main sur le PC, rien ne plante ni ne boucle ; une fuite
  étroite corrigée (constat 1). Les constats 2, 3 et 4 sont des fuites plausibles, ouvertes
  parce qu'elles demandent un choix : à trancher avant la prochaine étape, avec les trous de la
  règle des quatre mots. Le principe « un mot annonceur cache tout son champ » tient : aucune
  valeur annoncée sur sa ligne n'a survécu, quels que soient ses blancs, ses signes ou sa
  longueur.
- **Suite** (12 déc.) : l'Atelier Master a tranché ; les constats 2 à 6 et 9, et les trous de la
  règle des quatre mots, sont corrigés (ci-dessus). Les annonceurs et leur forme sont désormais
  dans une seule table (`ANNONCEURS`, « Journal » plus haut).

### 15 décembre 2026 — relecture du nettoyage « repérer, puis remplacer » (audit de suivi n° 9)

- **Par** : Claude, dans la session de l'audit n° 9, qui n'a pas écrit ce code ; sur c07d7e1.
- **Relu** en entier : `journal/coeur/src/nettoyage.rs` et `journal/coeur/src/nettoyage/`,
  `journal/coeur/src/texte.rs`, `journal/coeur/src/texte/mal_lu.rs`, et les essais `coupees.rs`,
  `bornes.rs`, `formes.rs`. Attaqué par un programme à part, qui vérifie la garantie à sa façon, sans
  le repérage du code : 300 000 lignes sans marque, 200 000 avec des marques dans le texte d'origine,
  des données de 900 à 5 000 lettres. Rapport : `docs/audits/2026-12-15-suivi-9.md`, sections 5 à 7.
- **Trouvé** :
  1. *Moyen* (A12j-1). 64 Kio de `?` occupaient le fil du journal 38 s avec 256 noms à cacher : un
     texte venu d'un autre programme pouvait retarder ou trouer le journal, sans rien y montrer.
     *Corrigé* (`b9714f9`).
  2. *Mineur* (A12j-2). Une marque déjà dans le texte d'origine échappe à la garantie. *Déclaré*, et
     tiré par l'essai (`3783b96`) : décision de l'Atelier Master, 15 déc. L'audit n° 10 a trouvé la
     déclaration incomplète (`#numéro-…`, `%USERPROFILE%`) : complétée, et l'essai n'excuse plus que
     ce qui est déclaré.
  3. *Mineurs* (A12j-3, A12j-4). Une règle oubliée dans la liste des données ne se voyait pas, et un
     commentaire disait que l'ordre des règles ne compte pas. *Corrigés* (`3783b96`).
- **Verdict** : sur les lignes sans marque, aucune violation de la garantie hors de l'exception
  nommée.

### 15 et 16 décembre 2026 — relectures des boutons sensibles (C-145) et de la garde des réglages du volet

Deux relectures, sans le vrai pont : il n'est pas activé, et les demandes sont mises à la main dans les
événements d'egui.

**Première, le 15 décembre**, avant l'intégration (d70ee19).

- **Par** : Claude, dans la session de l'Atelier (Outils communs). Les boutons sensibles étaient écrits par
  un sous-agent, pas par cette session ; **la garde des réglages, elle, a été corrigée par cette session** :
  cette relecture-là ne vaut pas pour elle.
- **Relu** : `src/dessin/controles/sensible.rs` ; dans les sources d'egui 0.37, l'endroit où une demande
  devient un clic (`context.rs`) et la durée de vie d'une demande ; tous les `clicked()` de la bibliothèque.
- **Trouvé** :
  1. `GARDE` laissait passer les interrupteurs et les segments du volet, aussi pour la souris. *Corrigé*
     (`022ce74`).
  2. Un bouton lu par `read_response` **avant** d'être dessiné, dans la même image, échapperait à la garde.
     Aucun appel de ce genre dans la bibliothèque ; rien ne l'interdit.

**Seconde, le 16 décembre**, dans l'audit de suivi n° 11, sur fe61251.

- **Par** : Claude, dans la session de l'audit, qui n'a écrit ni l'un ni l'autre.
- **Relu en entier** : `src/dessin/controles/sensible.rs`, `crates/ic-coeur/src/gestes/refus.rs`,
  `tests/boutons_sensibles.rs`, `src/bords/fenetres/volet/essais_de_la_garde.rs`, et l'essai du pont
  (`tests/securite.rs`). **En partie** : `src/bords/fenetres/volet.rs`, `volet/app.rs`, `volet/fenetre.rs`,
  `volet/ouverture.rs`, `src/dessin/volet.rs`, `surface.rs`, `alerte.rs`, `parametres/`,
  `toutes_faites/simple.rs`, et les sources d'egui. Les 22 actions d'AccessKit essayées une à une sur des
  boutons sensibles et ordinaires, avec une et deux passes. Rapport : `docs/audits/2026-12-16-suivi-11.md`,
  sections 6 et 7.
- **Trouvé** :
  1. *Mineur* (A12l-1). Un bouton rouge neuf oublié ne se voyait nulle part. *Corrigé selon nous*
     (`tests/boutons_rouges.rs`).
  2. Derrière le focus, Espace clique aussi, pas seulement Entrée : déclaré (« Ce qui n'est pas couvert »).
  3. Les questions « effacer » et « rétablir » pouvaient rester ouvertes sans qu'un essai le voie (R-6).
     En le corrigeant, vu que `Parametres::aller_a` ne les refermait pas du tout. *Corrigé selon nous*
     (`montrer_la_page`).
- **Verdict de cette relecture** : aucun chemin trouvé par lequel une demande d'AccessKit clique un bouton
  marqué ; aucun vrai clic perdu après la garde du volet.
- **Pas vu** : le vrai chemin d'UI Automation à egui ; une vraie fenêtre ; les sous-fenêtres et les
  raccourcis, lus mais pas essayés.

### Relecture du 16 déc. 2026 : le délai du focus (C-145)

Le délai après un focus posé par un autre programme, `BoutonSimple::sensible` et les actions qui ne sont plus
annoncées, écrits par la session de l'Atelier (Outils communs), relus sur `main` 539feb9 par l'audit de suivi
n° 13.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-16-suivi-13.md` (ce qui est lu en entier, en partie ou pas du tout : sa
  section 1 ; les attaques essayées : sa section 6).
- **Trouvé** :
  1. *Majeur* (A12n-1). Une seconde demande de focus, qu'egui écarte, effaçait le délai. *Corrigé selon nous* :
     le greffon regarde où egui a mis le focus, et non ce qu'un programme a demandé.
  2. *Moyen* (A12n-2). Un contrôle devenu sensible sous le focus n'avait pas de délai, et « Oui, effacer »
     prenait le numéro et le focus de sa question. *Corrigé selon nous*, des deux façons.
  3. *Mineur* (A12n-3). Une touche tenue depuis une autre fenêtre passait pour un appui neuf. *Corrigé selon
     nous* : le délai repart au retour de la fenêtre ; ce qui reste est dit dans « Ce qui n'est pas couvert ».
  4. *Moyens* (A12n-4, A12n-5). Un interrupteur oublié ne se voyait pas, et quatre fautes du délai passaient
     tous les essais. *Corrigé selon nous* (`tests/oublis_des_parametres.rs`, `tests/boutons_sensibles/delai.rs`).
- **Verdict de cette relecture** : pas à la hauteur. Le refus du « clic » et des autres actions d'AccessKit, lui,
  n'a pas cédé.
- **Pas vu** : le vrai chemin d'UI Automation à egui, un vrai lecteur d'écran.

**Contrôle de la correction** (16 déc., `main` 9c259c4, par la même session d'audit, qui n'en a rien écrit :
`docs/audits/2026-12-16-suivi-13-controle.md`) : à la hauteur, les points 1 à 4 fermés ; 28 attaques et 36 fautes
à elle. Deux défauts mineurs trouvés (A13c-1, A13c-2), corrigés selon nous.

### Relecture du 27 déc. 2026 : les chemins d'Unix du nettoyage

Les racines `/run`, `/tmp`, `/srv`, `/opt`, `/var` et `/private`, et les racines derrière un signe (49b807a,
437d348), écrites par la session de l'Atelier (Outils communs) ; relues d'abord par l'Atelier Master, puis sur
`main` 437d348 par l'audit de suivi n° 16.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-27-suivi-16.md` (ce qui est lu ou exécuté : sa section 1 ; les formes
  essayées, avant et après : sa section 4 ; les fautes posées : sa section 5).
- **Trouvé avant l'audit** : un chemin derrière un retour cité (`\n/tmp/…`) et un chemin aux barres doublées
  (`/tmp//…`) se lisaient. Corrigés en 437d348, un essai chacun.
- **Trouvé par l'audit**, tout d'avant ce changement :
  1. *Moyen* (A16-1). Un signe permis dans un nom d'Unix (`:` devant un chiffre, `"`, `<`, `>`, `|`, `»`)
     arrête le chemin, et sa suite se lit. *Corrigé* (`d36e904`), fermé par l'audit n° 17 : un chemin d'Unix a sa propre fin,
     `fin_d_unix`. Essais `un_chemin_d_unix_aux_signes_dans_un_nom_disparait` et
     `une_racine_ecrite_a_l_envers_garde_les_regles_de_windows`.
  2. *Moyen* (A16-2). Un dossier au nom inhabituel (`/tmp/[Zorglub]/x`, `/home/<_zorglub>/x`) laisse lire le
     chemin entier ; d'autres écritures (`~zorglub/x`, `$HOME/…`, un chemin relatif à `/`, `file://localhost/…`
     à espace) se lisent sans que ce soit écrit. *Corrigé* (`d36e904`), fermé par l'audit n° 17 : le chemin entier part.
     Essais `un_chemin_d_unix_au_nom_qui_commence_par_un_signe_disparait` et
     `un_profil_d_unix_connu_disparait_entier`. Les autres écritures sont dites forme par forme dans « Ce que le
     nettoyage du journal laisse lire », et figées par `ce_qui_se_lit_encore_d_un_chemin_d_unix`.
  3. *Mineurs* (A16-3, A16-4). `/dev/disk/by-…` et `/etc/NetworkManager/…` nomment un disque, un numéro de série
     ou un réseau ; `a\b` suivi de `/` sans fin coûte comme le carré de la ligne. *Corrigés*
     (`d36e904`), fermés par l'audit n° 17, essais `les_noms_des_disques_et_des_reseaux_d_unix_disparaissent` et
     `un_chemin_sans_fin_ne_traine_pas`.
- **Verdict de cette relecture** : pas à la hauteur. Aucune panique, et aucune fuite née de ce changement.
- **Pas vu** : rien n'a tourné sous Linux ni sur un Mac ; les chemins y ont été donnés comme du texte.

### Relecture du 28 déc. 2026 : la fin des chemins d'Unix, corrigée

Les corrections d'A16-1 à A16-5 (fe9b77c..3a4870d), écrites par la session de l'Atelier (Outils communs) ; relues
sur `main` 3a4870d par l'audit de suivi n° 17.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-17.md` (ce qui est lu ou exécuté : sa section 1 ; les entrées
  essayées, avant et après : sa section 4 ; les fautes posées : sa section 5).
- **Exécuté** : la suite de `journal-commun-coeur`, 38 fautes posées, 800 000 lignes tirées au hasard : aucune
  panique, aucun changement au second nettoyage.
- **Trouvé** : aucun défaut. Une remarque touche la sécurité (R-1) : au-delà de 1 024 lettres, aucun essai ne tient
  la fin d'un chemin d'Unix pris dans un chemin sans lecteur. *Faite* (151ab70), essai
  `un_chemin_d_unix_trop_long_pour_etre_relu_garde_sa_fin`.
- **Verdict de cette relecture** : à la hauteur.
- **Pas vu** : le volet n'a pas tourné, sa correction (A16-5) est seulement lue ; rien n'a tourné sous Linux ni sur
  un Mac dans cet audit.

### Relecture du 28 déc. 2026 : le secret d'une option, et le numéro donné en groupe

Le secret derrière une option (`--token secret`) et le numéro donné en liste ou en groupe (`"SN", ("4C53…")`),
852a269..e71a14d, écrits par la session de l'Atelier (Outils communs) ; relus sur la branche `secret-option`
e71a14d, avant leur intégration, par l'audit de suivi n° 18.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-18.md` (ce qui est lu ou exécuté : sa section 1 ; les lignes
  essayées, avant et après : sa section 4 ; les fautes posées : sa section 5).
- **Exécuté** : la suite de `journal-commun-coeur` ; 58 fautes posées, 46 vues ; 1 600 000 lignes tirées au
  hasard, face à `main` : aucune panique, 4 qui changent au second nettoyage (`main` : 224).
- **Trouvé** :
  1. *Moyen* (A18-1). La limite du second nettoyage avait été retirée d'ici, alors qu'elle est encore vraie. *Corrigé* (7971a67) : elle est remise ; le code n'a pas changé.
  2. *Mineur* (A18-2). `"SN", «» 4C53…` et `“”` se lisent, alors que `main` les cachait. *Corrigé* (7971a67) :
     écrit comme limite, sur décision de l'Atelier Master ; le code se corrige dans le chantier suivant, avec
     `["SN:", "…"]`.
  3. *Mineur* (A18-3). Aucun essai ne tenait `` `--token` secret `` ni `"SN", (usb) "; 4C53…`. *Corrigé* (7971a67), essais `une_option_se_reconnait_derriere_chaque_signe_annonce` et
     `la_suite_d_un_groupe_part_avec_lui`, vus échouer avec la faute.
- **Verdict de cette relecture** : pas à la hauteur, pour ces trois défauts, fermés par l'audit de suivi n° 19.
- **Pas vu** : la suite de tout le dépôt, les mutations par l'outil du projet, les budgets de sobriété de
  l'application, l'épreuve du nouveau venu (sa section 14).

### Relecture du 28 déc. 2026 : les essais et les phrases sur les options

Les corrections d'A18-1 à A18-3 (e71a14d..c3b1fd1), des textes et des essais, écrites par la session de l'Atelier
(Outils communs) ; relues sur la branche `secret-option` c3b1fd1, avant leur intégration, par l'audit de suivi n° 19.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-19.md` (ce qui est lu ou exécuté : sa section 1 ; les limites essayées :
  sa section 4 ; les défauts : sa section 8).
- **Exécuté** : 23 940 lignes comparées à `main` : aucune n'est cachée par `main` et lue par la branche ; 2 300 000
  lignes tirées au hasard : aucune panique.
- **Trouvé** : aucun défaut dans le code livré ; quatre dans les essais et les textes.
  1. *Moyen* (A19-3). « Une option ne cache jamais moins que le mot » a une exception, et son essai au hasard échouait
     parfois. *Corrigé* (9028a69) : l'exception est écrite plus haut et figée par un essai.
  2. *Mineur* (A19-1). Deux limites étaient décrites trop étroites. *Corrigé* (9028a69).
  3. *Mineur* (A19-2). Le message coupé au milieu d'une marque n'était pas écrit. *Corrigé* (9028a69).
  4. *Mineur* (A19-4). Un filtre n'était tenu par aucun essai. *Corrigé* (9028a69).
- **Verdict de cette relecture** : pas à la hauteur, pour les essais ; les quatre défauts sont fermés par l'audit de suivi n° 20.
- **Pas vu** : la liste est dans la section 13 du rapport.

### Relecture du 28 déc. 2026 : les exceptions des options, et leurs essais au hasard

Les corrections d'A19-1 à A19-4 (c3b1fd1..aa69836), des textes et des essais, écrites par la session de l'Atelier
(Outils communs) ; relues sur la branche `secret-option` aa69836, avant leur intégration, par l'audit de suivi n° 20.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-20.md` (ce qui est lu : sa section 2 ; ce qui est exécuté : sa section 3 ;
  les fautes remises : sa section 6).
- **Exécuté** : la suite de `journal-commun-coeur` ; 660 000 lignes tirées au hasard, comparées à 852a269 ; 300 000
  lignes avec une valeur connue derrière une option : elle ne se lit jamais ; 21 fautes remises, 20 vues.
- **Trouvé** : aucun défaut dans le code livré. Un *mineur* dans les textes (A20-1) : deux exceptions, pas une, et la
  cause de l'exemple à deux lignes est mal dite. *Corrigé* (a6e697c), avec un essai pour la seconde ; fermé par
  l'audit de suivi n° 21.
- **Verdict de cette relecture** : à la hauteur.
- **Pas vu** : la liste est dans la section 13 du rapport.

### Relecture du 28 déc. 2026 : ce qui entoure un mot annonceur

Les formes `**Serial**: …`, `{serial}: …`, `| Serial | … |`, `["SN:", "…"]` et les guillemets typographiques vides
(aa69836..7435980), écrites par la session de l'Atelier (Outils communs) ; relues sur la branche `marque-collee`
7435980, avant leur intégration, par l'audit de suivi n° 21.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-21.md` (ce qui est lu : sa section 2 ; ce qui est exécuté : sa section 3 ;
  les reculs, par cause : sa section 6 ; les fautes remises : sa section 9).
- **Exécuté** : la suite de `journal-commun-coeur` ; 12 000 000 de lignes tirées au hasard, comparées à `main` :
  2 473 677 mieux cachées, 1 523 moins bien, aucune forme plausible parmi celles regardées ; 22 fautes remises, 20 vues ;
  le temps sur 44 motifs hostiles, linéaire.
- **Trouvé** : aucun défaut de comportement ; cinq *mineurs* dans les textes et les essais.
  1. A21-1. Quatre commentaires de `numeros.rs` que le code neuf a rendus faux. *Corrigé* (301f3e6).
  2. A21-2. La garantie, plus haut, ignorait `}`, `*`, le tableau et la liste. *Corrigé* avec cette relecture.
  3. A21-3. Trois phrases trop absolues sur les tableaux. *Corrigé* avec cette relecture.
  4. A21-4. Une cause de recul n'était pas écrite. *Corrigé* (301f3e6) : `["SN:",|4C53…` se cache ;
     `["SN:",;4C53…` se lit, limite écrite plus haut.
  5. A21-5. Deux conditions qu'aucun essai ne tenait. *Corrigé* (301f3e6) : un essai
     pour chacune, vu échouer sans elle.
- **Verdict de cette relecture** : pas à la hauteur, pour ces cinq défauts ; un audit de suivi doit les fermer.
- **Pas vu** : la liste est dans la section 16 du rapport.

### Relecture du 28 déc. 2026 : la case d'une liste, et ce qui coupe un mot de sa case

Les corrections de la relecture précédente (7435980..cea7969), écrites par la session de l'Atelier (Outils communs) ;
relues sur la branche `marque-collee` cea7969, avant leur intégration, par l'audit de suivi n° 22.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-22.md` (ce qui est lu : sa section 2 ; ce qui est exécuté : sa section 3 ;
  les reculs, par cause : sa section 6 ; les fautes remises : ses sections 5 et 8).
- **Exécuté** : la suite de `journal-commun-coeur` ; 16 000 000 de lignes tirées au hasard, comparées à 7435980 et à
  `main` ; 693 lignes écrites à la main ; 26 fautes remises, 22 vues ; le temps sur 14 motifs hostiles.
- **Trouvé** : A21-1, A21-2, A21-3 et A21-5 sont fermés. Trois restes, tous *mineurs*.
  1. A21-4, en partie. `["SN->",|zorglub` se lisait encore : le signe est une flèche. Et `"serial", (|zorglub| 4C53…` ne
     cachait que la première case. *Corrigé* (b92bf2a) : les deux se cachent.
  2. A22-1. Deux phrases trop absolues : la case derrière un mot ordinaire « avec son signe », et la valeur qui finit
     à son guillemet. *Corrigé* avec cette relecture ; les exceptions sont écrites plus haut.
  3. A22-2. Quatre morceaux d'une condition de `case_suivante` qu'aucun essai ne tenait (`;`, `<`, `\`, la fin de la
     ligne). *Corrigé* (b92bf2a) : une ligne d'essai pour chacun, vue échouer sans lui.
- **Verdict de cette relecture** : pas à la hauteur, pour A22-2 seul ; un audit de suivi doit fermer ces trois points.
- **Pas vu** : la liste est dans la section 15 du rapport.

### Relecture du 28 déc. 2026 : la flèche et le groupe devant une case

Les corrections de la relecture précédente (cea7969..8bf8957), écrites par la session de l'Atelier (Outils communs) ;
relues sur la branche `marque-collee` 8bf8957, avant leur intégration, par l'audit de suivi n° 23.

- **Par** : Claude, dans la session de l'audit, qui n'en a rien écrit.
- **Rapport** : `docs/audits/2026-12-28-suivi-23.md` (ce qui est lu : sa section 2 ; ce qui est exécuté : sa section 3 ;
  les reculs, par cause : sa section 6 ; les fautes remises : ses sections 4 et 7).
- **Exécuté** : la suite de `journal-commun-coeur` dans trois copies (8bf8957, cea7969, `main`) ; 6 400 000 lignes tirées
  au hasard, comparées à cea7969 et à `main` ; 33 fautes remises, dont 32 morceaux ôtés un par un :
  30 vus, 2 sans effet ; le temps sur 18 motifs hostiles.
- **Trouvé** : A21-4, A22-1 et A22-2 sont fermés. Deux défauts neufs, *mineurs*, **ouverts** : un document promettait un
  peu plus que le code ne fait, sur des écritures très improbables. Les phrases sont bornées avec cette relecture ; le
  code et les essais attendent la prochaine branche qui touchera le nettoyage.
  1. A23-1. `"**serial**", (|zorglub| 4C530001234` se lit : un groupe ouvert devant un `|`, derrière un nom que `}` ou
     `*` ferme. a66359f le laissait déjà lire.
  2. A23-2. `["SN:", Some(|zorglub`, `["SN:",>|zorglub` et `["SN:",\|zorglub` se lisent ; a66359f les cachait.
- **Verdict de cette relecture** : à la hauteur ; la branche s'intègre avec ce code.
- **Pas vu** : la liste est dans la section 15 du rapport.
