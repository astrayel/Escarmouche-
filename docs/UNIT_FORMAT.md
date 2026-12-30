# Format ouvert d'unités Escarmouche (`escarmouche-unit-v1`)

Les unités personnalisées sont stockées dans le sous-répertoire **`units/`** du jeu (un fichier `<id>.json` par unité). Elles peuvent être créées depuis **l'Atelier d'unités intégré au jeu**, depuis **l'éditeur externe** (`tools/unit_editor/unit_editor.py`), ou directement par une **IA** (en écrivant du JSON conforme à `docs/unit.schema.json` ou via le **serveur MCP** intégré).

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
    "scale": 1.0
  },
  "stats": {
    "hp": 240,
    "armor": 4,
    "speed": 330,
    "sight": 68,
    "aura": 0,
    "heal": 0,
    "mines": 0,
    "smoke": 1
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
| `appearance.costume` | `string` | non (`"rifle"`) | Modèle 3D : `rifle`, `sabre`, `smg`, `lmg`, `sniper`, `grenadier`, `sapper`, `flamer`, `officer`, `medic`, `cav_sabre`, `cav_rifle`. |
| `appearance.helmet` | `string` | non (`"adrian"`) | `adrian` (casque bleu) ou `stahlhelm` (casque rouge). |
| `appearance.tint` | `string` | non (`""`) | Teinte hexadécimale `#RRGGBB` mélangée à la couleur du camp, ou `""`. |
| `appearance.scale` | `float` (0.75–1.4) | non (`1.0`) | Échelle visuelle du modèle. |
| `stats.hp` | `int` (40–5000) | non (`220`) | Points de vie par soldat (référence : fusilier = 220). |
| `stats.armor` | `int` (0–120) | non (`0`) | Blindage (réduit les dégâts si supérieur à la perforation). |
| `stats.speed` | `int` (100–1200) | non (`290`) | Vitesse en cm/s (`290` = 2,9 m/s ; cavalerie ≈ 800). |
| `stats.sight` | `int` (25–140) | non (`55`) | Portée de vision en mètres. |
| `stats.aura` | `int` (0–4000) | non (`0`) | Rayon d'aura d'officier en cm (`1800` = 18 m). |
| `stats.heal` | `int` (0–30) | non (`0`) | Vitesse de soin / réparation (`7` pour médecin). |
| `stats.mines` | `int` (0–12) | non (`0`) | Nombre de mines / charges transportées. |
| `stats.smoke` | `int` (0–6) | non (`0`) | Nombre de grenades fumigènes. |
| `weapon1` | `string` ou `object` | **oui** | Identifiant d'arme ci-dessous (les dégâts sont définis par l'arme). |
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

Débloqués dans l'éditeur en jeu et dans l'éditeur externe / MCP avec le code secret **`ARCANA1914`** :
- **Feu (`fire`)** : `fireball`, `meteor_rain`, `flame_nova`, `fire_wall`, `dragon_breath`, `phoenix_ash`, `ember_volley`, `magma_surge`, `solar_flare`
- **Glace (`ice`)** : `frost_bolt`, `blizzard`, `ice_wall`, `glacial_armor`, `cryo_nova`, `tidal_wave`, `arctic_mist`, `hailstorm`, `deep_freeze`
- **Foudre (`storm`)** : `chain_lightning`, `thunderstorm`, `tailwind`, `gale_push`, `blink_step`, `emp_pulse`, `sky_lance`, `cyclone`, `static_cloak`
- **Terre (`earth`)** : `earthquake`, `stone_skin`, `iron_fortress`, `shrapnel_burst`, `gravity_crush`, `transmute_gold`, `titan_stomp`, `steel_thorns`, `dust_veil`
- **Lumière (`light`)** : `mass_heal`, `divine_aegis`, `battle_hymn`, `sunbeam`, `purify`, `radiant_surge`, `heroic_leap`, `sanctuary`, `blessing_supply`
- **Ombre (`shadow`)** : `shadow_cloak`, `life_drain`, `terror_wave`, `arcane_bomb`, `shadow_step`, `vampiric_aura`, `toxic_cloud`, `time_warp`, `eclipse`

---

## 5. Studio d'Unités 3D natif (`EscarmoucheUnitEditor.exe`) et Serveur MCP

L'éditeur externe est une **application Windows 3D native** (aucun Python, aucune application web) utilisant directement la charte graphique, les modèles 3D `.msh`, les animations `.bones` et les shaders du jeu. Il est produit à côté de `Escarmouche.exe` par `tools/build.ps1`.

### Application Windows 3D native
Double-cliquez sur `EscarmoucheUnitEditor.exe` pour ouvrir directement la fenêtre Windows **Escarmouche — Studio d'Unités 3D** (caméra orbitale 360°, vue soldat ou escouade en formation, éclairages, animations, portées 3D, VFX tir/sort, édition complète et sauvegarde dans `units/`).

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
Outils MCP exposés : `get_format_spec`, `list_units`, `get_unit`, `create_unit`, `update_unit`, `delete_unit`, `validate_unit`, `unlock_magic`, `list_magic_powers`, `create_magic_power`, `export_to_game`.

### Commandes CLI
```powershell
.\EscarmoucheUnitEditor.exe list
.\EscarmoucheUnitEditor.exe validate .\units\mon_unite.json
.\EscarmoucheUnitEditor.exe export C:\Jeux\Escarmouche\units
```

### Import dans le jeu
Les unités enregistrées depuis le Studio 3D ou exportées dans le sous-répertoire `units/` du jeu sont automatiquement chargées au lancement d'Escarmouche (et importables via le bouton **Importer JSON**).
