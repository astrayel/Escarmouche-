# Batailles massives dans Escarmouche

Le premier prototype suit la feuille de route ci-dessous. La référence est le [bac à sable d’UEBS2](https://store.steampowered.com/app/1468720/Ultimate_Epic_Battle_Simulator_2/). Le premier objectif serait une bataille jouable de **20 000 unités au total**, avec les armées et le terrain d’Escarmouche. Garder le mode classique disponible.

## Essayer le prototype

Dans le menu principal, ouvrir **Batailles massives · prototype**, choisir l’effectif total (5 000, 10 000 ou 20 000), le scénario et la graine. Cliquer sur **Préparer la bataille**. Examiner le terrain en pause, puis lancer la bataille. Chaque camp reçoit la moitié des fusiliers. Le temps simulé est limité à dix minutes.

| Commande | Effet |
|---|---|
| Espace | Pause ou reprise |
| Sélecteur de vitesse | De ×0,25 à ×4 selon le débit de la machine |
| Molette, boutons central et droit | Zoom, déplacement et rotation |
| Vue générale, Gros plan | Recentrer la caméra |
| Rejouer | Recréer les positions et la graine initiales |
| Échap | Revenir aux réglages |

Le compteur suit les pertes et les survivants de chaque camp. Sur le pont, il donne aussi le nombre de soldats du camp A vivants au-delà de la sortie. Les trois scénarios utilisent une carte de 768 × 384 m sans décor construit, des lignes de 200 fusiliers et un espacement de 1,5 m. Le brouillard est actif dans la simulation. Le spectateur voit les deux camps.

- **Choc des lignes** place les premiers rangs à 32 m et laisse agir le ciblage individuel et le moral.
- **Marche en plaine** donne aux deux armées un déplacement de 80 m hors de portée adverse.
- **Franchissement du pont** envoie le camp A vers un point de ralliement sur l’autre rive, par un unique passage de 6 m de large. Le camp B reste en réserve.

Le prototype utilise les ordres prédéfinis du scénario et le lecteur de tours local. Le bouton Rejouer relance le scénario dans la version courante. Il ne crée pas de fichier de replay classique. La composition libre, le dessin des formations et les cartes personnalisées restent à développer.

Voir les [mesures, les limites et le protocole de reproduction](mesures-batailles.md).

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
