# Diorama de guerre

RTS 3D en LAN, façon maquette, première moitié du XXᵉ siècle. Code, modèles, animations, textures, sons et musiques sont produits par IA, sans élément repris d'une banque d'assets. Seule exception : la police [Inter](https://rsms.me/inter/) (licence OFL).

## Contenu

- 13 types d'unités : infanterie (sabre, fusil, fusil automatique, mitrailleuse légère, lunette, grenades, sapeurs et mines), cavalerie (sabre, fusil), char, automitrailleuse, camion, poseur de pont ; frappes aériennes.
- Ordres au soldat, à l'escouade, au groupe ou à l'armée ; formations, file d'ordres, garnisons, transport.
- Destruction par éléments (murs, toits, planchers, avec propagation de l'effondrement), ponts par travées, arbres, murets ; cratères, brûlures, ornières et empreintes persistants.
- Deux modes : armée fixe, ou ressources et production.
- 1 à 4 joueurs en LAN, IA à trois niveaux, 6 cartes, générateur et éditeur de cartes, sauvegardes, replays, français et anglais.

## Architecture

| Dossier | Rôle |
|---|---|
| `sim/` | Simulation Rust déterministe, en entiers, 20 ticks/s. `rules.json` contient tout l'équilibrage. |
| `net/` | Lockstep en étoile sur TCP, découverte UDP, contrôle de hachage, replays. |
| `bridge/` | GDExtension : fil de simulation, lots d'instances, particules, requêtes de l'interface. |
| `game/` | Projet Godot 4.5 : nuanceurs, interface, éditeur, son. |
| `assetgen/` | Génération Python des modèles (SDF), animations, textures et audio. |

La simulation ne dépend ni de Godot ni des flottants : seuls les ordres circulent sur le réseau.

## Construire

Prérequis : Rust, Godot 4.5.1 et ses modèles d'export, `mingw-w64` pour Windows.

```bash
tools/build.sh
```

Le résultat va dans `build/linux` et `build/windows`. Régénérer les assets (`numpy scipy scikit-image fast-simplification xatlas pillow`, `ffmpeg`) :

```bash
python3 assetgen/build.py
```

## Tester

```bash
tools/test.sh
```

Lance les tests Rust, le parcours complet de l'interface sans affichage et une partie LAN entre deux instances. Équilibrage par IA contre IA : `cargo run --release -p sim --bin arena <carte 0-5> <mode> <effectif> <niveaux> [graines]`.

## Réseau

Ouvrir sur l'hôte TCP 47800 (partie) et UDP 47801 (découverte). La découverte exige le même domaine de diffusion ; sinon, saisir l'adresse IP. Le trafic n'est ni chiffré ni authentifié : à réserver à un LAN de confiance.

## Personnaliser

- Sons : déposer un fichier du même nom que ceux de `game/assets/audio` (`ogg`, `wav`, `mp3`) dans le dossier `sons` des données utilisateur (Options > Son).
- Cartes : dossier `maps` des données utilisateur. L'hôte les transmet aux autres joueurs.
