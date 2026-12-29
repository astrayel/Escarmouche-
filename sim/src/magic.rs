//! Catalogue des 54 pouvoirs magiques (débloqués par le code secret) et préréglages d'armes pour les unités personnalisées.
use serde::Serialize;

/// Code secret partagé entre l'éditeur en jeu et l'éditeur externe / serveur MCP.
pub const SECRET_CODE: &str = "ARCANA1914";

/// Famille d'effet exécutée par la simulation déterministe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Blast,      // explosion / dégâts de zone
    Chain,      // chaîne d'éclairs multi-cibles
    Frost,      // ralentissement + dégâts + suppression
    Heal,       // soin allié + moral
    Shield,     // bouclier absorbant les dégâts
    Haste,      // accélération + cadence de tir
    Stealth,    // camouflage temporaire
    Blink,      // téléportation tactique vers la cible / position
    Fear,       // chute de moral / déroute ennemie
    Drain,      // vol de vie sur les ennemis proches
    Smoke,      // écran de fumée / brume arcanique
    Transmute,  // gain de ravitaillement / carburant
    Quake,      // onde sismique + cratère + dégâts bâtiments
    Barricade,  // fortifie / répare la position
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct MagicDef {
    pub id: &'static str,
    pub school: &'static str,
    pub fr: &'static str,
    pub en: &'static str,
    pub desc_fr: &'static str,
    pub desc_en: &'static str,
    pub effect: Effect,
    pub cooldown: u16, // en tics (20 tics = 1 s)
    pub range: i32,    // en cm
    pub radius: i32,   // en cm
    pub power: i32,    // intensité de base
}

pub const MAGIC_POWERS: &[MagicDef] = &[
    // --- FEU (9) ---
    MagicDef { id: "fireball", school: "fire", fr: "Boule de feu", en: "Fireball", desc_fr: "Explose sur la cible et embrase la zone.", desc_en: "Explodes on target and ignites the area.", effect: Effect::Blast, cooldown: 220, range: 6500, radius: 420, power: 190 },
    MagicDef { id: "meteor_rain", school: "fire", fr: "Pluie de météores", en: "Meteor Rain", desc_fr: "Frappe lourde venue du ciel détruisant blindés et murs.", desc_en: "Heavy strike from the sky crushing armour and walls.", effect: Effect::Quake, cooldown: 420, range: 8500, radius: 620, power: 280 },
    MagicDef { id: "flame_nova", school: "fire", fr: "Nova de flammes", en: "Flame Nova", desc_fr: "Onde incendiaire autour du lanceur.", desc_en: "Incendiary shockwave around the caster.", effect: Effect::Blast, cooldown: 240, range: 1800, radius: 550, power: 210 },
    MagicDef { id: "fire_wall", school: "fire", fr: "Mur de feu", en: "Wall of Fire", desc_fr: "Rideau de flammes et de fumée brûlante.", desc_en: "Curtain of flames and scorching smoke.", effect: Effect::Smoke, cooldown: 260, range: 5000, radius: 500, power: 140 },
    MagicDef { id: "dragon_breath", school: "fire", fr: "Souffle du dragon", en: "Dragon Breath", desc_fr: "Cône ardent perforant les abris.", desc_en: "Fiery cone piercing cover.", effect: Effect::Blast, cooldown: 200, range: 3500, radius: 380, power: 230 },
    MagicDef { id: "phoenix_ash", school: "fire", fr: "Cendres du phénix", en: "Phoenix Ash", desc_fr: "Régénère les alliés proches dans un halo ardent.", desc_en: "Restores nearby allies in a blazing halo.", effect: Effect::Heal, cooldown: 300, range: 2500, radius: 700, power: 170 },
    MagicDef { id: "ember_volley", school: "fire", fr: "Salve de braises", en: "Ember Volley", desc_fr: "Rebondit d'ennemi en ennemi en brûlant.", desc_en: "Bounces between enemies with burning sparks.", effect: Effect::Chain, cooldown: 220, range: 6000, radius: 500, power: 135 },
    MagicDef { id: "magma_surge", school: "fire", fr: "Éruption de magma", en: "Magma Surge", desc_fr: "Fissure le sol sous les lignes ennemies.", desc_en: "Fissures the ground beneath enemy lines.", effect: Effect::Quake, cooldown: 340, range: 6000, radius: 480, power: 240 },
    MagicDef { id: "solar_flare", school: "fire", fr: "Éruption solaire", en: "Solar Flare", desc_fr: "Éblouit et brise le moral de l'adversaire.", desc_en: "Blinds and shatters enemy morale.", effect: Effect::Fear, cooldown: 260, range: 6500, radius: 600, power: 45 },

    // --- GLACE & EAU (9) ---
    MagicDef { id: "frost_bolt", school: "ice", fr: "Éclat de givre", en: "Frost Bolt", desc_fr: "Gèle et blesse un groupe ennemi.", desc_en: "Freezes and wounds an enemy group.", effect: Effect::Frost, cooldown: 180, range: 6500, radius: 380, power: 145 },
    MagicDef { id: "blizzard", school: "ice", fr: "Blizzard", en: "Blizzard", desc_fr: "Tempête glaciale qui cloue une large zone.", desc_en: "Freezing storm pinning a wide area.", effect: Effect::Frost, cooldown: 320, range: 7500, radius: 680, power: 175 },
    MagicDef { id: "ice_wall", school: "ice", fr: "Mur de glace", en: "Ice Wall", desc_fr: "Dresse un rempart gelé protecteur.", desc_en: "Raises a protective frozen rampart.", effect: Effect::Barricade, cooldown: 280, range: 2500, radius: 450, power: 160 },
    MagicDef { id: "glacial_armor", school: "ice", fr: "Armure glaciale", en: "Glacial Armour", desc_fr: "Enveloppe les alliés d'une carapace de glace.", desc_en: "Wraps allies in an icy shell.", effect: Effect::Shield, cooldown: 260, range: 2000, radius: 600, power: 200 },
    MagicDef { id: "cryo_nova", school: "ice", fr: "Nova cryogénique", en: "Cryo Nova", desc_fr: "Ondes de froid paralysant les assaillants.", desc_en: "Freezing wave halting nearby attackers.", effect: Effect::Frost, cooldown: 240, range: 2200, radius: 550, power: 165 },
    MagicDef { id: "tidal_wave", school: "ice", fr: "Raz-de-marée", en: "Tidal Wave", desc_fr: "Déferlante qui renverse et disperse l'infanterie.", desc_en: "Surging wave sweeping infantry aside.", effect: Effect::Blast, cooldown: 280, range: 5500, radius: 520, power: 160 },
    MagicDef { id: "arctic_mist", school: "ice", fr: "Brume arctique", en: "Arctic Mist", desc_fr: "Épais brouillard glacé coupant la ligne de vue.", desc_en: "Thick icy fog blocking line of sight.", effect: Effect::Smoke, cooldown: 220, range: 5500, radius: 650, power: 100 },
    MagicDef { id: "hailstorm", school: "ice", fr: "Grêle d'acier", en: "Hailstorm", desc_fr: "Averse perforante sur plusieurs cibles.", desc_en: "Piercing hail striking multiple targets.", effect: Effect::Chain, cooldown: 240, range: 7000, radius: 550, power: 120 },
    MagicDef { id: "deep_freeze", school: "ice", fr: "Gel absolu", en: "Deep Freeze", desc_fr: "Cloue net et terrasse les troupes ennemies.", desc_en: "Pins and freezes enemy troops solid.", effect: Effect::Frost, cooldown: 300, range: 6000, radius: 420, power: 210 },

    // --- FOUDRE & AIR (9) ---
    MagicDef { id: "chain_lightning", school: "storm", fr: "Éclair en chaîne", en: "Chain Lightning", desc_fr: "Foudre sautant sur jusqu'à 5 ennemis.", desc_en: "Lightning arcing across up to 5 enemies.", effect: Effect::Chain, cooldown: 200, range: 6800, radius: 650, power: 155 },
    MagicDef { id: "thunderstorm", school: "storm", fr: "Tempête de foudre", en: "Thunderstorm", desc_fr: "Décharge électrique massive du ciel.", desc_en: "Massive electrical strike from above.", effect: Effect::Blast, cooldown: 340, range: 8000, radius: 560, power: 250 },
    MagicDef { id: "tailwind", school: "storm", fr: "Vent arrière", en: "Tailwind", desc_fr: "Décuple la vitesse et la cadence des alliés.", desc_en: "Boosts ally movement and fire rate.", effect: Effect::Haste, cooldown: 240, range: 2500, radius: 800, power: 220 },
    MagicDef { id: "gale_push", school: "storm", fr: "Bourrasque", en: "Gale Push", desc_fr: "Souffle violent clouant les tireurs ennemis.", desc_en: "Violent gust pinning enemy shooters.", effect: Effect::Frost, cooldown: 200, range: 5500, radius: 500, power: 130 },
    MagicDef { id: "blink_step", school: "storm", fr: "Pas de l'éclair", en: "Blink Step", desc_fr: "Téléporte l'unité vers une position tactique.", desc_en: "Teleports the unit to a tactical position.", effect: Effect::Blink, cooldown: 220, range: 4000, radius: 200, power: 100 },
    MagicDef { id: "emp_pulse", school: "storm", fr: "Impulsion magnétique", en: "Magnetic Pulse", desc_fr: "Frappe durement blindés et moteurs.", desc_en: "Heavily disrupts armour and engines.", effect: Effect::Blast, cooldown: 280, range: 5500, radius: 460, power: 220 },
    MagicDef { id: "sky_lance", school: "storm", fr: "Lance céleste", en: "Sky Lance", desc_fr: "Éclair perforant à très longue portée.", desc_en: "Piercing bolt at very long range.", effect: Effect::Chain, cooldown: 240, range: 9000, radius: 400, power: 195 },
    MagicDef { id: "cyclone", school: "storm", fr: "Cyclone", en: "Cyclone", desc_fr: "Tourbillon semant la panique dans les rangs.", desc_en: "Whirlwind sowing panic in enemy ranks.", effect: Effect::Fear, cooldown: 280, range: 6000, radius: 580, power: 50 },
    MagicDef { id: "static_cloak", school: "storm", fr: "Voile statique", en: "Static Cloak", desc_fr: "Écran électrique absorbant les balles.", desc_en: "Electric barrier absorbing bullets.", effect: Effect::Shield, cooldown: 240, range: 2000, radius: 550, power: 180 },

    // --- TERRE & ACIER (9) ---
    MagicDef { id: "earthquake", school: "earth", fr: "Séisme", en: "Earthquake", desc_fr: "Secousse rasant murs et tranchées.", desc_en: "Tremor shattering walls and trenches.", effect: Effect::Quake, cooldown: 360, range: 7000, radius: 600, power: 260 },
    MagicDef { id: "stone_skin", school: "earth", fr: "Peau de pierre", en: "Stone Skin", desc_fr: "Confère un épais bouclier minéral.", desc_en: "Grants a thick mineral shield.", effect: Effect::Shield, cooldown: 240, range: 1500, radius: 500, power: 240 },
    MagicDef { id: "iron_fortress", school: "earth", fr: "Forteresse d'acier", en: "Iron Fortress", desc_fr: "Creuse et fortifie instantanément la position.", desc_en: "Instantly digs and fortifies the position.", effect: Effect::Barricade, cooldown: 300, range: 2000, radius: 500, power: 220 },
    MagicDef { id: "shrapnel_burst", school: "earth", fr: "Éclat de mitraille", en: "Shrapnel Burst", desc_fr: "Projette une gerbe d'acier perforante.", desc_en: "Unleashes a piercing steel burst.", effect: Effect::Blast, cooldown: 210, range: 5000, radius: 420, power: 195 },
    MagicDef { id: "gravity_crush", school: "earth", fr: "Gravité écrasante", en: "Gravity Crush", desc_fr: "Cloue les ennemis au sol par pesanteur.", desc_en: "Crushes and pins enemies to the ground.", effect: Effect::Frost, cooldown: 250, range: 6000, radius: 480, power: 185 },
    MagicDef { id: "transmute_gold", school: "earth", fr: "Transmutation", en: "Transmutation", desc_fr: "Génère vivres et carburant sur le champ de bataille.", desc_en: "Generates supply and fuel on the battlefield.", effect: Effect::Transmute, cooldown: 400, range: 1000, radius: 200, power: 120 },
    MagicDef { id: "titan_stomp", school: "earth", fr: "Piétinement du titan", en: "Titan Stomp", desc_fr: "Cratère et onde de choc dévastatrice.", desc_en: "Devastating crater and shockwave.", effect: Effect::Quake, cooldown: 280, range: 2500, radius: 480, power: 230 },
    MagicDef { id: "steel_thorns", school: "earth", fr: "Épines d'acier", en: "Steel Thorns", desc_fr: "Bouclier qui blesse les ennemis proches.", desc_en: "Shield that harms nearby enemies.", effect: Effect::Shield, cooldown: 260, range: 2000, radius: 500, power: 210 },
    MagicDef { id: "dust_veil", school: "earth", fr: "Nuage de poussière", en: "Dust Veil", desc_fr: "Soulève un écran de poussière couvrant l'avance.", desc_en: "Raises a dust cloud concealing the advance.", effect: Effect::Smoke, cooldown: 200, range: 5000, radius: 600, power: 90 },

    // --- VIE & LUMIÈRE (9) ---
    MagicDef { id: "mass_heal", school: "light", fr: "Soin de masse", en: "Mass Heal", desc_fr: "Soigne tous les alliés dans la zone.", desc_en: "Heals all allies in the area.", effect: Effect::Heal, cooldown: 240, range: 3500, radius: 850, power: 180 },
    MagicDef { id: "divine_aegis", school: "light", fr: "Égide sacrée", en: "Divine Aegis", desc_fr: "Bouclier lumineux protégeant toute l'escouade.", desc_en: "Luminous shield protecting the whole squad.", effect: Effect::Shield, cooldown: 280, range: 3000, radius: 750, power: 250 },
    MagicDef { id: "battle_hymn", school: "light", fr: "Hymne de bravoure", en: "Battle Hymn", desc_fr: "Restaure le moral et accélère les troupes.", desc_en: "Restores morale and hastens troops.", effect: Effect::Haste, cooldown: 240, range: 3000, radius: 900, power: 240 },
    MagicDef { id: "sunbeam", school: "light", fr: "Rayon solaire", en: "Sunbeam", desc_fr: "Faisceau purifiant frappant de loin.", desc_en: "Purifying beam striking from afar.", effect: Effect::Blast, cooldown: 260, range: 8500, radius: 360, power: 220 },
    MagicDef { id: "purify", school: "light", fr: "Purification", en: "Purify", desc_fr: "Dissipe la suppression et relève les troupes.", desc_en: "Clears suppression and rallies troops.", effect: Effect::Heal, cooldown: 200, range: 3000, radius: 950, power: 130 },
    MagicDef { id: "radiant_surge", school: "light", fr: "Vague radieuse", en: "Radiant Surge", desc_fr: "Soigne les alliés et repousse les ennemis.", desc_en: "Heals allies and pushes enemies back.", effect: Effect::Heal, cooldown: 280, range: 3000, radius: 700, power: 210 },
    MagicDef { id: "heroic_leap", school: "light", fr: "Saut héroïque", en: "Heroic Leap", desc_fr: "Bond fulgurant au cœur du combat.", desc_en: "Blazing leap into the heart of battle.", effect: Effect::Blink, cooldown: 240, range: 4500, radius: 250, power: 140 },
    MagicDef { id: "sanctuary", school: "light", fr: "Sanctuaire", en: "Sanctuary", desc_fr: "Crée un refuge fortifié et régénérant.", desc_en: "Creates a fortified healing refuge.", effect: Effect::Barricade, cooldown: 320, range: 2000, radius: 600, power: 200 },
    MagicDef { id: "blessing_supply", school: "light", fr: "Corne d'abondance", en: "Cornucopia", desc_fr: "Fournit un afflux de vivres à l'armée.", desc_en: "Grants a surge of supplies to the army.", effect: Effect::Transmute, cooldown: 360, range: 1000, radius: 200, power: 150 },

    // --- OMBRE & ARCANE (9) ---
    MagicDef { id: "shadow_cloak", school: "shadow", fr: "Cape d'ombre", en: "Shadow Cloak", desc_fr: "Rend l'unité invisible aux yeux ennemis.", desc_en: "Turns the unit invisible to enemies.", effect: Effect::Stealth, cooldown: 260, range: 1500, radius: 400, power: 240 },
    MagicDef { id: "life_drain", school: "shadow", fr: "Drain de vie", en: "Life Drain", desc_fr: "Vole la vitalité des ennemis proches.", desc_en: "Steals vitality from nearby enemies.", effect: Effect::Drain, cooldown: 200, range: 5000, radius: 450, power: 165 },
    MagicDef { id: "terror_wave", school: "shadow", fr: "Onde de terreur", en: "Terror Wave", desc_fr: "Met les escouades ennemies en déroute.", desc_en: "Sends enemy squads into rout.", effect: Effect::Fear, cooldown: 260, range: 6000, radius: 650, power: 65 },
    MagicDef { id: "arcane_bomb", school: "shadow", fr: "Bombe arcanique", en: "Arcane Bomb", desc_fr: "Détonation de mana pure à longue portée.", desc_en: "Long-range pure mana detonation.", effect: Effect::Blast, cooldown: 280, range: 7500, radius: 480, power: 240 },
    MagicDef { id: "shadow_step", school: "shadow", fr: "Pas de l'ombre", en: "Shadow Step", desc_fr: "Téléportation silencieuse derrière les lignes.", desc_en: "Silent teleport behind enemy lines.", effect: Effect::Blink, cooldown: 220, range: 5000, radius: 200, power: 110 },
    MagicDef { id: "vampiric_aura", school: "shadow", fr: "Soif vampirique", en: "Vampiric Aura", desc_fr: "Draine les cibles en chaîne et soigne le lanceur.", desc_en: "Drains targets in a chain and heals caster.", effect: Effect::Drain, cooldown: 240, range: 5500, radius: 550, power: 195 },
    MagicDef { id: "toxic_cloud", school: "shadow", fr: "Nuage toxique", en: "Toxic Cloud", desc_fr: "Brouillard nocif qui masque et affaiblit.", desc_en: "Noxious cloud that conceals and weakens.", effect: Effect::Smoke, cooldown: 240, range: 5500, radius: 600, power: 150 },
    MagicDef { id: "time_warp", school: "shadow", fr: "Distorsion temporelle", en: "Time Warp", desc_fr: "Accélère fortement le temps pour les alliés.", desc_en: "Strongly accelerates time for allies.", effect: Effect::Haste, cooldown: 280, range: 3000, radius: 800, power: 280 },
    MagicDef { id: "eclipse", school: "shadow", fr: "Éclipse", en: "Eclipse", desc_fr: "Plonge l'ennemi dans la terreur et le chaos.", desc_en: "Plunges enemies into terror and chaos.", effect: Effect::Fear, cooldown: 320, range: 7500, radius: 750, power: 80 },
];

pub fn magic_by_id(id: &str) -> Option<&'static MagicDef> {
    MAGIC_POWERS.iter().find(|m| m.id == id)
}

pub fn effect_from_str(s: &str) -> Option<Effect> {
    match s.to_ascii_lowercase().as_str() {
        "blast" => Some(Effect::Blast), "chain" => Some(Effect::Chain), "frost" => Some(Effect::Frost),
        "heal" => Some(Effect::Heal), "shield" => Some(Effect::Shield), "haste" => Some(Effect::Haste),
        "stealth" => Some(Effect::Stealth), "blink" => Some(Effect::Blink), "fear" => Some(Effect::Fear),
        "drain" => Some(Effect::Drain), "smoke" => Some(Effect::Smoke), "transmute" => Some(Effect::Transmute),
        "quake" => Some(Effect::Quake), "barricade" => Some(Effect::Barricade), _ => None,
    }
}

pub fn magic_catalog_json() -> String {
    serde_json::to_string(MAGIC_POWERS).unwrap_or_else(|_| "[]".into())
}

#[test]
fn fifty_plus_unique_magic_powers() {
    assert!(MAGIC_POWERS.len() >= 50, "got {}", MAGIC_POWERS.len());
    let mut ids: Vec<&str> = MAGIC_POWERS.iter().map(|m| m.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), MAGIC_POWERS.len(), "duplicate magic power id");
}
