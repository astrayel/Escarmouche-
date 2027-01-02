# Batailles massives dans Escarmouche

Le premier prototype suit la feuille de route ci-dessous. La référence est le [bac à sable d’UEBS2](https://store.steampowered.com/app/1468720/Ultimate_Epic_Battle_Simulator_2/). Le premier objectif est une bataille jouable de **20 000 unités au total**, avec les armées et le terrain d’Escarmouche. Garder le mode classique disponible.

## Essayer le prototype

Dans le menu principal, ouvrir **Batailles massives · prototype**. Choisir la carte, le nombre de camps (2 à 8), les effectifs et la graine. Les boutons de la ligne **Par camp** sont des raccourcis. Les champs acceptent des effectifs différents et dépassent l’ancienne limite de 10 000 par camp. Cliquer sur **Préparer la bataille**. Examiner le terrain en pause, puis lancer la bataille. Chaque camp commence avec des fusiliers.

**Carte** propose toutes les cartes lisibles du jeu et de l’éditeur (★), ainsi que **Terrain du scénario** pour les trois arènes de test. Sur une carte du jeu, le moteur reprend les départs disponibles et complète les emplacements manquants par des points éloignés. Les unités se répartissent sur les cellules praticables. Elles utilisent la navigation du jeu pour contourner les obstacles. Les camps sont tous adversaires.

**Capacité et sécurité.** Le nombre déployable dépend des emplacements libres, du gabarit, de la surface et de la mémoire. L’arène peut grandir jusqu’à la taille maximale des cartes du moteur. Si le placement automatique échoue, le menu conserve les effectifs pour permettre une correction. Vérifier la mémoire disponible avant un essai massif. Le garde-fou porte sur la simulation, après le chargement. Si un seul cycle dépasse une seconde, le jeu suspend la simulation et indique sa durée. Utiliser **Reprendre** pour réessayer ou **Retour** pour réduire les effectifs. Un nouveau dépassement provoque une nouvelle pause.

La bataille prend fin quand il reste au plus un camp actif ou après dix minutes simulées. À partir de trois camps, les compteurs indiquent les survivants, l’effectif initial et les pertes entre parenthèses. Le bilan territorial compte les secteurs de 32 × 32 m occupés par un seul camp, disputés entre plusieurs camps ou libres. Il est actualisé toutes les dix étapes de simulation, soit deux fois par seconde à vitesse normale. Un secteur vide redevient libre. L’occupation décrit la présence sur le terrain, elle ne rapporte aucun point de victoire.

| Commande | Effet |
|---|---|
| Espace | Pause ou reprise |
| Sélecteur de vitesse | De ×0,25 à ×4 selon le débit de la machine |
| Molette, boutons central et droit | Zoom, déplacement et rotation |
| Vue générale, Gros plan | Recentrer la caméra |
| Rejouer | Recréer les positions et la graine initiales |
| Revoir avec les ordres | Relire depuis le départ avec les commandes de la partie en cours |
| Vue soldat | Cliquer sur un fantassin après le lancement |
| Échap | Quitter la vue soldat ou revenir aux réglages |

### Placement individuel et ordres sur la carte

- **Placer une à une**. Choisir le camp, le groupe et le type. Chaque clic sur un emplacement libre y place la prochaine unité de l’effectif existant. Cliquer sur une unité du groupe puis au sol pour la repositionner. Après la dernière unité, la sélection revient à la première. **Centrer** rapproche la caméra, **Ctrl+Z** annule la dernière modification avant le départ.
- **Ordre individuel**. Choisir une action, cliquer sur l’unité puis sur la destination. Le clic droit annule la sélection. **Chercher l’ennemi** prend effet dès la sélection.
- **Ordre au groupe**. Choisir le camp, la formation, l’action puis cliquer sur le terrain. Les destinations tiennent compte de la position de chaque unité par rapport au centre du groupe.
- Après le départ, ouvrir **Ordres** dans la barre du haut pour commander les unités, y compris pendant une pause. Le placement instantané reste réservé à la préparation.

| Action | Effet |
|---|---|
| Tenir une place | Rejoindre la position puis la défendre |
| Assaut d’une place | Avancer en engageant les ennemis puis tenir la position conquise |
| Se déplacer | Rejoindre le point indiqué |
| Chercher l’ennemi | Poursuivre un adversaire vivant et réévaluer la cible chaque seconde simulée |

**Rejouer** rétablit les placements et ordres préparés avant le départ et permet de refaire la bataille autrement.

**Revoir avec les ordres** reproduit aussi les commandes en cours de partie. Le moteur conserve la carte, la graine et le pas auquel il a reçu chaque ordre, y compris les déplacements et attaques en vue soldat. La caméra, la vitesse et la pause restent libres. Les commandes de combat sont désactivées en relecture. Si on relit avant la fin, la simulation continue après le dernier ordre enregistré. Le journal reste en mémoire jusqu’au retour au menu ou au redémarrage modifiable.

### Vue soldat

Après le départ, cliquer sur **Vue soldat** puis sur un fantassin de n’importe quel camp. Les véhicules et les cavaliers ne sont pas sélectionnables dans cette vue. La barre du haut indique le camp et la santé du soldat.

- Maintenir le bouton droit et bouger la souris pour regarder autour de soi.
- Les flèches donnent de courts ordres de déplacement dans le repère de la caméra.
- Pointer le réticule central sur un ennemi et cliquer à gauche pour ordonner une attaque ciblée. Le moteur gère la portée, la poursuite, les tirs et les rechargements selon les règles normales du soldat.
- Échap ou un second clic sur **Vue soldat** rend la caméra libre. La mort du soldat fait de même. En relecture, on peut observer depuis un soldat sans le commander.

### Dessiner les formations

Pendant la pause initiale, sélectionner le camp souhaité, puis choisir de **1 à 8 formations**. Le jeu répartit les fusiliers à parts égales et attribue le reste aux premiers groupes. Changer ce nombre réinitialise les tracés, les types, les effectifs par groupe et les ordres du camp sélectionné. **Ctrl+Z** restaure le découpage précédent.

Cliquer sur un repère (A1, B2…) ou choisir le groupe dans la liste qui indique son effectif. Maintenir le bouton gauche et tracer le premier rang sur le terrain. La longueur du segment et l’espacement (0,80 à 6 m) déterminent le nombre d’unités de front. Les autres remplissent les rangs derrière eux. La flèche indique leur orientation. **Inverser** change le côté du segment où les rangs se forment.

Relâcher pour placer le groupe sélectionné. Les rectangles doivent rester séparés d’au moins la somme des deux rayons de collision avec une marge de 2 cm. Pour les arènes classiques à deux camps, le rectangle doit tenir dans sa moitié de terrain et rester en retrait de la rivière. Sur les cartes libres, la validation contrôle les emplacements et les obstacles au relâchement. Un tracé rouge conserve le placement précédent. Le clic droit annule le trait en cours, **Ctrl+Z** annule la dernière modification et **Position initiale** rétablit le camp sélectionné. Un nouveau trait remplace le placement du groupe sélectionné. Placer les exceptions individuelles après avoir dessiné le groupe.

Le lancement verrouille la composition et les tracés. **Rejouer** reprend les tracés et permet de les modifier avant le nouveau départ.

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
| Chercher l’ennemi | Poursuit les adversaires au-delà des 80 m |

Les ordres personnalisés remplacent celui du scénario pour le groupe choisi. Sur la carte du pont, conserver **Ordre du scénario** pour les groupes A qui doivent rejoindre les places assignées au-delà de la rivière.

### Scénarios de référence à deux camps

Sur une carte libre, à plus de deux camps ou au-delà de 25 000 unités dans un camp, la poursuite est l’ordre par défaut. Les scénarios de référence ci-dessous utilisent les positions et ordres historiques pour la plaine et le pont.

Le compteur suit les pertes et les survivants de chaque camp. Sur le pont, il donne aussi le nombre de soldats du camp A vivants au-delà de la sortie. Les trois scénarios utilisent une carte de 768 × 384 m sans décor construit, par défaut des lignes de 200 fusiliers et un espacement de 1,5 m. Le brouillard est actif dans la simulation. Le spectateur voit les deux camps.

- **Choc des lignes** place les premiers rangs à 32 m par défaut et lance la recherche active des adversaires.
- **Marche en plaine** donne aux deux armées un déplacement de 80 m dans le sens de leurs flèches, limité au bord de la carte.
- **Franchissement du pont** envoie le camp A vers des destinations individuelles sur l’autre rive, par un unique passage de 6 m de large. Le camp B reste en réserve. Les fusiliers disposent de huit files, les cavaliers de trois et les chars lourds d’une seule. Les véhicules en file unique donnent priorité à celui qui est le plus avancé. Si le camp A comporte des unités plus larges que les fantassins, ses positions de départ sont translatées de 392 m pour définir les destinations sur la rive droite. Les défenseurs peuvent en bloquer l’accès.

Les tests de franchissement couvrent trois exemplaires de chacun des douze nouveaux types et une colonne mixte de dix fusiliers, six cavaliers et deux chars lourds. Les mesures de performance à grande échelle publiées précédemment concernent les fusiliers.

Le prototype utilise le lecteur de tours local. Le bouton Rejouer relance le scénario dans la version courante. Il ne crée pas de fichier de replay classique.

Voir les [mesures des déplacements et des collisions](mesures-deplacements.md) et la [première campagne](mesures-batailles.md).

## Parcours du prototype

1. Choisir la carte, les camps et les effectifs. Tracer les formations à la souris, régler leur profondeur, leur orientation et leur espacement.
2. Préparer les ordres initiaux, lancer la bataille et suivre le front en caméra libre. Prévoir pause, ralenti et accélération en solo.
3. Lire les pertes, les survivants et le contrôle du terrain par camp. Pouvoir revoir la bataille avec la même graine.
4. Prendre la vue d’un fantassin, le déplacer et désigner une cible.

## État des vérifications

Voir la [campagne du prototype à huit camps](mesures-prototype.md). Les mesures par effectif utilisent les scénarios reproductibles à deux camps. Les essais sur les 18 cartes vérifient séparément le démarrage à huit camps.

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
