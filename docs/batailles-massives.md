# Batailles massives dans Escarmouche

Le premier prototype suit la feuille de route ci-dessous. La référence est le [bac à sable d’UEBS2](https://store.steampowered.com/app/1468720/Ultimate_Epic_Battle_Simulator_2/). Le premier objectif serait une bataille jouable de **20 000 unités au total**, avec les armées et le terrain d’Escarmouche. Garder le mode classique disponible.

## Essayer le prototype

Dans le menu principal, ouvrir **Batailles massives · prototype**, choisir le scénario, la graine et deux effectifs indépendants de **1 à 10 000 unités par camp**. Les trois boutons de répartition égale règlent les deux champs à 2 500, 5 000 ou 10 000. Cliquer sur **Préparer la bataille**. Examiner le terrain en pause, puis lancer la bataille. Les deux camps commencent avec des fusiliers. Le temps simulé est limité à dix minutes.

| Commande | Effet |
|---|---|
| Espace | Pause ou reprise |
| Sélecteur de vitesse | De ×0,25 à ×4 selon le débit de la machine |
| Molette, boutons central et droit | Zoom, déplacement et rotation |
| Vue générale, Gros plan | Recentrer la caméra |
| Rejouer | Recréer les positions et la graine initiales |
| Échap | Revenir aux réglages |

### Dessiner les formations

Pendant la pause initiale, sélectionner le camp A ou B, puis choisir de **1 à 8 formations**. Le jeu répartit les fusiliers à parts égales et attribue le reste aux premiers groupes. Changer ce nombre réinitialise les tracés, les types, les effectifs par groupe et les ordres du camp sélectionné. **Ctrl+Z** restaure le découpage précédent.

Cliquer sur un repère (A1, B2…) ou choisir le groupe dans la liste qui indique son effectif. Maintenir le bouton gauche et tracer le premier rang sur le terrain. La longueur du segment et l’espacement (0,80 à 6 m) déterminent le nombre d’unités de front. Les autres remplissent les rangs derrière eux. La flèche indique leur orientation. **Inverser** change le côté du segment où les rangs se forment.

Relâcher pour placer le groupe sélectionné. Les rectangles doivent rester séparés d’au moins la somme des deux rayons de collision avec une marge de 2 cm. Le rectangle doit tenir dans sa moitié de terrain et rester en retrait de la rivière. Un tracé rouge conserve le placement précédent. Le clic droit annule le trait en cours, **Ctrl+Z** annule la dernière modification et **Position initiale** rétablit le camp sélectionné. Un nouveau trait remplace le tracé du groupe sélectionné sans modifier les autres.

Le lancement verrouille toutes les formations, même en pause. **Rejouer** reprend les tracés et permet de les modifier avant le nouveau départ.

### Composer les armées

Choisir un type par formation. Une unité représente un fantassin, un cavalier, une arme collective ou un véhicule. Le jeu compte chaque pièce avec ses servants comme une seule unité. Ce réglage ne pondère pas la puissance des armées.

| Famille | Unités disponibles |
|---|---|
| Infanterie | Fusiliers, sabres, fusils automatiques, mitrailleurs légers, tireurs d’élite, grenadiers, sapeurs, lance-flammes, officiers et infirmiers |
| Cavalerie | Cavaliers au sabre ou au fusil |
| Véhicules | Side-cars, automitrailleuses, chars légers, moyens et lourds |
| Appui | Mortiers, mitrailleuses lourdes, canons de campagne, antichars et pièces antiaériennes |

Le changement de type augmente automatiquement l’espacement si nécessaire. Le pas entre deux rangs tient aussi compte de la longueur des modèles au déploiement. Un char lourd a un rayon de 2,05 m et demande 4,50 m d’écart latéral parmi les choix proposés, avec 7,30 m entre rangs. En mouvement, la simulation conserve des collisions circulaires. Les extrémités des modèles longs peuvent encore se croiser en manœuvre. Si la formation déborde, réduire d’abord son effectif, allonger le premier rang ou reculer les autres groupes. Une armée de 10 000 chars lourds ne tient pas sur cette carte.

Avec au moins deux formations, régler **Unités du groupe**, choisir **Échanger avec** et cliquer sur **Appliquer**. Pour faire passer A2 de 833 à 1 000 soldats, sélectionner A2, saisir 1 000 puis choisir A3. A3 cède 167 soldats. Le jeu conserve les types de chaque groupe et le total du camp. Chaque groupe doit garder au moins une unité. Si les rangs supplémentaires ne tiennent pas, le jeu conserve les deux placements précédents.

| Ordre initial | Comportement |
|---|---|
| Ordre du scénario | Utilise le comportement décrit ci-dessous |
| Avancer au combat | Avance de 80 m en engageant les ennemis |
| Marcher sur 80 m | Donne un ordre de déplacement dans le sens de la flèche |
| Tenir la position | Défend la place de départ |

Les ordres personnalisés remplacent celui du scénario pour le groupe choisi. Sur la carte du pont, conserver **Ordre du scénario** pour les groupes A qui doivent rejoindre les places assignées au-delà de la rivière.

### Scénarios

Le compteur suit les pertes et les survivants de chaque camp. Sur le pont, il donne aussi le nombre de soldats du camp A vivants au-delà de la sortie. Les trois scénarios utilisent une carte de 768 × 384 m sans décor construit, par défaut des lignes de 200 fusiliers et un espacement de 1,5 m. Le brouillard est actif dans la simulation. Le spectateur voit les deux camps.

- **Choc des lignes** place les premiers rangs à 32 m par défaut et laisse agir le ciblage individuel et le moral.
- **Marche en plaine** donne aux deux armées un déplacement de 80 m dans le sens de leurs flèches, limité au bord de la carte.
- **Franchissement du pont** envoie le camp A vers des destinations individuelles sur l’autre rive, par un unique passage de 6 m de large. Le camp B reste en réserve. Les fusiliers disposent de huit files, les cavaliers de trois et les chars lourds d’une seule. Les véhicules en file unique donnent priorité à celui qui est le plus avancé. Si le camp A comporte des unités plus larges que les fantassins, ses positions de départ sont translatées de 392 m pour définir les destinations sur la rive droite. Les défenseurs peuvent en bloquer l’accès.

Les tests de franchissement couvrent trois exemplaires de chacun des douze nouveaux types et une colonne mixte de dix fusiliers, six cavaliers et deux chars lourds. Les mesures de performance à grande échelle publiées précédemment concernent les fusiliers.

Le prototype utilise le lecteur de tours local. Le bouton Rejouer relance le scénario dans la version courante. Il ne crée pas de fichier de replay classique. Les cartes personnalisées restent à développer.

Voir les [mesures des déplacements et des collisions](mesures-deplacements.md) et la [première campagne](mesures-batailles.md).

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
