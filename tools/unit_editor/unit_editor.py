#!/usr/bin/env python3
"""
Escarmouche — Éditeur d'unités externe + Serveur MCP (Model Context Protocol).
Format ouvert : escarmouche-unit-v1 (voir docs/UNIT_FORMAT.md).

Usages :
  python3 tools/unit_editor/unit_editor.py --web [--port 8765] [--units-dir ./units]
  python3 tools/unit_editor/unit_editor.py --mcp [--units-dir ./units]
  python3 tools/unit_editor/unit_editor.py list|validate|export ...
"""
from __future__ import annotations

import argparse
import hashlib
import http.server
import json
import os
import re
import shutil
import sys
import urllib.parse
from pathlib import Path
from typing import Any

FORMAT_VERSION = "escarmouche-unit-v1"
SECRET_CODE = "ARCANA1914"
VALID_ID_RE = re.compile(r"^[a-z0-9][a-z0-9_-]{0,47}$")

COSTUMES = [
    {"id": "rifle", "class": "foot", "fr": "Fusilier", "en": "Rifleman"},
    {"id": "sabre", "class": "foot", "fr": "Sabreur", "en": "Sabre infantry"},
    {"id": "smg", "class": "foot", "fr": "Pistolet-mitrailleur", "en": "Submachine gunner"},
    {"id": "lmg", "class": "foot", "fr": "Mitrailleur léger", "en": "Light machine gunner"},
    {"id": "sniper", "class": "foot", "fr": "Tireur d'élite (ghillie)", "en": "Sniper (ghillie)"},
    {"id": "grenadier", "class": "foot", "fr": "Grenadier (musette)", "en": "Grenadier (satchel)"},
    {"id": "sapper", "class": "foot", "fr": "Sapeur (pelle)", "en": "Sapper (spade)"},
    {"id": "flamer", "class": "foot", "fr": "Lance-flammes (réservoirs)", "en": "Flamethrower (tanks)"},
    {"id": "officer", "class": "foot", "fr": "Officier (képi)", "en": "Officer (cap)"},
    {"id": "medic", "class": "foot", "fr": "Médecin (croix)", "en": "Medic (cross)"},
    {"id": "cav_sabre", "class": "horse", "fr": "Cavalier sabre", "en": "Sabre cavalry"},
    {"id": "cav_rifle", "class": "horse", "fr": "Cavalier fusil", "en": "Rifle cavalry"},
]
COSTUME_IDS = {c["id"] for c in COSTUMES}
HELMETS = ["adrian", "stahlhelm"]
BUILDINGS = ["hq", "barracks", "stable", "factory", "shipyard", "airfield"]
EFFECTS = ["blast", "chain", "frost", "heal", "shield", "haste", "stealth", "blink", "fear", "drain", "smoke", "transmute", "quake", "barricade"]
SCHOOLS = ["fire", "ice", "storm", "earth", "light", "shadow"]

WEAPONS = [
    {"id": "rifle_std", "cat": "rifle", "fr": "Fusil réglementaire", "en": "Service rifle", "k": "rifle", "range": 5000, "dmg": 58, "pen": 12, "reload": 70, "acc": 14, "supp": 12},
    {"id": "carbine", "cat": "rifle", "fr": "Carabine légère", "en": "Light carbine", "k": "rifle", "range": 4000, "dmg": 50, "pen": 10, "reload": 56, "acc": 15, "supp": 10},
    {"id": "sniper_rifle", "cat": "rifle", "fr": "Fusil de précision", "en": "Sniper rifle", "k": "sniper", "range": 9500, "dmg": 310, "pen": 22, "reload": 145, "acc": 68, "supp": 38},
    {"id": "at_rifle", "cat": "rifle", "fr": "Fusil antichar", "en": "Anti-tank rifle", "k": "sniper", "range": 6500, "dmg": 185, "pen": 75, "reload": 150, "acc": 52, "supp": 24},
    {"id": "sabre", "cat": "melee", "fr": "Sabre de cavalerie", "en": "Cavalry sabre", "k": "sabre", "range": 190, "dmg": 78, "pen": 4, "reload": 22, "acc": 84, "supp": 0},
    {"id": "bayonet", "cat": "melee", "fr": "Baïonnette", "en": "Bayonet", "k": "sabre", "range": 170, "dmg": 65, "pen": 3, "reload": 20, "acc": 82, "supp": 0},
    {"id": "trench_spade", "cat": "melee", "fr": "Pelle de tranchée", "en": "Trench spade", "k": "sabre", "range": 165, "dmg": 72, "pen": 5, "reload": 24, "acc": 80, "supp": 4},
    {"id": "assault_axe", "cat": "melee", "fr": "Hache d'assaut", "en": "Assault axe", "k": "sabre", "range": 175, "dmg": 95, "pen": 8, "reload": 28, "acc": 78, "supp": 6},
    {"id": "revolver", "cat": "pistol", "fr": "Revolver d'officier", "en": "Officer revolver", "k": "smg", "range": 2200, "dmg": 38, "pen": 7, "reload": 26, "acc": 20, "supp": 5, "mag": 6, "magreload": 65},
    {"id": "semi_pistol", "cat": "pistol", "fr": "Pistolet semi-auto", "en": "Semi-auto pistol", "k": "smg", "range": 2100, "dmg": 28, "pen": 6, "reload": 15, "acc": 16, "supp": 4, "mag": 8, "magreload": 55},
    {"id": "smg_std", "cat": "pistol", "fr": "Pistolet-mitrailleur", "en": "Submachine gun", "k": "smg", "range": 2800, "dmg": 22, "pen": 6, "reload": 6, "acc": 10, "supp": 6, "mag": 24, "magreload": 70},
    {"id": "frag_grenade", "cat": "explosive", "fr": "Grenade à fragmentation", "en": "Frag grenade", "k": "grenade", "range": 3200, "min": 500, "dmg": 125, "pen": 75, "reload": 240, "acc": 60, "supp": 35, "splash": 350, "arc": True},
    {"id": "at_grenade", "cat": "explosive", "fr": "Grenade antichar", "en": "Anti-tank grenade", "k": "grenade", "range": 2400, "min": 400, "dmg": 180, "pen": 120, "reload": 280, "acc": 62, "supp": 30, "splash": 220, "arc": True},
    {"id": "dynamite", "cat": "explosive", "fr": "Bâton de dynamite", "en": "Dynamite stick", "k": "grenade", "range": 2200, "min": 450, "dmg": 210, "pen": 95, "reload": 300, "acc": 55, "supp": 45, "splash": 420, "arc": True},
    {"id": "lmg_std", "cat": "heavy", "fr": "Fusil-mitrailleur", "en": "Light machine gun", "k": "lmg", "range": 5600, "dmg": 24, "pen": 14, "reload": 5, "acc": 5, "supp": 18, "mag": 40, "magreload": 100},
    {"id": "flamer_std", "cat": "heavy", "fr": "Lance-flammes", "en": "Flamethrower", "k": "flame", "range": 1700, "dmg": 16, "pen": 40, "reload": 5, "acc": 75, "supp": 24, "mag": 35, "magreload": 90},
]
WEAPON_IDS = {w["id"] for w in WEAPONS}

BUILTIN_MAGIC = [
    # Feu (9)
    ("fireball", "fire", "Boule de feu", "Fireball", "blast", 220, 6500, 420, 190),
    ("meteor_rain", "fire", "Pluie de météores", "Meteor Rain", "quake", 420, 8500, 620, 280),
    ("flame_nova", "fire", "Nova de flammes", "Flame Nova", "blast", 240, 1800, 550, 210),
    ("fire_wall", "fire", "Mur de feu", "Wall of Fire", "smoke", 260, 5000, 500, 140),
    ("dragon_breath", "fire", "Souffle du dragon", "Dragon Breath", "blast", 200, 3500, 380, 230),
    ("phoenix_ash", "fire", "Cendres du phénix", "Phoenix Ash", "heal", 300, 2500, 700, 170),
    ("ember_volley", "fire", "Salve de braises", "Ember Volley", "chain", 220, 6000, 500, 135),
    ("magma_surge", "fire", "Éruption de magma", "Magma Surge", "quake", 340, 6000, 480, 240),
    ("solar_flare", "fire", "Éruption solaire", "Solar Flare", "fear", 260, 6500, 600, 45),
    # Glace (9)
    ("frost_bolt", "ice", "Éclat de givre", "Frost Bolt", "frost", 180, 6500, 380, 145),
    ("blizzard", "ice", "Blizzard", "Blizzard", "frost", 320, 7500, 680, 175),
    ("ice_wall", "ice", "Mur de glace", "Ice Wall", "barricade", 280, 2500, 450, 160),
    ("glacial_armor", "ice", "Armure glaciale", "Glacial Armour", "shield", 260, 2000, 600, 200),
    ("cryo_nova", "ice", "Nova cryogénique", "Cryo Nova", "frost", 240, 2200, 550, 165),
    ("tidal_wave", "ice", "Raz-de-marée", "Tidal Wave", "blast", 280, 5500, 520, 160),
    ("arctic_mist", "ice", "Brume arctique", "Arctic Mist", "smoke", 220, 5500, 650, 100),
    ("hailstorm", "ice", "Grêle d'acier", "Hailstorm", "chain", 240, 7000, 550, 120),
    ("deep_freeze", "ice", "Gel absolu", "Deep Freeze", "frost", 300, 6000, 420, 210),
    # Foudre (9)
    ("chain_lightning", "storm", "Éclair en chaîne", "Chain Lightning", "chain", 200, 6800, 650, 155),
    ("thunderstorm", "storm", "Tempête de foudre", "Thunderstorm", "blast", 340, 8000, 560, 250),
    ("tailwind", "storm", "Vent arrière", "Tailwind", "haste", 240, 2500, 800, 220),
    ("gale_push", "storm", "Bourrasque", "Gale Push", "frost", 200, 5500, 500, 130),
    ("blink_step", "storm", "Pas de l'éclair", "Blink Step", "blink", 220, 4000, 200, 100),
    ("emp_pulse", "storm", "Impulsion magnétique", "Magnetic Pulse", "blast", 280, 5500, 460, 220),
    ("sky_lance", "storm", "Lance céleste", "Sky Lance", "chain", 240, 9000, 400, 195),
    ("cyclone", "storm", "Cyclone", "Cyclone", "fear", 280, 6000, 580, 50),
    ("static_cloak", "storm", "Voile statique", "Static Cloak", "shield", 240, 2000, 550, 180),
    # Terre (9)
    ("earthquake", "earth", "Séisme", "Earthquake", "quake", 360, 7000, 600, 260),
    ("stone_skin", "earth", "Peau de pierre", "Stone Skin", "shield", 240, 1500, 500, 240),
    ("iron_fortress", "earth", "Forteresse d'acier", "Iron Fortress", "barricade", 300, 2000, 500, 220),
    ("shrapnel_burst", "earth", "Éclat de mitraille", "Shrapnel Burst", "blast", 210, 5000, 420, 195),
    ("gravity_crush", "earth", "Gravité écrasante", "Gravity Crush", "frost", 250, 6000, 480, 185),
    ("transmute_gold", "earth", "Transmutation", "Transmutation", "transmute", 400, 1000, 200, 120),
    ("titan_stomp", "earth", "Piétinement du titan", "Titan Stomp", "quake", 280, 2500, 480, 230),
    ("steel_thorns", "earth", "Épines d'acier", "Steel Thorns", "shield", 260, 2000, 500, 210),
    ("dust_veil", "earth", "Nuage de poussière", "Dust Veil", "smoke", 200, 5000, 600, 90),
    # Lumière (9)
    ("mass_heal", "light", "Soin de masse", "Mass Heal", "heal", 240, 3500, 850, 180),
    ("divine_aegis", "light", "Égide sacrée", "Divine Aegis", "shield", 280, 3000, 750, 250),
    ("battle_hymn", "light", "Hymne de bravoure", "Battle Hymn", "haste", 240, 3000, 900, 240),
    ("sunbeam", "light", "Rayon solaire", "Sunbeam", "blast", 260, 8500, 360, 220),
    ("purify", "light", "Purification", "Purify", "heal", 200, 3000, 950, 130),
    ("radiant_surge", "light", "Vague radieuse", "Radiant Surge", "heal", 280, 3000, 700, 210),
    ("heroic_leap", "light", "Saut héroïque", "Heroic Leap", "blink", 240, 4500, 250, 140),
    ("sanctuary", "light", "Sanctuaire", "Sanctuary", "barricade", 320, 2000, 600, 200),
    ("blessing_supply", "light", "Corne d'abondance", "Cornucopia", "transmute", 360, 1000, 200, 150),
    # Ombre (9)
    ("shadow_cloak", "shadow", "Cape d'ombre", "Shadow Cloak", "stealth", 260, 1500, 400, 240),
    ("life_drain", "shadow", "Drain de vie", "Life Drain", "drain", 200, 5000, 450, 165),
    ("terror_wave", "shadow", "Onde de terreur", "Terror Wave", "fear", 260, 6000, 650, 65),
    ("arcane_bomb", "shadow", "Bombe arcanique", "Arcane Bomb", "blast", 280, 7500, 480, 240),
    ("shadow_step", "shadow", "Pas de l'ombre", "Shadow Step", "blink", 220, 5000, 200, 110),
    ("vampiric_aura", "shadow", "Soif vampirique", "Vampiric Aura", "drain", 240, 5500, 550, 195),
    ("toxic_cloud", "shadow", "Nuage toxique", "Toxic Cloud", "smoke", 240, 5500, 600, 150),
    ("time_warp", "shadow", "Distorsion temporelle", "Time Warp", "haste", 280, 3000, 800, 280),
    ("eclipse", "shadow", "Éclipse", "Eclipse", "fear", 320, 7500, 750, 80),
]


def magic_dict(row: tuple) -> dict[str, Any]:
    i, s, fr, en, eff, cd, rng, rad, pw = row
    return {"id": i, "school": s, "fr": fr, "en": en, "effect": eff, "cooldown": cd, "range": rng, "radius": rad, "power": pw}


class UnitStore:
    def __init__(self, units_dir: Path):
        self.dir = units_dir
        self.dir.mkdir(parents=True, exist_ok=True)
        self.custom_powers_file = self.dir / "_magic_powers.json"
        self.magic_unlocked = False

    def check_secret(self, code: str) -> bool:
        if code.strip().upper() == SECRET_CODE:
            self.magic_unlocked = True
            return True
        return False

    def all_powers(self) -> list[dict[str, Any]]:
        out = {p["id"]: p for p in (magic_dict(r) for r in BUILTIN_MAGIC)}
        if self.custom_powers_file.exists():
            try:
                for p in json.loads(self.custom_powers_file.read_text("utf-8")):
                    if isinstance(p, dict) and p.get("id"):
                        out[p["id"]] = p
            except Exception:
                pass
        return list(out.values())

    def save_custom_power(self, p: dict[str, Any]) -> dict[str, Any]:
        pid = str(p.get("id", "")).strip().lower()
        if not VALID_ID_RE.match(pid):
            raise ValueError("id de pouvoir invalide (a-z, 0-9, _, -)")
        eff = p.get("effect", "blast")
        if eff not in EFFECTS:
            raise ValueError(f"effect invalide, attendu parmi {EFFECTS}")
        sch = p.get("school", "fire")
        if sch not in SCHOOLS:
            raise ValueError(f"school invalide, attendu parmi {SCHOOLS}")
        entry = {
            "id": pid, "school": sch, "fr": str(p.get("fr", pid)), "en": str(p.get("en", pid)),
            "effect": eff,
            "cooldown": max(40, min(1200, int(p.get("cooldown", 240)))),
            "range": max(500, min(12000, int(p.get("range", 5000)))),
            "radius": max(150, min(1200, int(p.get("radius", 450)))),
            "power": max(10, min(1000, int(p.get("power", 180)))),
        }
        cur = []
        if self.custom_powers_file.exists():
            try:
                cur = [x for x in json.loads(self.custom_powers_file.read_text("utf-8")) if x.get("id") != pid]
            except Exception:
                cur = []
        cur.append(entry)
        self.custom_powers_file.write_text(json.dumps(cur, indent=2, ensure_ascii=False), "utf-8")
        return entry

    def validate(self, u: dict[str, Any]) -> list[str]:
        errs: list[str] = []
        uid = str(u.get("id", ""))
        if not VALID_ID_RE.match(uid):
            errs.append("id invalide (minuscules, chiffres, _ ou -, 1-48 caractères)")
        ap = u.get("appearance") or {}
        if ap.get("costume", "rifle") not in COSTUME_IDS:
            errs.append(f"appearance.costume inconnu : {ap.get('costume')}")
        if ap.get("helmet", "adrian") not in HELMETS:
            errs.append(f"appearance.helmet doit être parmi {HELMETS}")
        tint = ap.get("tint", "")
        if tint and not re.match(r"^#?[0-9a-fA-F]{6}$", str(tint)):
            errs.append("appearance.tint doit être un code hexadécimal #RRGGBB ou vide")
        if u.get("at", "barracks") not in BUILDINGS:
            errs.append(f"at doit être parmi {BUILDINGS}")
        w1 = u.get("weapon1")
        if isinstance(w1, str) and w1 not in WEAPON_IDS:
            errs.append(f"weapon1 inconnu : {w1}")
        w2 = u.get("weapon2")
        if isinstance(w2, str) and w2 not in ("", "none") and w2 not in WEAPON_IDS:
            errs.append(f"weapon2 inconnu : {w2}")
        mg = u.get("magic")
        if mg is not None:
            if not isinstance(mg, dict) or not mg.get("id"):
                errs.append("magic doit être null ou un objet {id, cooldown?, power?}")
            else:
                known = {p["id"] for p in self.all_powers()}
                if mg["id"] not in known:
                    errs.append(f"magic.id inconnu : {mg['id']}")
        return errs

    def normalize(self, u: dict[str, Any]) -> dict[str, Any]:
        uid = str(u["id"]).strip().lower()
        ap = u.get("appearance") or {}
        st = u.get("stats") or {}
        nm = u.get("name") or {}
        ds = u.get("description") or {}
        cost = u.get("cost") or [100, 0]
        return {
            "format": FORMAT_VERSION,
            "id": uid,
            "name": {"fr": nm.get("fr") or uid, "en": nm.get("en") or uid},
            "description": {"fr": ds.get("fr", ""), "en": ds.get("en", "")},
            "at": u.get("at", "barracks"),
            "squad": max(1, min(12, int(u.get("squad", 6)))),
            "cost": [max(10, min(2000, int(cost[0]))), max(0, min(1000, int(cost[1])))],
            "time": max(40, min(1200, int(u.get("time", 180)))),
            "appearance": {
                "costume": ap.get("costume", "rifle"),
                "helmet": ap.get("helmet", "adrian"),
                "tint": ap.get("tint", ""),
                "scale": round(max(0.75, min(1.4, float(ap.get("scale", 1.0)))), 2),
            },
            "stats": {
                "hp": max(40, min(5000, int(st.get("hp", 220)))),
                "armor": max(0, min(120, int(st.get("armor", 0)))),
                "speed": max(100, min(1200, int(st.get("speed", 290)))),
                "sight": max(25, min(140, int(st.get("sight", 55)))),
                "aura": max(0, min(4000, int(st.get("aura", 0)))),
                "heal": max(0, min(30, int(st.get("heal", 0)))),
                "mines": max(0, min(12, int(st.get("mines", 0)))),
                "smoke": max(0, min(6, int(st.get("smoke", 0)))),
                "aa": max(0, min(60, int(st.get("aa", 0)))),
                "aa_range": max(0, min(12000, int(st.get("aa_range", 0)))),
            },
            "weapon1": u.get("weapon1") or "rifle_std",
            "weapon2": None if u.get("weapon2") in (None, "", "none") else u.get("weapon2"),
            "magic": u.get("magic"),
        }

    def list_units(self) -> list[dict[str, Any]]:
        out = []
        for p in sorted(self.dir.glob("*.json")):
            if p.name.startswith("_"):
                continue
            try:
                out.append(json.loads(p.read_text("utf-8")))
            except Exception:
                pass
        return out

    def get_unit(self, uid: str) -> dict[str, Any] | None:
        p = self.dir / f"{uid}.json"
        return json.loads(p.read_text("utf-8")) if p.exists() else None

    def save_unit(self, u: dict[str, Any]) -> dict[str, Any]:
        norm = self.normalize(u)
        errs = self.validate(norm)
        if errs:
            raise ValueError("; ".join(errs))
        (self.dir / f"{norm['id']}.json").write_text(json.dumps(norm, indent=2, ensure_ascii=False) + "\n", "utf-8")
        return norm

    def delete_unit(self, uid: str) -> bool:
        p = self.dir / f"{uid}.json"
        if p.exists():
            p.unlink()
            return True
        return False

    def export_to(self, dest_dir: Path, uid: str | None = None) -> list[str]:
        dest_dir.mkdir(parents=True, exist_ok=True)
        files = [self.dir / f"{uid}.json"] if uid else [p for p in sorted(self.dir.glob("*.json")) if not p.name.startswith("_")]
        copied = []
        for f in files:
            if f.exists():
                shutil.copy2(f, dest_dir / f.name)
                copied.append(str(dest_dir / f.name))
        return copied


# ---------------------------------------------------------------- MCP Server (JSON-RPC 2.0 over stdio)
MCP_TOOLS = [
    {"name": "get_format_spec", "description": "Retourne le format ouvert escarmouche-unit-v1, la liste des costumes, des armes et des règles.", "inputSchema": {"type": "object", "properties": {}}},
    {"name": "list_units", "description": "Liste toutes les unités personnalisées présentes dans le dossier units/.", "inputSchema": {"type": "object", "properties": {}}},
    {"name": "get_unit", "description": "Lit la définition JSON complète d'une unité par son id.", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}},
    {"name": "create_unit", "description": "Crée et valide une nouvelle unité personnalisée (format escarmouche-unit-v1).", "inputSchema": {"type": "object", "properties": {"unit": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["unit"]}},
    {"name": "update_unit", "description": "Modifie une unité existante (fusion partielle ou complète).", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}, "patch": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["id", "patch"]}},
    {"name": "delete_unit", "description": "Supprime une unité personnalisée par son id.", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}},
    {"name": "validate_unit", "description": "Valide un objet JSON d'unité sans l'enregistrer.", "inputSchema": {"type": "object", "properties": {"unit": {"type": "object"}}, "required": ["unit"]}},
    {"name": "unlock_magic", "description": "Déverrouille l'accès aux 54+ pouvoirs magiques avec le code secret.", "inputSchema": {"type": "object", "properties": {"secret_code": {"type": "string"}}, "required": ["secret_code"]}},
    {"name": "list_magic_powers", "description": "Liste les pouvoirs magiques disponibles (nécessite le code secret).", "inputSchema": {"type": "object", "properties": {"school": {"type": "string"}, "secret_code": {"type": "string"}}}},
    {"name": "create_magic_power", "description": "Crée ou modifie un pouvoir magique personnalisé (nécessite le code secret).", "inputSchema": {"type": "object", "properties": {"power": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["power"]}},
    {"name": "export_to_game", "description": "Exporte une ou toutes les unités vers le sous-répertoire units/ du jeu.", "inputSchema": {"type": "object", "properties": {"game_units_dir": {"type": "string"}, "id": {"type": "string"}}, "required": ["game_units_dir"]}},
]


def _need_magic(store: UnitStore, args: dict[str, Any]) -> None:
    if args.get("secret_code"):
        store.check_secret(str(args["secret_code"]))
    if not store.magic_unlocked:
        raise PermissionError("Accès aux pouvoirs magiques verrouillé : appelez unlock_magic ou fournissez secret_code.")


def mcp_call(store: UnitStore, name: str, args: dict[str, Any]) -> Any:
    if name == "get_format_spec":
        return {"format": FORMAT_VERSION, "costumes": COSTUMES, "helmets": HELMETS, "buildings": BUILDINGS, "weapons": WEAPONS, "magic_unlocked": store.magic_unlocked}
    if name == "list_units":
        return store.list_units()
    if name == "get_unit":
        u = store.get_unit(str(args["id"]))
        if not u:
            raise ValueError(f"Unité introuvable : {args['id']}")
        return u
    if name == "validate_unit":
        errs = store.validate(args["unit"])
        return {"valid": not errs, "errors": errs}
    if name == "create_unit":
        u = dict(args["unit"])
        if u.get("magic"):
            _need_magic(store, args)
        return store.save_unit(u)
    if name == "update_unit":
        cur = store.get_unit(str(args["id"]))
        if not cur:
            raise ValueError(f"Unité introuvable : {args['id']}")
        patch = dict(args["patch"])
        if patch.get("magic"):
            _need_magic(store, args)
        for k, v in patch.items():
            if isinstance(v, dict) and isinstance(cur.get(k), dict):
                cur[k].update(v)
            else:
                cur[k] = v
        return store.save_unit(cur)
    if name == "delete_unit":
        return {"deleted": store.delete_unit(str(args["id"]))}
    if name == "unlock_magic":
        ok = store.check_secret(str(args.get("secret_code", "")))
        return {"unlocked": ok, "powers_count": len(store.all_powers()) if ok else 0}
    if name == "list_magic_powers":
        _need_magic(store, args)
        sch = args.get("school")
        ps = store.all_powers()
        return [p for p in ps if not sch or sch == "all" or p["school"] == sch]
    if name == "create_magic_power":
        _need_magic(store, args)
        return store.save_custom_power(args["power"])
    if name == "export_to_game":
        copied = store.export_to(Path(args["game_units_dir"]), args.get("id"))
        return {"exported": copied, "count": len(copied)}
    raise ValueError(f"Outil MCP inconnu : {name}")


def run_mcp(store: UnitStore) -> None:
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except Exception:
            continue
        rid = req.get("id")
        method = req.get("method", "")
        params = req.get("params") or {}
        if method == "notifications/initialized":
            continue
        try:
            if method == "initialize":
                res = {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "escarmouche-unit-editor", "version": "1.0.0"},
                }
            elif method == "tools/list":
                res = {"tools": MCP_TOOLS}
            elif method == "tools/call":
                data = mcp_call(store, params["name"], params.get("arguments") or {})
                res = {"content": [{"type": "text", "text": json.dumps(data, ensure_ascii=False, indent=2)}]}
            else:
                raise ValueError(f"Méthode non gérée : {method}")
            out = {"jsonrpc": "2.0", "id": rid, "result": res}
        except Exception as e:
            out = {"jsonrpc": "2.0", "id": rid, "error": {"code": -32000, "message": str(e)}}
        if rid is not None:
            sys.stdout.write(json.dumps(out, ensure_ascii=False) + "\n")
            sys.stdout.flush()


# ---------------------------------------------------------------- Web UI locale
WEB_HTML = """<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><title>Escarmouche — Éditeur d'unités</title>
<style>
body{margin:0;font-family:system-ui,sans-serif;background:#161512;color:#efe3c8;display:flex;height:100vh}
aside{width:250px;background:#1e1c17;border-right:1px solid #3c3426;padding:14px;display:flex;flex-direction:column;gap:8px;overflow:auto}
main{flex:1;padding:18px 24px;overflow:auto}
h1,h2{color:#e0a94a;margin:4px 0 10px}
button{background:#2d281f;color:#efe3c8;border:1px solid #6b5839;border-radius:6px;padding:7px 11px;cursor:pointer}
button:hover{background:#3d3527}
button.primary{background:#6d4f1d;border-color:#e0a94a}
input,select,textarea{background:#24211b;color:#efe3c8;border:1px solid #4d4230;border-radius:5px;padding:6px;width:100%;box-sizing:border-box}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:10px}
label{display:flex;flex-direction:column;gap:4px;font-size:13px;color:#c9bba0}
.card{background:#1e1c17;border:1px solid #3c3426;border-radius:8px;padding:12px;margin-bottom:12px}
.magic{border-color:#8b5cf6;background:#1d1726}
.msg{padding:8px;border-radius:6px;background:#233022;color:#9fe08a;margin-top:8px;display:none}
</style></head><body>
<aside>
  <h2>Unités</h2>
  <button class="primary" onclick="newUnit()">+ Nouvelle unité</button>
  <div id="ulist" style="display:flex;flex-direction:column;gap:5px"></div>
</aside>
<main>
  <h1>Escarmouche — Éditeur d'unités (escarmouche-unit-v1)</h1>
  <div class="card"><div class="grid">
    <label>ID<input id="id"></label>
    <label>Nom (FR)<input id="name_fr"></label>
    <label>Nom (EN)<input id="name_en"></label>
    <label>Description (FR)<input id="desc_fr"></label>
    <label>Description (EN)<input id="desc_en"></label>
    <label>Bâtiment<select id="at"></select></label>
  </div></div>
  <div class="card"><h2>Apparence</h2><div class="grid">
    <label>Costume<select id="costume"></select></label>
    <label>Casque<select id="helmet"><option value="adrian">Adrian (Bleu)</option><option value="stahlhelm">Stahlhelm (Rouge)</option></select></label>
    <label>Teinte (#RRGGBB, vide=défaut)<input id="tint" placeholder="#5a7a4c"></label>
    <label>Taille (0.75–1.4)<input id="scale" type="number" step="0.05" value="1.0"></label>
  </div></div>
  <div class="card"><h2>Armes (définissent les dégâts)</h2><div class="grid">
    <label>Arme 1<select id="weapon1"></select></label>
    <label>Arme 2<select id="weapon2"></select></label>
  </div></div>
  <div class="card"><h2>Caractéristiques</h2><div class="grid">
    <label>Effectif escouade<input id="squad" type="number" value="6"></label>
    <label>Points de vie<input id="hp" type="number" value="240"></label>
    <label>Armure<input id="armor" type="number" value="4"></label>
    <label>Vitesse (cm/s)<input id="speed" type="number" value="300"></label>
    <label>Vue (m)<input id="sight" type="number" value="58"></label>
    <label>Aura officier (cm)<input id="aura" type="number" value="0"></label>
    <label>Soin / réparation<input id="heal" type="number" value="0"></label>
    <label>Mines<input id="mines" type="number" value="0"></label>
    <label>Fumigènes<input id="smoke" type="number" value="0"></label>
    <label>Coût vivres<input id="cost_s" type="number" value="100"></label>
    <label>Coût carburant<input id="cost_f" type="number" value="0"></label>
  </div></div>
  <div class="card magic"><h2>Arcanes (code secret)</h2>
    <div class="grid">
      <label>Code secret<input id="secret" placeholder="Entrer le code secret…" oninput="tryUnlock()"></label>
      <label id="mwrap" style="display:none">Pouvoir magique<select id="magic_id"></select></label>
    </div>
  </div>
  <div style="display:flex;gap:10px;align-items:center">
    <button class="primary" onclick="saveUnit()">Enregistrer JSON</button>
    <button onclick="delUnit()">Supprimer</button>
  </div>
  <div id="msg" class="msg"></div>
</main>
<script>
let CAT={}, POWERS=[];
const $=id=>document.getElementById(id);
async function init(){
  CAT=await (await fetch('/api/catalog')).json();
  CAT.buildings.forEach(b=>$('at').add(new Option(b,b)));
  CAT.costumes.forEach(c=>$('costume').add(new Option(`${c.fr} (${c.id})`,c.id)));
  $('weapon2').add(new Option('Aucune',''));
  CAT.weapons.forEach(w=>{
    const l=`[${w.cat}] ${w.fr} (${w.dmg} dmg, ${w.range/100} m)`;
    $('weapon1').add(new Option(l,w.id)); $('weapon2').add(new Option(l,w.id));
  });
  await loadList(); newUnit();
}
async function loadList(){
  const list=await (await fetch('/api/units')).json();
  const el=$('ulist'); el.innerHTML='';
  list.forEach(u=>{const b=document.createElement('button'); b.textContent=u.name?.fr||u.id; b.onclick=()=>fill(u); el.appendChild(b);});
}
function newUnit(){
  fill({id:'custom_'+Math.floor(Date.now()/1000)%10000,name:{fr:'Nouveau soldat',en:'New Trooper'},description:{fr:'',en:''},at:'barracks',squad:6,cost:[100,0],appearance:{costume:'rifle',helmet:'adrian',tint:'',scale:1.0},stats:{hp:240,armor:4,speed:300,sight:58,aura:0,heal:0,mines:0,smoke:0},weapon1:'rifle_std',weapon2:'',magic:null});
}
function fill(u){
  $('id').value=u.id||''; $('name_fr').value=u.name?.fr||''; $('name_en').value=u.name?.en||'';
  $('desc_fr').value=u.description?.fr||''; $('desc_en').value=u.description?.en||''; $('at').value=u.at||'barracks';
  $('costume').value=u.appearance?.costume||'rifle'; $('helmet').value=u.appearance?.helmet||'adrian';
  $('tint').value=u.appearance?.tint||''; $('scale').value=u.appearance?.scale||1.0;
  $('weapon1').value=typeof u.weapon1==='string'?u.weapon1:'rifle_std';
  $('weapon2').value=typeof u.weapon2==='string'?u.weapon2:'';
  $('squad').value=u.squad||6; $('hp').value=u.stats?.hp||240; $('armor').value=u.stats?.armor||0;
  $('speed').value=u.stats?.speed||290; $('sight').value=u.stats?.sight||55; $('aura').value=u.stats?.aura||0;
  $('heal').value=u.stats?.heal||0; $('mines').value=u.stats?.mines||0; $('smoke').value=u.stats?.smoke||0;
  $('cost_s').value=(u.cost||[100,0])[0]; $('cost_f').value=(u.cost||[100,0])[1];
  if(u.magic?.id && POWERS.length) $('magic_id').value=u.magic.id;
}
async function tryUnlock(){
  const r=await (await fetch('/api/unlock',{method:'POST',body:JSON.stringify({secret_code:$('secret').value})})).json();
  if(r.unlocked){
    POWERS=r.powers; $('mwrap').style.display='flex'; $('magic_id').innerHTML='';
    $('magic_id').add(new Option('Aucun',''));
    POWERS.forEach(p=>$('magic_id').add(new Option(`[${p.school}] ${p.fr}`,p.id)));
    show('Arcanes débloquées ('+POWERS.length+' pouvoirs) !');
  }
}
async function saveUnit(){
  const mid=$('magic_id').value;
  const body={id:$('id').value,name:{fr:$('name_fr').value,en:$('name_en').value},description:{fr:$('desc_fr').value,en:$('desc_en').value},at:$('at').value,squad:+$('squad').value,cost:[+$('cost_s').value,+$('cost_f').value],appearance:{costume:$('costume').value,helmet:$('helmet').value,tint:$('tint').value,scale:+$('scale').value},stats:{hp:+$('hp').value,armor:+$('armor').value,speed:+$('speed').value,sight:+$('sight').value,aura:+$('aura').value,heal:+$('heal').value,mines:+$('mines').value,smoke:+$('smoke').value},weapon1:$('weapon1').value,weapon2:$('weapon2').value||null,magic:mid?{id:mid}:null};
  const r=await (await fetch('/api/units',{method:'POST',body:JSON.stringify(body)})).json();
  if(r.error) show('Erreur : '+r.error); else { show('Enregistré : '+r.id+'.json'); await loadList(); }
}
async function delUnit(){
  await fetch('/api/units?id='+encodeURIComponent($('id').value),{method:'DELETE'});
  show('Supprimé'); await loadList(); newUnit();
}
function show(t){const m=$('msg'); m.textContent=t; m.style.display='block';}
init();
</script></body></html>"""


def run_web(store: UnitStore, port: int) -> None:
    class Handler(http.server.BaseHTTPRequestHandler):
        def _send(self, code: int, body: bytes, ctype: str = "application/json; charset=utf-8") -> None:
            self.send_response(code)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, fmt: str, *args: Any) -> None:
            pass

        def do_GET(self) -> None:
            u = urllib.parse.urlparse(self.path)
            if u.path == "/":
                return self._send(200, WEB_HTML.encode("utf-8"), "text/html; charset=utf-8")
            if u.path == "/api/catalog":
                return self._send(200, json.dumps({"costumes": COSTUMES, "weapons": WEAPONS, "buildings": BUILDINGS}).encode("utf-8"))
            if u.path == "/api/units":
                return self._send(200, json.dumps(store.list_units(), ensure_ascii=False).encode("utf-8"))
            self._send(404, b'{"error":"not found"}')

        def do_POST(self) -> None:
            raw = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            data = json.loads(raw.decode("utf-8") or "{}")
            u = urllib.parse.urlparse(self.path)
            try:
                if u.path == "/api/unlock":
                    ok = store.check_secret(str(data.get("secret_code", "")))
                    return self._send(200, json.dumps({"unlocked": ok, "powers": store.all_powers() if ok else []}).encode("utf-8"))
                if u.path == "/api/units":
                    saved = store.save_unit(data)
                    return self._send(200, json.dumps(saved, ensure_ascii=False).encode("utf-8"))
                self._send(404, b'{"error":"not found"}')
            except Exception as e:
                self._send(400, json.dumps({"error": str(e)}).encode("utf-8"))

        def do_DELETE(self) -> None:
            q = urllib.parse.parse_qs(urllib.parse.urlparse(self.path).query)
            uid = (q.get("id") or [""])[0]
            self._send(200, json.dumps({"deleted": store.delete_unit(uid)}).encode("utf-8"))

    srv = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"Éditeur d'unités Escarmouche : http://127.0.0.1:{port} (dossier : {store.dir})", flush=True)
    srv.serve_forever()


def main() -> None:
    ap = argparse.ArgumentParser(description="Escarmouche — Éditeur d'unités externe & Serveur MCP")
    ap.add_argument("--units-dir", default="units", help="Dossier de travail des fichiers d'unités JSON (défaut : ./units)")
    ap.add_argument("--mcp", action="store_true", help="Lance le serveur MCP (JSON-RPC 2.0 sur stdio)")
    ap.add_argument("--web", action="store_true", help="Lance l'interface web locale")
    ap.add_argument("--port", type=int, default=8765, help="Port HTTP pour --web (défaut : 8765)")
    sub = ap.add_subparsers(dest="cmd")
    sub.add_parser("list")
    p_val = sub.add_parser("validate"); p_val.add_argument("file")
    p_exp = sub.add_parser("export"); p_exp.add_argument("dest"); p_exp.add_argument("--id", default=None)
    args = ap.parse_args()

    store = UnitStore(Path(args.units_dir))
    if args.mcp:
        run_mcp(store)
    elif args.cmd == "list":
        print(json.dumps(store.list_units(), indent=2, ensure_ascii=False))
    elif args.cmd == "validate":
        data = json.loads(Path(args.file).read_text("utf-8"))
        errs = store.validate(data)
        print(json.dumps({"valid": not errs, "errors": errs}, ensure_ascii=False))
        sys.exit(0 if not errs else 1)
    elif args.cmd == "export":
        print(json.dumps(store.export_to(Path(args.dest), args.id), ensure_ascii=False))
    else:
        run_web(store, args.port)


if __name__ == "__main__":
    main()
