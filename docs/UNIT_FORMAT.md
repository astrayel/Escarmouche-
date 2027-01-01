# Format ouvert d'unités Escarmouche (`escarmouche-unit-v1`)

Les unités personnalisées sont stockées dans le sous-répertoire **`units/`** du jeu (un fichier `<id>.json` par unité, accompagné au besoin de son `.glb`/`.gltf` et de sa texture). Elles peuvent être créées depuis **le Studio d'Unités 3D** (intégré au jeu ou lancé par `EscarmoucheUnitEditor.exe`), ou directement par une **IA** (en écrivant du JSON conforme à `docs/unit.schema.json` ou via le **serveur MCP** intégré à `EscarmoucheUnitEditor.exe --mcp`).

---

## 1. Exemple complet

```json
{
  "format": "escarmouche-unit-v1",
  "id": "chasseur_alpin",
  "name": { "fr": "Chasseur alpin", "en": "Alpine Hunter" },
  "description": {
    "fr": "Tireur mobile de montagne, armé d'une carabine et de grenades.",
    "en": "Mobile mountain skirmisher armed with a carbine and grenades."
  },
  "at": "barracks",
  "squad": 6,
  "cost": [110, 0],
  "time": 180,
  "appearance": {
    "costume": "grenadier",
    "helmet": "adrian",
    "tint": "#3b5e4c",
    "tint_strength": 0.65,
    "wear": 0.0,
    "scale": 1.0,
    "scale_xyz": [1.0, 1.0, 1.0],
    "custom_mesh": "",
    "custom_texture": "",
    "vfx": {
      "muzzle_color": "#ffd27a",
      "aura_color": "#e0a94a",
      "magic_color": "#a78bfa"
    }
  },
  "stats": {
    "hp": 240,
    "armor": 4,
    "speed": 330,
    "sight": 68,
    "aura": 0,
    "heal": 0,
    "mines": 0,
    "smoke": 1,
    "aa": 0,
    "aa_range": 0
  },
  "weapon1": "carbine",
  "weapon2": "frag_grenade",
  "magic": null
}
```

---

## 2. Référence des champs

| Champ | Type | Obligatoire | Description |
|---|---|---|---|
| `format` | `string` | recommandé | Toujours `"escarmouche-unit-v1"`. |
| `id` | `string` | **oui** | Identifiant unique (`^[a-z0-9][a-z0-9_-]{0,47}$`), nom du fichier `<id>.json`. |
| `name` | `{fr, en}` | recommandé | Nom affiché dans les menus et infobulles. |
| `description` | `{fr, en}` | non | Description tactique affichée au survol. |
| `at` | `string` | non (`"barracks"`) | Bâtiment producteur : `hq`, `barracks`, `stable`, `factory`, `shipyard`, `airfield`. |
| `squad` | `int` (1–12) | non (`6`) | Nombre d'hommes par escouade. |
| `cost` | `[int, int]` | non (`[100, 0]`) | `[vivres, carburant]`. |
| `time` | `int` (40–1200) | non (`180`) | Durée de formation en tics (`20` tics = `1` seconde). |
| `appearance.costume` | `string` | non (`"rifle"`) | Un des 30 modèles de `list_unit_templates`, dont les véhicules, pièces, bateaux et avions. |
| `class` | `string` | déduite | Le Studio reprend la classe du modèle. |
| `stats.radius` | entier | selon modèle | Rayon de collision en cm, de 24 à 300. |
| `stats.cargo` / `stats.crew` | entiers | selon modèle | Places de transport (0 à 60) et servants (0 à 3). |
| `stats.setup` / `stats.turret` | entier / booléen | selon modèle | Temps de mise en batterie (0 à 1200 tics) et présence d’une tourelle. |
| `appearance.custom_surface` | PNG | facultatif | Normales RVB et rugosité dans l’alpha. |
| `appearance.helmet` | `string` | non (`"adrian"`) | `adrian` (camp bleu `_b`) ou `stahlhelm` (camp rouge `_r`). |
| `appearance.tint` | `string` | non (`""`) | Teinte hexadécimale `#RRGGBB` mélangée à la couleur du camp, ou `""`. |
| `appearance.tint_strength` | `float` (0.05–1.0) | non (`0.65`) | Intensité du mélange de `tint` sur la couleur du camp. |
| `appearance.wear` | `float` (0.0–0.65) | non (`0.0`) | Usure visuelle appliquée à la texture. |
| `appearance.scale` | `float` (0.75–1.45) | non (`1.0`) | Échelle visuelle globale du modèle. |
| `appearance.scale_xyz` | `[float, float, float]` (0.7–1.5) | non (`[1, 1, 1]`) | Échelle par axe `[X, Y, Z]`. |
| `appearance.custom_mesh` | `string` | non (`""`) | Nom d'un fichier `.glb` ou `.gltf` placé dans `units/` (voir section 5). Sans lui, l'unité suit le modèle et les animations de `costume` + `helmet`. |
| `appearance.custom_texture` | `string` | non (`""`) | Nom d'une texture d'albédo (`.png`, `.jpg`, `.webp`) placée dans `units/`. |
| `appearance.vfx` | `object` | non | Couleurs `#RRGGBB` (`muzzle_color`, `aura_color`, `magic_color`) et `trail` (`none`, `dust`, `sparks`, `embers`, `frost`, `shadow`). |
| `stats.hp` | `int` (40–5000) | non (`220`) | Points de vie par soldat (référence : fusilier = 220). |
| `stats.armor` | `int` (0–120) | non (`0`) | Blindage (réduit les dégâts si supérieur à la perforation). |
| `stats.speed` | `int` (100–3000) | non (`290`) | Vitesse en cm/s (`290` = 2,9 m/s ; cavalerie ≈ 800). |
| `stats.sight` | `int` (25–140) | non (`55`) | Portée de vision en mètres. |
| `stats.aura` | `int` (0–4000) | non (`0`) | Rayon d'aura d'officier en cm (`1800` = 18 m). |
| `stats.heal` | `int` (0–30) | non (`0`) | Vitesse de soin / réparation (`7` pour médecin). |
| `stats.mines` | `int` (0–12) | non (`0`) | Nombre de mines / charges transportées. |
| `stats.smoke` | `int` (0–6) | non (`0`) | Nombre de grenades fumigènes. |
| `stats.aa` | `int` (0–60) | non (`0`) | Dégâts antiaériens. |
| `stats.aa_range` | `int` (0–12000) | non (`0`) | Portée antiaérienne en cm. |
| `weapon1` | `string` ou `object` | **oui** | Arme du catalogue, `native_<modèle>_<index>` à partir de zéro ou `none` pour une unité sans arme (les dégâts sont définis par l'arme). |
| `weapon2` | `string` ou `null` | non (`null`) | Seconde arme optionnelle. |
| `magic` | `object` ou `null` | non (`null`) | `{ "id": "<pouvoir>", "cooldown": 220, "power": 190 }` (débloqué par code secret). |

---

## 3. Catalogue des armes prédéfinies (`weapon1`, `weapon2`)

| Catégorie | `id` | Nom | Portée | Dégâts | Perf. |
|---|---|---|---:|---:|---:|
| Fusils | `rifle_std` | Fusil réglementaire | 50 m | 58 | 12 |
| Fusils | `carbine` | Carabine légère | 40 m | 50 | 10 |
| Fusils | `sniper_rifle` | Fusil de précision | 95 m | 310 | 22 |
| Fusils | `at_rifle` | Fusil antichar | 65 m | 185 | 75 |
| Armes blanches | `sabre` | Sabre de cavalerie | 1,9 m | 78 | 4 |
| Armes blanches | `bayonet` | Baïonnette | 1,7 m | 65 | 3 |
| Armes blanches | `trench_spade` | Pelle de tranchée | 1,65 m | 72 | 5 |
| Armes blanches | `assault_axe` | Hache d'assaut | 1,75 m | 95 | 8 |
| Pistolets / PM | `revolver` | Revolver d'officier | 22 m | 38 | 7 |
| Pistolets / PM | `semi_pistol` | Pistolet semi-auto | 21 m | 28 | 6 |
| Pistolets / PM | `smg_std` | Pistolet-mitrailleur | 28 m | 22 | 6 |
| Explosifs | `frag_grenade` | Grenade à fragmentation | 32 m | 125 | 75 |
| Explosifs | `at_grenade` | Grenade antichar | 24 m | 180 | 120 |
| Explosifs | `dynamite` | Bâton de dynamite | 22 m | 210 | 95 |
| Armes d'appui | `lmg_std` | Fusil-mitrailleur | 56 m | 24 | 14 |
| Armes d'appui | `flamer_std` | Lance-flammes | 17 m | 16 | 40 |

---

## 4. Pouvoirs magiques (54 pouvoirs, 6 écoles)

Débloqués dans le Studio et dans le serveur MCP avec le code secret **`ARCANA1914`** :
- **Feu (`fire`)** : `fireball`, `meteor_rain`, `flame_nova`, `fire_wall`, `dragon_breath`, `phoenix_ash`, `ember_volley`, `magma_surge`, `solar_flare`
- **Glace (`ice`)** : `frost_bolt`, `blizzard`, `ice_wall`, `glacial_armor`, `cryo_nova`, `tidal_wave`, `arctic_mist`, `hailstorm`, `deep_freeze`
- **Foudre (`storm`)** : `chain_lightning`, `thunderstorm`, `tailwind`, `gale_push`, `blink_step`, `emp_pulse`, `sky_lance`, `cyclone`, `static_cloak`
- **Terre (`earth`)** : `earthquake`, `stone_skin`, `iron_fortress`, `shrapnel_burst`, `gravity_crush`, `transmute_gold`, `titan_stomp`, `steel_thorns`, `dust_veil`
- **Lumière (`light`)** : `mass_heal`, `divine_aegis`, `battle_hymn`, `sunbeam`, `purify`, `radiant_surge`, `heroic_leap`, `sanctuary`, `blessing_supply`
- **Ombre (`shadow`)** : `shadow_cloak`, `life_drain`, `terror_wave`, `arcane_bomb`, `shadow_step`, `vampiric_aura`, `toxic_cloud`, `time_warp`, `eclipse`

---

## 5. Modèle 3D personnalisé (`.glb`) et animations

Une unité peut embarquer son propre modèle `.glb` / `.gltf` via `appearance.custom_mesh` (fichier placé dans `units/` à côté du `.json`). Il suit le contrat complet défini dans [docs/contrat-glb.md](contrat-glb.md) :

- **Squelette** : 18 os à pied (`foot`) ou 34 os à cheval (`horse`), reconnus par nom (même hiérarchie et pose de repos à 2 cm près que le modèle de base `costume`).
- **Actions** : nommées `état.variante` parmi les 64 états du moteur (y compris `cast` pour les pouvoirs magiques). Les variantes présentes remplacent celles du jeu pour cet état ; tout état absent retombe sur le modèle de base.
- **Clés et propriétés** : interpolation `LINEAR` ou `STEP` uniquement (`CUBICSPLINE` refusé), valeurs finies, au plus 16 384 images par table. Propriétés `extras` facultatives : `metres`, `respiration`, `ips`, `poids`.
- **Refus au chargement** : si une piste du `.glb` est refusée (ex. clés `CUBICSPLINE` ou valeurs non finies), le jeu journalise un avertissement (`push_warning`) et retombe sur les animations du modèle de base.
- **Sans `custom_mesh`** : l'unité suit automatiquement la table d'animations (propre ou commune) de son modèle de base (`costume` + `helmet`).

---

## 6. Studio d'Unités 3D (`EscarmoucheUnitEditor.exe`) et Serveur MCP

`EscarmoucheUnitEditor.exe` (produit à côté de `Escarmouche.exe` par `tools/build.ps1`, avec l'icône du jeu) remplit trois rôles sans dépendance Python ni web :

### Lanceur du Studio d'Unités 3D
Double-cliquez sur `EscarmoucheUnitEditor.exe` (placé dans le même dossier que `Escarmouche.exe`, ou depuis la racine du dépôt en développement) : il lance `Escarmouche.exe -- --unit-studio --fenetre` et ouvre directement la fenêtre **Escarmouche — Studio d'Unités 3D** (caméra orbitale 360°, vue soldat ou escouade, éclairages, liste filtrable et lecture de **tous les états et variantes** du modèle, export `.glb` complet avec toutes les animations, import `.glb`, portées 3D, VFX tir/sort, sauvegarde dans `units/`).

### Configuration du serveur MCP (JSON-RPC 2.0 sur stdio)
```json
{
  "mcpServers": {
    "escarmouche-units": {
      "command": "C:\\chemin\\vers\\EscarmoucheUnitEditor.exe",
      "args": ["--mcp", "--units-dir", "C:\\chemin\\vers\\units"]
    }
  }
}
```
Le [guide de peinture et des variantes](studio-peinture.md) décrit les outils suivants.

- `list_unit_templates`, `get_unit_template`, `create_from_template`
- `inspect_texture`, `preview_texture`, `paint_texture`
- `get_format_spec` : retourne la spécification complète (`escarmouche-unit-v1`, costumes, casques, bâtiments, catalogue d'armes, ainsi que le contrat `.glb` et la liste des 64 états d'animation).
- `list_units`, `get_unit`, `validate_unit`, `create_unit`, `update_unit`, `delete_unit` : gestion CRUD et validation des unités (y compris `appearance.custom_mesh` et `appearance.custom_texture`).
- `unlock_magic`, `list_magic_powers`, `create_magic_power` : accès aux pouvoirs magiques après déblocage.
- `export_to_game` : copie les `.json` (et leurs fichiers `custom_mesh` / `custom_texture` / `custom_surface` associés s'ils existent) vers le dossier `units/` du jeu.

### Commandes CLI
```powershell
.\EscarmoucheUnitEditor.exe list
.\EscarmoucheUnitEditor.exe validate .\units\mon_unite.json
.\EscarmoucheUnitEditor.exe export C:\Jeux\Escarmouche\units
```

### Import dans le jeu
Les unités enregistrées depuis le Studio 3D ou exportées dans le sous-répertoire `units/` du jeu sont automatiquement chargées au lancement d'Escarmouche (et importables via le bouton **Importer JSON**).
