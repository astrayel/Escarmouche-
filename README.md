# Escarmouche

RTS 3D en LAN, façon maquette, première moitié du XXᵉ siècle. Code, modèles, animations, textures, sons et musiques sont produits par IA, sans élément repris d'une banque d'assets. Seule exception : la police [Inter](https://rsms.me/inter/) (licence OFL).

## Contenu

- [Studio d’unités et peinture](docs/studio-peinture.md) intégré au jeu ou autonome, avec création de variantes, peinture sur le modèle et à plat, et serveur MCP.
- [Batailles massives](docs/batailles-massives.md) en solo expérimental. Choisissez une carte et 2 à 8 camps. Déployez 22 types d’unités une par une ou en formations et donnez vos ordres avant ou pendant la bataille. Suivez les secteurs occupés, prenez la vue d’un soldat et revoyez le combat avec vos ordres.
- 30 types d'unités : infanterie (sabre, fusil, fusil automatique, mitrailleuse légère, lunette, grenades, lance-flammes, sapeurs), soutien (officier, infirmiers), pièces servies (mortier, mitrailleuse lourde, canons de campagne et antichar, antiaérien), cavalerie, chars léger, moyen et lourd, automitrailleuse, side-car, camion, poseur de pont, unités fluviales (vedette d'assaut, canonnière, monitor) et aviation (reconnaissance, chasseur, bombardier) ; frappes aériennes.
- Vraie ligne de vue (relief, murs, bois, fumée), camouflage, tranchées, écrans fumigènes, moral et déroute, consigne de tir, repli ; tir dirigé depuis un bâtiment ; défense antiaérienne.
- Rivières navigables par les unités fluviales (qui passent sous les ponts permanents), infranchissables pour les véhicules sans pont, gués à pied seulement ; ponts d'assaut récupérables, travées réparées par les sapeurs.
- Déploiement dans une zone limitée avant le combat, avec recrutement libre au choix de chaque joueur et pose libre des troupes au glisser-déposer, lancé quand tous les joueurs ont pressé PRÊT.
- Garnisons tirant depuis les fenêtres, mines, charges posées sur les bâtiments et les ponts, mises à feu à distance.
- Ordres au soldat, à l'escouade, au groupe ou à l'armée, par clic droit, grille ou roue d'actions ; formations, file d'ordres, garnisons, transport terrestre et fluvial.
- Destruction par éléments (murs, toits, planchers, avec propagation de l'effondrement) ; ruines variées selon les appuis perdus (tas, façade, angle, pignon, murs calcinés, affaissement latéral), tours et cheminées qui basculent du côté sapé et écrasent ce qui s'y trouve, incendies ; ponts par travées, arbres (10 essences), éléments portuaires, murets ; cratères, brûlures, ornières et empreintes persistants.
- Six modes : armée de départ (modèle, ou recrutée avec un budget de points égal pour tous), gestion de ressources et production (avec chantier naval et aérodrome), siège, capture de drapeau (CTF), assaut par secteurs et vagues.
- 1 à 8 joueurs en LAN, en équipes, avec partage des unités et des ressources ; IA à dix niveaux, 18 cartes de 160 à 1 792 m (bocage, marais, dunes, montagnes, usines, villes, Stalingrad en août 1942), générateur et éditeur de cartes par onglets jusqu'à 2 304 m de côté, routes d'époque à trottoirs en relief et marquage au sol, largeur de bâtiments (1 à 4), églises avec ou sans clocher, écriteaux libres, éléments de port, import de lieux réels, aperçu et rotation des éléments posés, entraînement guidé et une leçon jouable par unité, sauvegardes manuelles et automatiques, replays, français et anglais.

## Architecture

| Dossier | Rôle |
|---|---|
| `sim/` | Simulation Rust déterministe, en entiers, 20 ticks/s. `rules.json` contient tout l'équilibrage. |
| `net/` | Lockstep en étoile sur TCP, découverte UDP, contrôle de hachage, replays. |
| `bridge/` | GDExtension : fil de simulation, lots d'instances, particules, solides en chute (visuels seulement), requêtes de l'interface. |
| `game/` | Projet Godot 4.5 : nuanceurs, interface, éditeur, son. |
| `assetgen/` | Génération Python des modèles (SDF), animations, textures et audio. |

La simulation ne dépend ni de Godot ni des flottants : seuls les ordres circulent sur le réseau.

## Construire

Prérequis : rustup (version de Rust figée par `rust-toolchain.toml` : la 1.101.0 produit une DLL Windows inutilisable), Godot 4.5.1 et ses modèles d'export, `mingw-w64` pour Windows, `wine` pour y vérifier le lancement.

```bash
tools/build.sh
```

Sous Windows natif (PowerShell, installe automatiquement les prérequis manquants, compile et génère `maj.json` / `maj.cfg` sans Python) :

```powershell
.\tools\build.ps1 -MajUrl "http://192.168.1.10/escarmouche/"
```

Le résultat va dans `build/linux` et `build/windows`. La CI n'exporte que pour Windows sur un tag poussé (`git tag v2.3.0 && git push origin v2.3.0`), ou pour Windows ou Linux au choix par lancement manuel (Actions > ci > Run workflow) ; sur une PR, elle ne lance que les tests.

### Mise à jour des clients

`maj.cfg`, à côté de l'exécutable, donne l'adresse :

```ini
[maj]
url="http://192.168.1.10/escarmouche/"
auto=false
```

Publier : copier le contenu de `build/windows` (sauf `maj.cfg`) dans ce dossier, `maj.json` en dernier. Tout serveur de fichiers statiques convient.

- Au lancement, le client compare `maj.json` au sien. Si la version publiée est plus récente (date du commit), le menu principal propose la mise à jour ; `auto=true` l'installe sans demander.
- Seules les parties modifiées sont téléchargées (requêtes HTTP `Range` ; sans elles, le fichier entier), contrôlées par SHA-256, puis les fichiers sont remplacés tous ensemble avant relance. `maj.cfg` n'est jamais remplacé. La version précédente reste en `.old` jusqu'à ce que la nouvelle atteigne le menu.
- HTTP suffit sur un LAN de confiance : rien n'est signé, donc qui écrit sur le serveur, ou intercepte le trafic en HTTP, contrôle les clients. En HTTPS, une redirection vers HTTP est refusée ; une autorité privée doit être dans le magasin de certificats du poste.
- Pour revenir en arrière, publier un commit plus récent : un client n'installe jamais une version plus ancienne.
- `MAJ_URL=http://… tools/build.sh windows`, ou la variable de dépôt `MAJ_URL` pour la CI, inscrit l'adresse dans le `maj.cfg` livré.

Régénérer les assets (`numpy scipy scikit-image fast-simplification xatlas pillow`, `ffmpeg`) :

```bash
python3 assetgen/build.py
python3 assetgen/icon.py   # icon.svg vers game/icon.png et game/icon.ico
```

## Tester

```bash
tools/test.sh
```

Lance les tests Rust, le parcours complet de l'interface sans affichage et une partie LAN entre deux instances. Équilibrage par IA contre IA : `cargo run --release -p sim --bin arena <carte 0-16> <mode> <effectif> <niveaux ex. 4,6> [graines] [armées]`. Progression des niveaux d'IA, chacun contre le suivant : `arena echelle <mode> <effectif> <niveaux ex. 4,5,6> [parties] [cartes] [armées]`.

## Niveaux de l'ordinateur

La table `ai` de `sim/rules.json` décrit les niveaux 1 à 10. Seule la conduite change : armée, ressources, précision et vision sont celles des autres joueurs. En recrutement libre, `armies` liste les modèles d'armée que le niveau peut acheter avec le budget commun : à points égaux, infanterie et artillerie battent largement blindés et cavalerie.

| Niveau | Conduite |
|---|---|
| 1 à 3 | Décide moins souvent, oublie une partie de ses escouades, attaque par petits paquets |
| 4 | Ancien niveau facile |
| 5 et 6 | Aviation, tranchées, puis mines, pièges et ponts réparés ; vise plus de zones |
| 7 et 8 | Se retranche davantage ; l'artillerie vise les groupes denses |
| 9 | Artillerie à plein rendement et en retrait ; chars et antichars choisissent leur cible |
| 10 | Vise toutes les zones, contourne, masque ses assauts par la fumée, attaque plus souvent |

Mesure, places échangées : chaque niveau bat le précédent dans 53 à 82 % des parties (armée fixe, 100 unités), et le 10 bat le 4 dans 93 %, ou 97 % avec une armée recrutée.

## Performances

Rendu Vulkan, FSR 2.2 par défaut (67 % de la résolution). La résolution adaptative baisse par paliers jusqu'à 50 % si le temps GPU dépasse le budget de la cadence visée (144 images/s par défaut), et remonte ensuite. Réglages dans Options > Image.

## Réseau

Ouvrir sur l'hôte TCP 47800 (partie) et UDP 47801 (découverte). La découverte exige le même domaine de diffusion ; sinon, saisir l'adresse IP. Un joueur déconnecté revient par le même menu, grâce à un jeton local. Si l'hôte disparaît, un autre joueur prend la relève sur TCP 47810 à 47817 (port de l'hôte + 10 + place) : ouvrir aussi ces ports sur les postes. Une sauvegarde peut être rechargée à plusieurs. Le trafic n'est ni chiffré ni authentifié : à réserver à un LAN de confiance.

## Bâtiments et quartiers

`sim/batiments.json` décrit 121 modèles : maisons, cités ouvrières, immeubles, magasins, écoles, édifices publics, industries, fonderies, scieries, fermes. Une façade est une suite de lettres, une par panneau de 2 m, vue de l'extérieur ; la dernière ligne vaut pour les étages au-dessus.

| Lettre | Panneau | Lettre | Panneau |
|---|---|---|---|
| s | mur plein | v | vitrine |
| w | fenêtre | D | porte de magasin |
| f | fenêtre à balcon | d | porte |
| a | haute fenêtre | g | portail |
| b | travée vitrée | o | poteaux, sans mur |

Une carte désigne un modèle par son rang : ajouter à la fin du fichier, sans réordonner. Le modèle nouveau apparaît seul dans l'éditeur ; son enseigne se génère avec `assetgen/build.py sign_<id>`.

Un bâtiment libre va jusqu'à 20 panneaux (40 m) et 20 étages. L'outil « Façades » de l'éditeur règle le matériau, les panneaux et l'écriteau d'un bâtiment posé, façade d'étage par façade d'étage ; les ouvrages d'un seul tenant et les monuments en sont exclus. Ces réglages (`sim/src/look.rs`) sont dans le champ `looks` de la carte, rangés par position. Ils comptent dans la simulation : résistance, inflammabilité, ouvertures de tir.

Les règles de pose sont dans `sim/src/edit.rs`, communes à l'aperçu (`game/scripts/ghost.gd`, aussi utilisé en bataille) et à la pose. Bâtiments, monuments et mobilier s'orientent au degré : pas de 15°, de 1° avec Ctrl, ou valeur saisie ; ponts et quartiers pivotent par quarts de tour. Un bâtiment droit est calé au mètre, un bâtiment de biais au centimètre pour rester collé à ses voisins de même cap.

Murs, clôtures et sacs de sable s'empilent jusqu'à 12 assises (`map::o::tall` donne leur hauteur), en choisissant le nombre d'assises ou en repassant sur l'existant. À partir de 1,5 m, un empilement arrête tout sauf les chars, qui l'abattent jusqu'à 3,5 m ; murs et sacs masquent alors la vue et les tirs directs, pas les clôtures. Une assise détruite entraîne celles du dessus.

Les quartiers (`sim/src/quarter.rs`) sont des trames d'îlots de 32 × 26 m, une lettre par îlot. Ils se posent dans l'éditeur ou par le réglage « Quartiers » du générateur.

### Matériaux

`sim/materiaux.json` liste les matériaux de mur : une famille de modules (`plaster`, `stone`, `brick`, `wood`, `half`, `conc`, `iron`), un nom et une couleur. Les cartes désignent un matériau par son rang : ajouter à la fin, ne jamais réordonner. `auto` est son poids quand le jeu choisit la nuance. La famille fixe la solidité, le feu et les gravats.

Les ouvrages d'un seul tenant (`assetgen/ouvrages.py`, `decor.py`, `ville.py`) ont un modèle par famille ; `works` et `HEADS` dans `sim/src/catalog.rs` disent lesquelles leur vont. Un château d'eau se compose d'un fût (`wt_*`) et d'une cuve (`wt_head0` à `5`), un moulin d'une tour et d'une calotte. Les roues à eau (objets 31 à 33) ne se posent que dans l'eau. La basilique, réplique d'un édifice réel, garde ses pierres.

### Églises

`assetgen/eglise.py` sculpte les pièces, `bridge/src/eglise.rs` les assemble sur la nef, le clocher et les églises des lieux réels : lancettes, contreforts, portail, rosace, chevet à trois pans, beffroi. Le toit choisi dans l'éditeur fixe la coiffe du clocher ; la nef est en ardoise (ardoise, tôle, mansarde) ou en tuile (autres).

| Toit | Coiffe | Toit | Coiffe |
|---|---|---|---|
| Tuile | pavillon ou bâtière | Plat | terrasse à pinacles |
| Ardoise | flèche | Shed | bâtière |
| Tôle, mansarde | bulbe | | |

## Routes et grandes cartes

Une route (`map::Road`) est une ligne à largeur constante, distincte des sols peints : goudron, pavés ou macadam, avec ou sans trottoirs. `sim/src/map.rs` la pose dans la grille de sol et adoucit le relief sous la chaussée ; `mapgen.rs` les trace entre les départs, les agglomérations et les ponts, `osm.rs` les reprend du lieu réel, `edit.rs` valide celles de l'éditeur ; `bridge/src/roads.rs` en tire le maillage, par dalles de 128 m.

Dans l'éditeur, catégorie « Routes » : cliquer les points ou maintenir pour dessiner, viser le dernier point ou Entrée pour finir, Échap pour abandonner. Une route s'accroche aux voisines et la gomme la coupe.

Les cartes vont de 128 à 2 304 m. Au-delà de 768 m, la navigation calcule ses champs par fenêtres, guidées par un itinéraire grossier (`Wide`, `sim/src/nav.rs`). Le format `RTSMAP4` est compressé ; les versions 1 à 3 se lisent toujours.

Mesures sur la carte la plus chargée (2 304 m, tous les réglages au maximum, 8 IA, 4 200 unités) : génération 4 s, pas de simulation 7,4 ms en moyenne et 61 ms au pire, 890 Mo de mémoire pour la simulation, fichier de 9 Mo.

## Animations

`assetgen/soldat.py` sculpte les fantassins (squelette `BONES` de 18 os, posture `solve`, 4 niveaux de détail dans `MEN`) ; `python3 assetgen/build.py rifle` régénère un modèle. Les allures (`gait`) tirent la pose des pieds de la vitesse au sol : pas de glissement. `assetgen/anim.py` décrit les tables communes (`foot.bones`, `horse.bones`, `anims.json`). Le moteur (`bridge/src/scene.rs`) gère 64 états d'animation avec une table propre facultative par modèle (`<modèle>.propre.bones` + `<modèle>.propre.json`, déjà livrée pour les 26 modèles à pied et à cheval), en repli sur les tables communes, sans effet sur la simulation. Pour ajouter ou remplacer des variantes via `.glb`, voir [docs/contrat-glb.md](docs/contrat-glb.md) et `tools/glb.py`. Contrôle sans moteur : `python3 assetgen/preview.py rifle_b rest,slope sortie.png`.

## Cartes de lieux réels

Éditeur > Lieu réel : chercher un nom ou coller des coordonnées, choisir la taille (256 à 2 304 m, à l'échelle 1) et le nombre de joueurs. La carte s'ouvre dans l'éditeur. Seul l'import a besoin d'Internet.

| Donnée | Service par défaut | Clé d'`options.json` |
|---|---|---|
| Recherche | Nominatim, 1 requête/s | `geocoder` |
| Routes, bâtiments, eau, végétation | Overpass (plusieurs adresses séparées par une espace) | `overpass` |
| Relief hors de France | Terrain Tiles, format Terrarium | `elevation` |
| France : bâtiments, largeur des routes, relief et hauteur des arbres | IGN Géoplateforme, BD TOPO et LiDAR HD | `ign` |

- Google Maps n'est pas utilisé : ses [conditions](https://cloud.google.com/maps-platform/terms) (3.2.3) interdisent d'extraire ses données et d'en dériver des tracés, bâtiments ou reliefs.
- Les serveurs publics sont prévus pour un usage modéré. Les réponses sont conservées dans le dossier `lieux` des données utilisateur ; pour une diffusion large, renseigner ses propres serveurs. Une valeur vide désactive le service.
- Données © contributeurs [OpenStreetMap](https://www.openstreetmap.org/copyright), licence ODbL : une carte importée puis partagée reste sous ODbL et garde la mention des sources, enregistrée dans le fichier.
- Adaptations au jeu : carte tournée selon la trame des rues, bâtiments habillés de modules du jeu sur leur emprise réelle, eau ramenée à un seul niveau, dénivelé plafonné à 60 m, ponts ajoutés s'ils manquent entre deux rives, obstacles retirés autour des départs et sur les accès.
- Époque : les bâtiments datés d'après 1945, les autoroutes et les pistes cyclables sont retirées. Beaucoup de dates manquent ; un bâtiment sans date reste. Le bâtiment situé sous le point choisi est toujours conservé.
- Bâtiments IGN sous [Licence Ouverte 2.0](https://www.etalab.gouv.fr/licence-ouverte-open-licence/), source citée dans la carte.
- La basilique de Saint-Nicolas-de-Port a son modèle (`assetgen/basilique.py`, cotes relevées sur le LiDAR HD), intact au début de la partie.
- Bouton « Poser l'immeuble mansardé au lieu choisi » : ce modèle (`assetgen/immeuble.py`) remplace le bâtiment du lieu sur chaque carte importée qui le contient. L'emplacement reste dans `options.json` (`immeuble`).

`sim/tests/lieu.json` est un lieu fictif, sans donnée OpenStreetMap.

### Lieux disparus

Une ville rebâtie depuis 1945 ne se retrouve pas dans OpenStreetMap. `assetgen/photo1942.py` relève alors une photo aérienne d'époque déjà géoréférencée, et produit des données au format d'Overpass que l'import lit telles quelles.

1. La photo est redressée selon la trame des rues.
2. Rues, voies ferrées, rives, places et grands bâtiments sont saisis à la main ; la longueur des ombres donne le nombre d'étages.
3. Les petites maisons sont détectées : rectangle homogène, ombré des deux côtés opposés au soleil, aligné sur la trame locale. Quelques cours ou arbres sont pris pour des maisons, et inversement.
4. `cargo run --release -p sim --bin lieu` construit la carte avec le relief Terrain Tiles actuel.

`assetgen/stalingrad.py` applique la méthode au centre de Stalingrad (1792 m), d'après la photo d'août 1942 publiée par [stalingrad1942-1943.ru](https://stalingrad1942-1943.ru/photomap) : gare, place des Combattants tombés, Univermag, maison de Pavlov, moulin Gerhardt, rive de la Volga. `python3 assetgen/stalingrad.py controle` dessine le relevé sur la photo. Le site demande un lien vers la source et interdit de republier les images d'archives sans accord : le dépôt ne contient que les tracés. Les droits d'origine de la photo sont à vérifier avant une diffusion publique. Dépendances : `numpy opencv-python-headless`.

Champs ajoutés au format d'Overpass : `cap` (orientation imposée, en degrés), `source` (mention à citer), étiquette `keep=yes` (bâtiment jamais retiré).

## Leçons d'entraînement

`sim/lecons.json` contient une leçon par type d'unité, dans l'ordre de `rules.json` : deux ou trois exercices (`parts`), puis le bilan (`plus`, `minus`). `sim/src/drill.rs` les déroule ; l'interface est dans `game/scripts/drill.gd`. Les coordonnées sont en mètres sur un terrain plat de 128 × 128 m. Un groupe en minuscules est au joueur, en majuscules à l'ennemi. Un texte peut citer les règles : `{range}` pour l'unité de la leçon, `{tank.armor}` pour une autre, `{k_smoke}` pour la touche d'un ordre.

| Champ | Contenu |
|---|---|
| `map` | `house x z [quarts de tour] [longueur] [étages]`, `wood` ou `thicket` `x z rayon`, `river x largeur`, `zone x z` ; `road`, `wire`, `sandbag`, `wall`, `hedgehog` `x0 z0 x1 z1` |
| `units`, `add` | `groupe type x z`, puis au besoin `dir=`, `n=` (effectif), `hp=`, `mor=`, `mute`, `in` (en garnison), `ordre=x,z` ; types à part : `mine`, `plane` |
| `ok` | Conditions séparées par `&` : `gone B`, `at a x z rayon`, `did a ordre`, `in a`, `out a`, `aboard a`, `ready a`, `seen B`, `hid a`, `empty x z`, `down x z`, `zone`, `wait s`… (liste complète : `Drill::holds`) |
| `go` | Solution, jouée par le bouton « Montrer » et par les tests : `ordre groupe x z [cap]`, `attack a B`, `board a b`, `mute a`, `detonate`, séparés par `;`, `+` pour ajouter à la file |

`cargo test --release -p sim --test lecons` joue chaque solution avec quatre graines ; `BAVARD=60` en joue soixante et affiche les durées. À relancer après tout changement de `rules.json`.

## Personnaliser

- Sons : déposer un fichier du même nom que ceux de `game/assets/audio` (`ogg`, `wav`, `mp3`) dans le dossier `sons` des données utilisateur (Options > Son).
- Cartes : dossier `maps` des données utilisateur. L'hôte les transmet aux autres joueurs.
- Modèles `.glb` (remplacement en masse) : `python3 tools/glb.py <exporter|verifier|integrer> <dossier> [filtres...]`.
  - Contrat détaillé (maillage, squelette, 64 états `état.variante`, durées libres, propriétés `extras`) : [docs/contrat-glb.md](docs/contrat-glb.md).
  - Si un modèle modifie ou ajoute des animations, `integrer` écrit une table autonome `<modèle>.propre.bones` + `<modèle>.propre.json` (empreinte `rig`), les tables communes (`foot.bones`, `horse.bones`, `anims.json`) restant intactes. Les modèles remplacés sont inscrits dans `game/assets/models/remplaces.txt` et sautés par `assetgen/build.py` (sauf `--force`).
