# Première campagne de mesures des batailles massives

Ces résultats correspondent au commit `876172d`. Pour les déplacements et les collisions actuels, voir la [deuxième campagne](mesures-deplacements.md).

Le [prototype](batailles-massives.md) est issu de la base Git `222e6dd`. Les mesures portent sur des fusiliers à pied. La profondeur augmente avec le nombre d’unités, la ligne de front garde la même largeur. Les soldats éloignés ont donc moins d’ennemis à portée que ceux des premiers rangs.

## Décision

À 10 000, le scénario de feu consomme 20,46 ms par pas en moyenne. La mise à jour des unités représente 19,22 ms, la vision et les zones 0,98 ms. À 20 000, le front reste sous 50 ms au 95e centile. La marche en plaine présente toutefois une pointe de 411 ms, visible dans le débit avec rendu. **Le prochain chantier est la mise en route des formations**, en répartissant la préparation des itinéraires et en vérifiant le débit sur une durée plus longue. Il faudra isoler ensuite les coûts du ciblage et des collisions dans la boucle des unités.

Les résultats permettent de poursuivre avec Rust et Godot sur ces scénarios. Ils ne valident pas encore 20 000 unités de toutes classes sur une carte complexe avec IA stratégique, destructions et réseau. Les 50 000 restent réservés au banc de mesure.

## Méthode

- Windows, Ryzen 9 3900X, Radeon RX 6900 XT, Godot 4.5.1 Forward+ Vulkan, Rust 1.100.1 en release. Fenêtre de 1 600 × 900 pixels, résolution native fixe, fréquence non plafonnée et synchronisation verticale désactivée.
- Chaque ligne représente 200 pas de 50 ms, soit dix secondes simulées, graine 42. Une exécution par configuration. Des compilations ou d’autres essais ont pu se dérouler en parallèle. Les écarts de quelques millisecondes ne suffisent pas à établir un gain.
- « Avant » utilise les mêmes scénarios instrumentés avant optimisation. Les colonnes de temps CPU mesurent `World::step_observed`, construction du monde et sérialisation exclues. Le premier calcul des chemins est inclus. Le P95 correspond au rang supérieur.
- G désigne la vue générale à 550 m et P la vue rapprochée du banc à 50 m. Le test utilise le lecteur local à vitesse normale, ignore douze images de préparation et mesure le débit réel jusqu’au dernier pas. La ligne GPU donne la durée moyenne du rendu de la vue principale signalée par Godot. La mémoire vidéo est le maximum signalé sur les deux vues, en Mio.
- L’empreinte est celle de `World::hash` au dernier pas. Le rapport exige la même valeur avant et après optimisation, sans rendu et avec chacune des deux caméras. Elle couvre notamment positions, points de vie et état du générateur aléatoire. Un test Rust compare en plus chaque pas après restauration depuis un instantané de départ à 400 unités.

## Résultats

| Unités | Cas | Pas | Graine | Avant ms | Moy. ms | P95 ms | Max ms | Images/s G / P | Pas/s G / P | GPU ms G / P | VRAM Mio | Empreinte |
|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| 5000 | front | 200 | 42 | 20.14 | 17.70 | 22.95 | 27.76 | 275.29 / 258.77 | 19.99 / 19.99 | 2.13 / 3.03 | 1624 | ed5d0e44acf0a73c |
| 5000 | plaine | 200 | 42 | 4.45 | 4.48 | 8.96 | 128.97 | 290.84 / 268.91 | 19.86 / 19.87 | 2.17 / 2.68 | 1623 | b5b2aaba17d44e01 |
| 5000 | pont | 200 | 42 | 3.10 | 3.10 | 6.64 | 21.54 | 330.96 / 240.94 | 19.99 / 19.99 | 1.99 / 3.30 | 1623 | 4bc652a2d7bb7bae |
| 10000 | front | 200 | 42 | 22.16 | 20.46 | 29.14 | 36.32 | 175.02 / 201.28 | 19.98 / 19.99 | 3.61 / 4.16 | 1626 | 73366cb1f508c023 |
| 10000 | plaine | 200 | 42 | 8.81 | 9.20 | 17.37 | 205.31 | 188.29 / 195.94 | 19.72 / 19.72 | 3.13 / 4.16 | 1625 | 2ad1098bbd48808b |
| 10000 | pont | 200 | 42 | 6.10 | 6.33 | 13.02 | 37.13 | 207.35 / 176.03 | 19.99 / 19.98 | 2.84 / 4.74 | 1625 | 7d7f38072d7f4aea |
| 20000 | front | 200 | 42 | 26.53 | 23.80 | 41.18 | 45.96 | 123.38 / 197.38 | 19.98 / 19.99 | 4.89 / 4.25 | 1629 | 9d6ed701917065d3 |
| 20000 | plaine | 200 | 42 | 20.08 | 18.27 | 33.45 | 410.69 | 72.09 / 123.14 | 19.28 / 19.36 | 7.12 / 5.61 | 1636 | 911985ecad628279 |
| 20000 | pont | 200 | 42 | 13.26 | 11.40 | 23.62 | 51.34 | 102.06 / 149.94 | 19.97 / 19.98 | 5.94 / 5.33 | 1629 | ddf579b2ec4002f9 |
| 50000 | front | 200 | 42 | 40.25 | 32.36 | 70.78 | 87.49 | 56.37 / 121.66 | 19.95 / 19.98 | 10.74 / 4.79 | 1640 | ea9e978325891706 |
| 50000 | plaine | 200 | 42 | 354.54 | 43.82 | 80.00 | 906.10 | 20.77 / 30.26 | 15.98 / 17.19 | 14.59 / 9.59 | 1662 | ac9a8f7cbe9570d7 |
| 50000 | pont | 200 | 42 | 36.05 | 30.02 | 63.39 | 106.28 | 32.98 / 60.97 | 19.75 / 19.83 | 13.61 / 8.53 | 1646 | 57e402e37f337316 |

À 20 000, le camp A compte 87 soldats sur l’autre rive après 10 secondes simulées, 1 871 après 30 secondes et 6 953 après une minute. Le mouvement continue sur cet intervalle. Ce débit élevé sur un tablier de 6 m demande de contrôler la superposition des soldats avant de considérer la traversée comme réaliste. Le P95 atteint 46,93 ms sur la minute, avec une pointe à 174,34 ms.

La série graphique à 5 000 et 50 000 a atteint environ 1 063 Mio de mémoire résidente pour le processus Godot (pic Windows, hors mémoire vidéo). À 50 000 en plaine, l’instantané Rust pèse 5 586 921 octets. La cadence en vue générale descend à 20,77 images/s et 15,98 pas/s. Le seuil de jouabilité n’est donc pas atteint pour ce palier.

## Optimisations

Le catalogue natif immuable évite le verrou de lecture des fiches pendant les recherches de voisins. Les variantes conservent le chemin de lecture dynamique. Le ciblage examine d’abord le minimum par score et identifiant. Si la meilleure cible est masquée, il reprend le tri et l’échantillonnage habituels.

Une grande formation en marche demande plus de 400 champs de navigation. Un second cache récupère les champs évincés tant que le coût du terrain reste identique. Il réinitialise leur date logique et conserve l’ordre d’éviction du cache principal. Les grilles supplémentaires sont limitées à 128 Mio, hors files de travail. Cette limite vise à maîtriser l’usage mémoire à 50 000. Sur le scénario de plaine, le maximum d’un pas dépasse encore 900 ms à ce palier.

## Reproduire

Depuis la racine du dépôt, après avoir compilé et installé le pont dans `game/bin` et importé le projet Godot comme pour les tests habituels, exécuter les commandes suivantes.

```sh
cargo run --release -p sim --bin mass -- all all 200 42 > cpu.jsonl
godot --path game --windowed --resolution 1600x900 -- --fenetre --essai res://tests/mass.gd unites=5000,10000,20000,50000 cas=front,pont,plaine vue=ensemble,proche pas=200 graine=42 vsync=false fps=0 adapt=false upscale=0 > vues.log
python tools/mass_report.py cpu.jsonl vues.log
```

Le binaire accepte aussi un seul effectif pair de 2 à 50 000 et un seul scénario. Par exemple, `cargo run --release -p sim --bin mass -- 20000 pont 1200 42` suit une minute de simulation. Le JSON fournit les survivants, les traversées, le retard cumulé résiduel et maximal, les phases du pas et la taille de l’instantané. Le rapport accepte plusieurs journaux de vues et une référence optionnelle `--before ancien.jsonl`. Il échoue en cas de vue manquante ou de divergence d’empreinte.
