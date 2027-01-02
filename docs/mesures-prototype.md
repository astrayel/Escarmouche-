# Batailles massives · validation du prototype

Essais locaux sous Windows avec Ryzen 9 3900X, Radeon RX 6900 XT et Godot 4.5.1 en 1 600 × 900. Chaque scénario oppose deux camps de fusiliers pendant 200 pas (10 secondes simulées), graine 42. G désigne la vue générale et P le gros plan. Le P95 est le temps que 95 % des pas de simulation ne dépassent pas. Les valeurs sont des mesures ponctuelles. D’autres tests et compilations ont pu tourner pendant la première série.

## Palier de 20 000 unités après optimisation

Le lecteur lance le pas suivant dès réception du précédent, après le contrôle du seuil d’une seconde. Les fantassins hors champ ne recalculent plus leurs poses. Au-delà de 240 m, la pose est actualisée au plus une fois toutes les 50 ms, les positions restent interpolées. Les calculs de combat et de déplacement restent indépendants de la caméra.

| Cas | Images/s G / P | Pas/s G / P | GPU ms G / P | VRAM Mio | Mémoire Godot Mio | Empreinte |
|---|---:|---:|---:|---:|---:|---|
| plaine | 84.92 / 183.28 | 19.96 / 19.98 | 6.34 / 4.84 | 1636 | 142 | `a905c94468159c66` |
| pont | 120.39 / 168.34 | 19.98 / 19.97 | 5.30 / 5.17 | 1634 | 140 | `a0833e828cdcc985` |
| front | 84.19 / 185.98 | 19.97 / 19.99 | 7.13 / 4.81 | 1636 | 140 | `0218e7108ca81afb` |

La mémoire Godot correspond au pic du compteur interne de l’allocateur pendant chaque essai. La VRAM provient du compteur vidéo du moteur. Les durées incluent le démarrage du lecteur, après préchauffage des shaders. Le seuil visé est de 30 images/s et 20 pas/s. Le tableau suivant donne les résultats avant les deux optimisations graphiques et la modification du lecteur.

## Série de référence

| Effectif | Cas | CPU moyen ms | P95 ms | Max ms | Images/s G / P | Pas/s G / P | GPU ms G / P | VRAM Mio | Mémoire Godot Mio | Empreinte |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 5000 | plaine | 1.85 | 6.91 | 9.80 | 253.24 / 265.06 | 19.98 / 19.99 | 2.56 / 2.80 | 1635 | 132 | `be8e2e9351373b2e` |
| 5000 | pont | 1.60 | 6.12 | 6.70 | 340.67 / 249.98 | 19.99 / 19.99 | 2.01 / 3.37 | 1635 | 131 | `9c666274202455ab` |
| 5000 | front | 20.34 | 27.41 | 34.35 | 212.68 / 265.33 | 19.99 / 19.99 | 2.84 / 3.06 | 1636 | 135 | `a2aa96da0253c42e` |
| 10000 | plaine | 3.30 | 12.04 | 12.91 | 104.21 / 152.38 | 19.96 / 19.98 | 5.26 / 4.92 | 1635 | 135 | `63335ee0d3f2ea06` |
| 10000 | pont | 2.84 | 10.10 | 11.74 | 140.23 / 142.53 | 19.98 / 19.98 | 4.43 / 5.28 | 1635 | 135 | `3d2d877d12aba7a9` |
| 10000 | front | 22.52 | 31.14 | 34.12 | 136.46 / 179.38 | 19.98 / 19.99 | 4.91 / 4.40 | 1636 | 138 | `2239e00090d06f12` |
| 20000 | plaine | 7.57 | 23.60 | 27.51 | 75.60 / 83.67 | 19.97 / 18.99 | 7.20 / 7.15 | 1637 | 143 | `a905c94468159c66` |
| 20000 | pont | 7.43 | 23.19 | 26.43 | 99.81 / 144.71 | 19.96 / 19.97 | 6.62 / 5.61 | 1635 | 141 | `a0833e828cdcc985` |
| 20000 | front | 30.85 | 45.30 | 52.18 | 73.83 / 127.86 | 18.57 / 19.96 | 7.69 / 5.78 | 1815 | 141 | `0218e7108ca81afb` |
| 50000 | plaine | 27.52 | 68.14 | 79.80 | 16.34 / 24.81 | 6.81 / 10.74 | 14.59 / 11.40 | 1662 | 159 | `bd0c936f0657c606` |
| 50000 | pont | 18.12 | 56.95 | 68.07 | 33.11 / 53.96 | 13.94 / 19.13 | 15.76 / 10.85 | 1656 | 155 | `b638a7379630f18b` |
| 50000 | front | 38.18 | 73.75 | 80.20 | 16.42 / 23.67 | 6.39 / 8.28 | 15.37 / 11.02 | 1657 | 160 | `6731e2c14bf440f5` |

Les empreintes des 30 vues correspondent aux résultats du moteur sans rendu. Le test de relecture compare séparément les empreintes après 45 pas à deux vitesses avec deux ordres au même pas. Sur le pont, 49 soldats du camp A ont dépassé la sortie après 200 pas à chacun des quatre effectifs. Aucun chevauchement n’est détecté au dernier pas des douze essais.

## Sauvegarde et limites

Chaque mesure CPU vérifie que la restauration redonne la même empreinte. Les chiffres ci-dessous concernent le scénario front.

| Effectif | Instantané Mio | Écriture ms | Restauration ms | Cycle moyen ms | P95 ms | Retard final ms |
|---:|---:|---:|---:|---:|---:|---:|
| 5000 | 1.71 | 4.83 | 21.00 | 20.34 | 27.41 | 0.00 |
| 10000 | 2.14 | 7.56 | 21.93 | 22.52 | 31.14 | 0.00 |
| 20000 | 2.98 | 11.09 | 26.50 | 30.85 | 45.30 | 0.00 |
| 50000 | 5.53 | 20.63 | 41.18 | 38.18 | 73.75 | 30.20 |
| 100000 | 9.76 | 36.85 | 78.52 | 51.86 | 90.14 | 788.45 |

À 100 000, le placement libre répartit les armées loin l’une de l’autre. Aucune perte en 200 pas. Cet essai mesure l’approche et la capacité des identifiants. Le temps réel en combat à cet effectif reste à établir. À 50 000, la série de référence montre un retard en jeu. Les résultats à 20 000 après optimisation ne permettent pas d’en déduire une cadence à 50 000. Les estimations de 500 000 à un million restent prospectives.

Pour reproduire les essais, suivre les [commandes du banc](mesures-batailles.md#reproduire). Le binaire accepte aussi les effectifs pairs supérieurs à 50 000 dans la limite de la surface. Le contrôle automatique des empreintes est assuré par `tools/mass_report.py`.
