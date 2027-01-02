# Déplacements et collisions des batailles massives

Ces mesures correspondent au commit `e4aec0b`. Depuis l’ajout des unités de gabarits différents, l’approche du pont a changé et son empreinte aussi.

La [première campagne](mesures-batailles.md) sert de référence. Sur les trois cartes ouvertes du [prototype](batailles-massives.md), les fusiliers se dirigent vers leur destination sans calculer un chemin pour chaque rang. Au pont, huit files guident le franchissement. Chaque fusilier vise une place sur l’autre rive. À chaque pas, il vérifie les voisins proches, ralentit, se décale ou attend si le passage est occupé. Le mode classique garde sa navigation.

## Coût du pas de simulation

20 000 fusiliers, placements par défaut, 200 pas, graine 42, durée en millisecondes sur Ryzen 9 3900X. Mesures ponctuelles en release. La charge de la machine fait varier les temps.

| Scénario | Moyenne avant | Moyenne après | P95 avant | P95 après | Maximum avant | Maximum après |
|---|---:|---:|---:|---:|---:|---:|
| Plaine | 18,27 | 6,48 | 33,45 | 21,85 | 410,69 | 24,30 |
| Pont | 11,40 | 4,77 | 23,62 | 18,38 | 51,34 | 19,87 |
| Front | 23,80 | 18,13 | 41,18 | 34,48 | 45,96 | 37,58 |

## Franchissement

Le compteur relève les paires de soldats vivants dont les centres sont séparés de moins de deux rayons. Il reconstruit l’index spatial après le dernier pas, hors chronométrage. La référence reprend la version `876172d` avec ce compteur ajouté. Les traversées comptent les soldats du camp A encore vivants au-delà de la sortie.

| Temps simulé | Paires avant | Paires après | Traversées avant | Traversées après |
|---|---:|---:|---:|---:|
| 10 s | 4 936 | 0 | 87 | 49 |
| 30 s | 38 741 | 0 | 1 871 | 409 |
| 60 s | 60 558 | 0 | 6 953 | 935 |

Le passage est nettement plus lent. Les soldats doivent attendre une place sur les six mètres du tablier. Les destinations et l’exposition au feu ont aussi changé. Ces relevés ponctuels ne garantissent pas l’absence de contacts entre deux mesures. La prochaine mesure utile est le débit de chaque file sur plusieurs minutes.

## Reproduire

Reprendre les réglages Godot de la première campagne avec `unites=20000`, les trois scénarios et les deux vues. Comparer les empreintes des vues à celles du binaire actuel. Les trajectoires ont changé depuis la première campagne.

```sh
cargo run --release -p sim --bin mass -- 20000 all 200 42 > cpu.jsonl
cargo run --release -p sim --bin mass -- 20000 pont 600 42
cargo run --release -p sim --bin mass -- 20000 pont 1200 42
python tools/mass_report.py cpu.jsonl vues.log
```

## Vérification dans Godot

Godot 4.5.1, Radeon RX 6900 XT, 1 600 × 900, résolution fixe. Les six vues reproduisent les empreintes Rust après 200 pas. La simulation tourne entre 19,94 et 19,98 pas/s pour une cible de 20.

| Scénario | Images/s en vue générale | Images/s en gros plan | Empreinte |
|---|---:|---:|---|
| Plaine | 70,97 | 89,41 | `a905c94468159c66` |
| Pont | 87,70 | 131,67 | `c452e885a6744a72` |
| Front | 88,28 | 185,34 | `4640dc0432a0f8df` |
