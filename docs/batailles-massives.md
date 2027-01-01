# Batailles massives dans Escarmouche

Projet à étudier après les corrections de jouabilité. La référence est le [bac à sable d’UEBS2](https://store.steampowered.com/app/1468720/Ultimate_Epic_Battle_Simulator_2/). Le premier objectif serait une bataille jouable de **20 000 unités au total**, avec les armées et le terrain d’Escarmouche. Garder le mode classique disponible.

## Ce que ferait le joueur

1. Choisir la carte, les camps et les effectifs. Tracer les formations à la souris, régler leur profondeur, leur orientation et leur espacement.
2. Préparer les ordres initiaux, lancer la bataille et suivre le front en caméra libre. Prévoir pause, ralenti et accélération en solo.
3. Lire les pertes, les survivants et le contrôle du terrain par camp. Pouvoir revoir la bataille avec la même graine.
4. Étudier ensuite la prise de contrôle d’un soldat et la vue à la première personne.

## Mesurer avant de changer de moteur

Le [README](../README.md) rapporte 4 200 unités et huit IA sur une carte de 2 304 m. La simulation prenait en moyenne 7,4 ms par pas, avec une pointe à 61 ms et 890 Mo de mémoire. Ces chiffres ne mesurent pas les images par seconde. À 20 pas par seconde, le budget moyen est de 50 ms par pas.

Créer un scénario reproductible à 5 000, 10 000, 20 000 puis 50 000 unités. Mesurer séparément la marche en plaine, un passage de pont et le choc des lignes sous le feu. Refaire chaque essai sans rendu, en vue d’ensemble et près du front. Consigner matériel, version, graine, temps moyen et 95e centile du pas, coût GPU, images par seconde, RAM et VRAM.

Pour valider les 20 000, viser 20 pas par seconde sans retard accumulé et au moins 30 images par seconde sur une machine de référence à définir. Comparer les empreintes des simulations avec deux trajectoires de caméra et en replay. Vérifier également l’absence de blocages sur le pont.

## Travaux par priorité

- **Simulation Rust** — profiler les recherches de cibles, la visibilité, les collisions et la navigation. Partager des champs de direction par formation, limiter les recherches aux cellules voisines et étaler les décisions IA.
- **Rendu Godot** — regrouper les instances par secteur, simplifier les modèles lointains, animer sur GPU et limiter ombres, effets et corps selon la distance.
- **Fidélité** — garder les calculs individuels près des combats. Tester une mise à jour moins fréquente pour les réserves. La simulation doit dépendre des engagements, jamais de la caméra. Conserver un calcul déterministe pour le réseau et les replays.
- **Très grands effectifs** — auditer les identifiants dont les 16 bits bas indexent une unité avant de dépasser 65 535 emplacements. Tester le coût des instantanés, des sauvegardes et des transferts CPU/GPU. Évaluer une simulation hybride séparée si les mesures le justifient.

## Ordres de grandeur à réviser après le prototype

Estimations cumulées pour une personne expérimentée, hors création de contenu. Elles supposent que le niveau de détail peut être réduit à grande échelle.

| Effectif total visé | Effort indicatif |
|---:|---:|
| 10 000 | 1 à 3 semaines |
| 25 000 | 1 à 2 mois |
| 50 000 | 2 à 4 mois |
| 100 000 | 4 à 8 mois |
| 500 000 à 1 million | 12 à 24 mois ou davantage |

Première décision après le test à 10 000 unités. Si le coût vient surtout du rendu, traiter les modèles et les animations avant de simplifier les règles de combat. Si le pas de simulation dépasse son budget, commencer par le poste CPU le plus coûteux et rejouer les mêmes scénarios.
