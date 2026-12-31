# Contrat commun entre le pipeline et le jeu (v1, 2026-12-31)

## Fichier, maillage et textures

- Un fichier par modèle et par camp : `<modèle>_b.glb` et `<modèle>_r.glb`. Modèles couverts par ce contrat : `rifle sabre smg lmg sniper grenadier sapper flamer officer medic crew cav_sabre cav_rifle`, soit 26 fichiers (étape 1). Les modèles rigides sans os (`mortar`, `hmg`) et les véhicules, pièces, bateaux et avions suivent des règles distinctes (étapes 2 et 3).
- 1 unité = 1 m. Dans le `.glb`, Y vers le haut, sol à Y = 0, regard vers +Z. Dans Blender : sol à Z = 0, regard vers -Y.
- Un seul maillage, un seul matériau, un seul jeu d'UV. Ni clé de forme, ni objet annexe.
- Triangles : au plus 1,5 fois l'original, qui en a environ 9 500 à pied et 10 200 à cheval. Le jeu calcule les niveaux lointains.
- Textures de 1024 × 1024 : couleur avec le **masque d'équipe dans l'alpha** (opaque sur le tissu à teinter, transparent ailleurs), normales tangentes, rugosité dans le canal vert.
- Deux os au plus par sommet ; au-delà, seuls les deux plus lourds sont gardés.

## Squelette

Mêmes noms, mêmes parents, même pose de repos (2 cm près) que le modèle exporté par le jeu. L'ordre des os est libre. Aucun os ajouté ni retiré. `R` est la droite du soldat.

- **À pied, 18 os** : `bassin` (racine) → `torso` → `head` ; `torso` → `uaR` → `faR` → `haR` → `arme` ; `torso` → `uaL` → `faL` → `haL` ; `bassin` → `cuR` → `tiR` → `piR` → `orR`, et de même `cuL tiL piL orL`.
- **À cheval, 34 os** : les mêmes, avec `bassin` enfant de `corps` (racine) ; `corps` → `encolure` → `tete_ch` ; `corps` → `queue` ; quatre jambes `cuisse…` → `canon…` → `sabot…`, suffixes `AVD AVG ARD ARG`.
- La racine reste sur place : elle peut osciller, jamais avancer. Le jeu déplace l'unité.

## Actions

- **Nom** : `état.variante`, minuscules sans accent. L'état est le texte avant le premier point. Les 64 états sont listés plus bas ; tout autre nom est signalé et ignoré.
- **Remplacement** : dès qu'un modèle a une action pour un état, seules les siennes servent. Sans action pour un état, le jeu garde son affichage actuel.
- **Parents** : sans action pour `aimb`, `kneelb`, `proneb`, `idle_short`, `idle_lead` ou `run_fight`, le modèle prend ses propres `aim`, `kneel`, `prone`, `idle`, `idle` ou `run`, avant les clips du jeu.
- **Première variante** : `état` seul ou `état.base`, sinon la première par ordre alphabétique. Le jeu commence tout repos par elle. 255 variantes au plus par état.
- **Doublons** : `idle.fume.001`, renommé par Blender, compte comme une variante de plus, avec avertissement.
- **Anciens noms** : un export de `glb.py` ou du Studio contient tous les clips du modèle sous leur nom (`run`, `trail`, `kneelb1`… ou `état.variante` pour une table propre). Les 13 anciens noms français du Studio (`Course`, `Repos`…) restent acceptés comme alias. Ces anciens noms alimentent les états qui les utilisent aujourd'hui, donc s'ajoutent aux nouvelles actions du même état tant qu'ils sont dans le fichier. Si toutes les actions d'un état sont identiques à celles du jeu, l'état est considéré comme non fourni.

## Clés et refus

- Translation, rotation (quaternion) et échelle des os, **interpolation linéaire (`LINEAR`) ou paliers (`STEP`) uniquement**. Des clés de Bézier sortent en `CUBICSPLINE`, refusées par l'outil (et ignorées avec avertissement pour une unité personnalisée dans `units/`).
- Contraintes et IK cuites en clés avant l'export. Première clé à 0 s, 30 clés par seconde en mouvement rapide.
- Dans un cycle, la dernière clé est identique à la première.
- **Refus** : interpolation `CUBICSPLINE`, valeurs non finies dans les pistes, table propre dépassant 16 384 images (avertissement au-delà de 4 000 images), plus de 255 variantes pour un état.
- **Avertissements** : os qui tourne de plus de 90° entre deux images, sommet à plus de 2 cm sous le sol, racine qui avance au lieu de rester sur place, cycle non bouclé, doublon `.001`, action non rattachée à un état connu.

## Propriétés facultatives d'une action

Propriétés personnalisées Blender, exportées dans `animations[i].extras` :

| Propriété | Sens | Défaut |
|---|---|---|
| `metres` | mètres parcourus par cycle, pour une **allure** | `crawl` 0,8, `walk_hurt` 1,1, `cwalk` 1,9 ; sinon celle du jeu : `walk` 1,35, course 1,95, `flee` 2,05, galop 5,2. Toujours la renseigner |
| `respiration` | seconde où commence la boucle finale, pour une **visée** | dernière image tenue |
| `ips` | images par seconde gardées en mémoire, de 5 à 30 | 20 |
| `poids` | fréquence relative de la variante | 1 |

Pour un ancien nom, les défauts sont ceux du clip d'origine.

## Export Blender 5.3.0

```python
for a in bpy.data.actions:
    a.use_fake_user = True   # sinon une action non affectée est perdue à l'enregistrement
bpy.ops.export_scene.gltf(filepath=..., export_format="GLB",
    export_animations=True, export_animation_mode="ACTIONS",
    export_extras=True, export_force_sampling=False)
```

Essayé avec `bpy` 5.3.0 : noms, propriétés et clés linéaires arrivent intacts, y compris après enregistrement et relecture du `.blend`. `export_force_sampling=True` (défaut) recalcule les clés et modifie les durées.

## Lecture d'un état

| Lecture | Règle |
|---|---|
| **cycle** | boucle à sa propre durée ; première et dernière clés identiques |
| **allure** | boucle selon la distance parcourue, un cycle tous les `metres` |
| **une fois** | jouée puis dernière pose tenue ; un état plus prioritaire peut la couper |
| **visée** | 0 s = départ du coup ; recul et manœuvre, puis boucle de `respiration` à la fin, étalée par le jeu sur 3,2 s ; pose identique au début et à la fin de cette boucle |
| **durée imposée** | étirée ou comprimée pour durer exactement le rechargement de l'arme |

La simulation décide de tout le reste : cadence, vitesse, mort. Une animation ne retarde jamais une action ; un tir coupe la précédente.

## Les 64 états

Une ligne en gras est un état nouveau. « Fantassins » désigne les dix modèles à pied hors `crew`.

| État | Modèles qui le jouent | Lecture | Sens |
|---|---|---|---|
| `idle` | `rifle sapper sniper lmg` | cycle | repos, arme longue |
| `idle_short` | `smg medic grenadier flamer` | cycle | repos, arme courte |
| `idle_lead` | `officer` | cycle | repos, commandement |
| `sidle` | `sabre` | cycle | repos au sabre |
| `run` | `rifle sapper sniper lmg crew` | allure | course |
| `run_fight` | fantassins sauf `sabre` | allure | course au combat ; seule course de `smg medic grenadier flamer officer` |
| `walk` | fantassins sauf `sabre`, et `crew` | allure | marche, sous 1,9 m/s |
| `srun` | `sabre` | allure | course au sabre |
| `flee` | fantassins sauf `sabre` | allure | fuite en déroute |
| `haul` | `crew` | allure | tire ou pousse la pièce |
| **`crawl`** | fantassins | allure | rampe sous un feu nourri |
| **`walk_hurt`** | fantassins | allure | marche blessé, sous 1,9 m/s |
| **`cower`** | fantassins | cycle | en déroute, à l'arrêt |
| `aim` | `smg lmg flamer officer medic` | visée | vise et tire debout, arme automatique |
| `aimb` | `rifle sapper sniper grenadier` | visée | idem, fusil à verrou |
| `kneel` | `smg lmg officer medic` | visée | à genou, arme automatique |
| `kneelb` | `rifle sapper sniper grenadier` | visée | à genou, fusil à verrou |
| `prone` | `lmg` | visée | couché, arme automatique |
| `proneb` | `sniper` | visée | couché, fusil à verrou |
| **`fire_hurt`** | fantassins sauf `sabre` | visée | vise et tire blessé, debout |
| **`window`** | fantassins sauf `sabre` | visée | vise depuis une fenêtre |
| **`reload`** | `smg lmg flamer` | durée imposée | change de chargeur debout : 3,5, 5 et 4,5 s |
| **`reload_kneel`** | `smg lmg` | durée imposée | idem, à genou |
| **`reload_prone`** | `lmg` | durée imposée | idem, couché |
| **`prone_in`** | `lmg sniper` | une fois | se couche |
| **`prone_out`** | `lmg sniper` | une fois | se relève |
| `throw` | `grenadier` | une fois | lance une grenade |
| `sstrike` | `sabre` | une fois | coup de sabre |
| **`cast`** | unités ajoutées seulement | une fois | lance un pouvoir |
| **`hit_bullet`** | fantassins | une fois | touché par une balle, debout |
| **`hit_blade`** | fantassins | une fois | touché par une arme blanche, debout |
| **`hit_blast`** | fantassins | une fois | secoué par une explosion, debout |
| `dig` | fantassins sauf `sabre`, et `crew` | cycle | creuse |
| `mend` | `sapper medic` | cycle | répare ou soigne |
| **`mine`** | `sapper` | cycle | pose une mine (2,5 s) |
| **`plant`** | `sapper` | cycle | pose une charge (4,5 s) |
| **`build`** | `sapper` | cycle | répare un pont (15 s) |
| `deathb` | fantassins et `crew` | une fois | tué, tombe en arrière |
| `deathf` | fantassins et `crew` | une fois | tué, tombe en avant |
| **`death_blast`** | fantassins et `crew` | une fois | tué par une explosion |
| **`death_burn`** | fantassins | une fois | tué par les flammes |
| **`death_prone`** | `lmg sniper`, et tout modèle qui fournit `crawl` | une fois | tué couché |
| **`death_run`** | fantassins | une fois | tué en mouvement |
| `gunner` | `crew` | cycle | tireur ou pointeur |
| `loader` | `crew` | visée | chargeur ; 0 s = départ du coup |
| `spotter` | `crew` | cycle | observateur |
| **`setup`** | `crew` | cycle | met la pièce en batterie (2 à 4,5 s) |
| **`mg_gunner`** | `crew` | cycle | tireur de mitrailleuse |
| **`mg_loader`** | `crew` | visée | pourvoyeur de mitrailleuse |
| **`mortar_gunner`** | `crew` | cycle | pointeur de mortier |
| **`mortar_loader`** | `crew` | visée | chargeur de mortier |
| `cidle_s` | `cav_sabre` | cycle | repos |
| `cidle_r` | `cav_rifle` | cycle | repos |
| `cgallop_s` | `cav_sabre` | allure | galop |
| `cgallop_r` | `cav_rifle` | allure | galop |
| `cstrike` | `cav_sabre` | une fois | coup de sabre à l'arrêt |
| `cgstrike` | `cav_sabre` | allure | coup de sabre au galop |
| `caim` | `cav_rifle` | visée | vise et tire à l'arrêt |
| `cgaim` | `cav_rifle` | allure | tire au galop |
| **`cwalk`** | `cav_sabre cav_rifle` | allure | au pas, sous 2 m/s |
| **`cflee`** | `cav_sabre cav_rifle` | allure | fuite en déroute |
| `cdeath` | `cav_sabre cav_rifle` | une fois | tué |
| **`cdeath_run`** | `cav_sabre cav_rifle` | une fois | tué au galop |
| `graze` | bétail, aucun `.glb` | cycle | broute |

Point encore ouvert chez le propriétaire : `walk_hurt` sous 1,9 m/s seulement (retenu) ou pour tout blessé en mouvement. Dans le second cas, `metres` devra approcher 2.
