//! Grimlite-Li `.gbot` JSON parser, serializer, and command model.
//! Supports both Newtonsoft.Json `{ "$type": "...", "$values": [...] }` and plain JSON arrays.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::fmt;
use std::path::{Path, PathBuf};

/// Deserializes either a plain JSON array `[...]` or Newtonsoft.Json `{ "$values": [...] }`.
fn deserialize_net_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let val = Option::<Value>::deserialize(deserializer)?;
    let Some(val) = val else {
        return Ok(Vec::new());
    };
    let arr = match val {
        Value::Array(a) => a,
        Value::Object(mut map) => match map.remove("$values") {
            Some(Value::Array(a)) => a,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    arr.into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<T>, _>>()
        .map_err(serde::de::Error::custom)
}

/// Deserializes Grimlite-Li's `"Server": { "sName": "Artix", ... }` or a plain string `"Artix"`.
fn deserialize_server_name<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<Value>::deserialize(deserializer)?;
    let name = match val {
        Some(Value::String(s)) if !s.trim().is_empty() => s,
        Some(Value::Object(map)) => map
            .get("sName")
            .or_else(|| map.get("Name"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Artix")
            .to_string(),
        _ => "Artix".to_string(),
    };
    Ok(name)
}

fn default_server_name() -> String {
    "Artix".to_string()
}

fn default_walk_speed() -> i32 {
    8
}

fn default_relog_delay() -> u64 {
    5000
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BotConfig {
    pub author: String,
    pub description: String,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub commands: Vec<BotCommand>,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub skills: Vec<SkillEntry>,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub quests: Vec<QuestEntry>,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub boosts: Vec<BoostEntry>,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub drops: Vec<String>,
    #[serde(deserialize_with = "deserialize_net_list")]
    pub items: Vec<String>,
    pub skill_delay: u64,
    pub bot_delay: u64,
    pub enable_pickup: bool,
    pub enable_rejection: bool,
    pub enable_pickup_all: bool,
    pub enable_pickup_ac_tagged: bool,
    pub auto_relogin: bool,
    pub auto_relogin_any: bool,
    #[serde(
        rename = "Server",
        deserialize_with = "deserialize_server_name",
        default = "default_server_name"
    )]
    pub server: String,
    #[serde(default = "default_relog_delay")]
    pub relog_delay: u64,
    pub relog_retry_upon_failure: bool,
    pub infinite_attack_range: bool,
    pub provoke_monsters: bool,
    pub enemy_magnet: bool,
    pub lag_killer: bool,
    pub hide_players: bool,
    pub skip_cutscenes: bool,
    pub disable_animations: bool,
    #[serde(default = "default_walk_speed")]
    pub walk_speed: i32,
    #[serde(default)]
    pub walk_speed_enabled: bool,
    #[serde(default = "default_true")]
    pub anti_counter: bool,
    pub follow_check: bool,
    pub follow_name: String,
    pub restart_upon_death: bool,
    #[serde(rename = "RestartOnAFK", alias = "RestartOnAfk")]
    pub restart_on_afk: bool,
    #[serde(default = "default_true")]
    pub invent_on_start: bool,
    pub bank_on_stop: bool,
    #[serde(default = "default_true")]
    pub exit_combat_before_rest: bool,
    pub exit_combat_before_quest: bool,
    #[serde(default = "default_true")]
    pub skip_delay_index_if: bool,
    // Cross-version root fields (Grimoire classic / Grimlite Rev / Grimlite Li).
    #[serde(default)]
    pub rest_hp: i32,
    #[serde(default)]
    pub rest_mp: i32,
    #[serde(default)]
    pub rest_if_hp: bool,
    #[serde(default)]
    pub rest_if_mp: bool,
    #[serde(default)]
    pub wait_for_skill: bool,
    #[serde(default)]
    pub wait_for_all_skills: bool,
    #[serde(default)]
    pub unbank_on_start: bool,
    #[serde(default)]
    pub enable_reject_all: bool,
    #[serde(default)]
    pub drop_delay: u64,
    #[serde(default)]
    pub afk: bool,
    #[serde(default)]
    pub auto_save_state: bool,
    #[serde(default)]
    pub notify_item_on_pickup: bool,
    #[serde(default)]
    pub relog_upon_quest_failure: bool,
    #[serde(default)]
    pub relog_upon_item_buy_failure: bool,
    #[serde(deserialize_with = "deserialize_net_list", default)]
    pub notify_upon_drop: Vec<String>,
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            author: String::new(),
            description: String::new(),
            commands: Vec::new(),
            skills: Vec::new(),
            quests: Vec::new(),
            boosts: Vec::new(),
            drops: Vec::new(),
            items: Vec::new(),
            skill_delay: 0,
            bot_delay: 500,
            enable_pickup: true,
            enable_rejection: false,
            enable_pickup_all: false,
            enable_pickup_ac_tagged: false,
            auto_relogin: false,
            auto_relogin_any: false,
            server: default_server_name(),
            relog_delay: default_relog_delay(),
            relog_retry_upon_failure: false,
            infinite_attack_range: false,
            provoke_monsters: false,
            enemy_magnet: false,
            lag_killer: false,
            hide_players: false,
            skip_cutscenes: false,
            disable_animations: false,
            walk_speed: default_walk_speed(),
            walk_speed_enabled: false,
            anti_counter: true,
            follow_check: false,
            follow_name: String::new(),
            restart_upon_death: false,
            restart_on_afk: false,
            invent_on_start: true,
            bank_on_stop: false,
            exit_combat_before_rest: true,
            exit_combat_before_quest: false,
            skip_delay_index_if: true,
            rest_hp: 0,
            rest_mp: 0,
            rest_if_hp: false,
            rest_if_mp: false,
            wait_for_skill: false,
            wait_for_all_skills: false,
            unbank_on_start: false,
            enable_reject_all: false,
            drop_delay: 0,
            afk: false,
            auto_save_state: false,
            notify_item_on_pickup: false,
            relog_upon_quest_failure: false,
            relog_upon_item_buy_failure: false,
            notify_upon_drop: Vec::new(),
        }
    }
}

impl BotConfig {
    pub fn from_gbot_json(json: &str) -> Result<Self, serde_json::Error> {
        let trimmed = json.trim_start_matches('\u{feff}');
        // Cross-version tolerance: clients serialize some root fields with
        // different JSON types (Li's string `RelogUponItemBuyFailure`,
        // numeric strings, "true"/"false", 0/1). Normalize known root
        // fields before strict deserialization so one mismatched field
        // never rejects the whole script.
        let mut root: Value = serde_json::from_str(trimmed)?;
        normalize_gbot_root(&mut root);
        serde_json::from_value(root)
    }

    /// Detects which client family a `.gbot` most likely came from and
    /// counts known vs unknown commands (heuristic based on
    /// version-exclusive command types and root fields).
    pub fn analyze_gbot_json(json: &str) -> Result<GbotAnalysis, serde_json::Error> {
        let cfg = Self::from_gbot_json(json)?;
        let root: Value = serde_json::from_str(json.trim_start_matches('\u{feff}'))?;
        let mut unknown_types: Vec<String> = Vec::new();
        let mut unknown = 0usize;
        for cmd in &cfg.commands {
            if let BotCommand::Unknown { type_name, .. } = cmd {
                unknown += 1;
                if !unknown_types.contains(type_name) {
                    unknown_types.push(type_name.clone());
                }
            }
        }
        Ok(GbotAnalysis {
            version: detect_gbot_version(&root, &cfg),
            total: cfg.commands.len(),
            known: cfg.commands.len() - unknown,
            unknown,
            unknown_types,
        })
    }

    /// Serializes into Grimlite-Li compatible `.gbot` JSON (`$type` + `$values`).
    pub fn to_gbot_json(&self) -> Result<String, serde_json::Error> {
        let commands: Vec<Value> = self
            .commands
            .iter()
            .map(BotCommand::to_gbot_value)
            .collect();
        let skills: Vec<Value> = self
            .skills
            .iter()
            .map(|s| {
                serde_json::json!({
                    "$type": "Grimoire.Game.Data.Skill, Grimoire",
                    "Text": s.text,
                    "Index": s.index,
                    "Type": s.skill_type,
                    "SType": s.safe_type,
                    "IsSafeMp": s.is_safe_mp || s.safe_mana,
                    "SafeValue": s.safe_value,
                    "SafeHealth": s.safe_health,
                    "SafeMana": s.safe_mana,
                })
            })
            .collect();
        let quests: Vec<Value> = self
            .quests
            .iter()
            .map(|q| {
                serde_json::json!({
                    "$type": "Grimoire.Game.Data.Quest, Grimoire",
                    "QuestID": q.id,
                    "ItemId": q.item_id,
                    "SafeRelogin": q.safe_relogin,
                })
            })
            .collect();
        let boosts: Vec<Value> = self
            .boosts
            .iter()
            .map(|b| {
                serde_json::json!({
                    "$type": "Grimoire.Game.Data.InventoryItem, Grimoire",
                    "ItemID": b.id,
                    "sName": b.name,
                })
            })
            .collect();

        let root = serde_json::json!({
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Author": self.author,
            "Description": self.description,
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": commands,
            },
            "Skills": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Skill, Grimoire]], mscorlib",
                "$values": skills,
            },
            "Quests": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.Quest, Grimoire]], mscorlib",
                "$values": quests,
            },
            "Boosts": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.InventoryItem, Grimoire]], mscorlib",
                "$values": boosts,
            },
            "Drops": {
                "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib",
                "$values": self.drops,
            },
            "Items": {
                "$type": "System.Collections.Generic.List`1[[System.String, mscorlib]], mscorlib",
                "$values": self.items,
            },
            "SkillDelay": self.skill_delay,
            "BotDelay": self.bot_delay,
            "EnablePickup": self.enable_pickup,
            "EnableRejection": self.enable_rejection,
            "EnablePickupAll": self.enable_pickup_all,
            "EnablePickupAcTagged": self.enable_pickup_ac_tagged,
            "AutoRelogin": self.auto_relogin,
            "AutoReloginAny": self.auto_relogin_any,
            "Server": {
                "$type": "Grimoire.Game.Data.Server, Grimoire",
                "sName": self.server,
            },
            "RelogDelay": self.relog_delay,
            "RelogRetryUponFailure": self.relog_retry_upon_failure,
            "InfiniteAttackRange": self.infinite_attack_range,
            "ProvokeMonsters": self.provoke_monsters,
            "EnemyMagnet": self.enemy_magnet,
            "LagKiller": self.lag_killer,
            "HidePlayers": self.hide_players,
            "SkipCutscenes": self.skip_cutscenes,
            "DisableAnimations": self.disable_animations,
            "WalkSpeed": self.walk_speed,
            "WalkSpeedEnabled": self.walk_speed_enabled,
            "AntiCounter": self.anti_counter,
            "FollowCheck": self.follow_check,
            "FollowName": self.follow_name,
            "RestartUponDeath": self.restart_upon_death,
            "RestartOnAFK": self.restart_on_afk,
            "InventOnStart": self.invent_on_start,
            "BankOnStop": self.bank_on_stop,
            "ExitCombatBeforeRest": true,
            "ExitCombatBeforeQuest": false,
            "SkipDelayIndexIf": true,
        });
        serde_json::to_string_pretty(&root)
    }
}


/// Result of [`BotConfig::analyze_gbot_json`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GbotAnalysis {
    pub version: &'static str,
    pub total: usize,
    pub known: usize,
    pub unknown: usize,
    pub unknown_types: Vec<String>,
}

fn normalize_gbot_root(root: &mut Value) {
    let Some(obj) = root.as_object_mut() else {
        return;
    };
    const BOOL_FIELDS: &[&str] = &[
        "ExitCombatBeforeRest", "ExitCombatBeforeQuest", "EnablePickup",
        "EnableRejection", "EnablePickupAll", "EnablePickupAcTagged",
        "EnableRejectAll", "AutoRelogin", "AutoReloginAny",
        "RelogRetryUponFailure", "WaitForSkill", "WaitForAllSkills",
        "SkipDelayIndexIf", "InfiniteAttackRange", "ProvokeMonsters",
        "EnemyMagnet", "LagKiller", "HidePlayers", "SkipCutscenes",
        "DisableAnimations", "WalkSpeedEnabled", "AntiCounter",
        "FollowCheck", "RestartUponDeath", "RestartOnAFK", "RestartOnAfk",
        "InventOnStart", "BankOnStop", "UnbankOnStart", "RestIfHp",
        "RestIfMp", "AFK", "AutoSaveState", "NotifyItemOnPickup",
        "RelogUponQuestFailure", "RelogUponItemBuyFailure",
    ];
    const INT_FIELDS: &[&str] = &[
        "SkillDelay", "BotDelay", "RelogDelay", "WalkSpeed", "RestHp",
        "RestMp", "DropDelay",
    ];
    for field in BOOL_FIELDS {
        if let Some(v) = obj.get_mut(*field) {
            let b = match &*v {
                Value::Bool(b) => Some(*b),
                Value::Number(n) => n.as_i64().map(|n| n != 0),
                Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" => Some(true),
                    "false" | "0" | "no" | "" => Some(false),
                    _ => None,
                },
                _ => None,
            };
            if let Some(b) = b {
                *v = Value::Bool(b);
            }
        }
    }
    for field in INT_FIELDS {
        if let Some(v) = obj.get_mut(*field)
            && let Value::String(s) = &*v
            && let Ok(n) = s.trim().parse::<i64>()
        {
            *v = Value::Number(n.into());
        }
    }
}

fn detect_gbot_version(root: &Value, cfg: &BotConfig) -> &'static str {
    let mut types: Vec<String> = Vec::new();
    if let Some(cmds) = root.get("Commands") {
        let arr = match cmds {
            Value::Array(a) => Some(a.clone()),
            Value::Object(map) => match map.get("$values") {
                Some(Value::Array(a)) => Some(a.clone()),
                _ => None,
            },
            _ => None,
        };
        if let Some(arr) = arr {
            for c in &arr {
                if let Some(t) = c.get("$type").and_then(Value::as_str) {
                    let short = t.split(',').next().unwrap_or("").rsplit('.').next().unwrap_or("");
                    types.push(short.to_string());
                }
            }
        }
    }
    let has = |names: &[&str]| types.iter().any(|t| names.contains(&t.as_str()));
    // Li-exclusive (jib-akbr/Grimlite-Li source inventory).
    if has(&[
        "CmdShortHunt", "CmdQuestHunt", "CmdBackgroundPacket",
        "CmdBackgroundPacket2", "CmdMoveToCell2", "CmdInt2", "CmdTravel",
        "CmdLoadTravel", "CmdTauntcycle", "CmdDelayedAnims", "CmdPing",
        "CmdPacketDelay", "CmdPacketSpammer", "CmdSpecialHandler",
    ]) {
        return "Grimlite Li";
    }
    // Rev-exclusive (GentleGanku/GrimliteRev source inventory).
    if has(&[
        "CmdJoin2", "CmdAcceptQuest2", "CmdCompleteQuest2", "CmdPacket2",
        "CmdBotDelay2", "CmdUseSkill2", "CmdBuy2", "CmdBuyByID",
        "CmdBuyFastByID", "CmdPacketlist2", "CmdUseBoost",
        "CmdToggleProvokeInMap", "CmdLoadMapSwf", "CmdSetClientLevel",
        "CmdHealthPercentageGreaterThan", "CmdSkillIsAvailable",
        "CmdPlayerEquippedClass", "CmdGetClassWithVar",
    ]) || cfg.enable_reject_all
        || cfg.auto_save_state
    {
        return "Grimlite Rev";
    }
    let _ = root;
    "Grimoire / Grimlite Ri"
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct SkillEntry {
    pub text: String,
    pub index: String,
    #[serde(rename = "Type")]
    pub skill_type: i32,
    #[serde(rename = "SType")]
    pub safe_type: i32,
    #[serde(rename = "IsSafeMp")]
    pub is_safe_mp: bool,
    pub safe_value: i32,
    pub safe_health: bool,
    pub safe_mana: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct QuestEntry {
    #[serde(alias = "QuestID")]
    pub id: i32,
    pub item_id: Option<String>,
    pub safe_relogin: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoostEntry {
    #[serde(rename = "ItemID", alias = "Id", alias = "id")]
    pub id: i32,
    #[serde(rename = "sName", alias = "Name", alias = "name")]
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatementKind {
    InInventory,
    NotInInventory,
    InTemp,
    NotInTemp,
    InBank,
    NotInBank,
    InBankOrInvent,
    NotInBankAndInvent,
    InHouse,
    NotInHouse,
    Equipped,
    NotEquipped,
    IsMaxStack,
    IsNotMaxStack,
    ItemPickupable,
    ItemNotPickupable,
    ListInInv,
    MapIs,
    MapIsNot,
    CellIs,
    CellIsNot,
    QuestInProgress,
    QuestNotInProgress,
    QuestCompleted,
    QuestNotCompleted,
    QuestAvailable,
    QuestNotAvailable,
    MonsterInRoom,
    MonsterNotInRoom,
    MonsterHealthGreaterThan,
    MonsterHealthLessThan,
    MonstersGreaterThan,
    MonstersLessThan,
    SpecialAnims,
    HasTarget,
    NotHasTarget,
    InCombat,
    NotInCombat,
    IsMember,
    IsNotMember,
    HealthLessThan,
    HealthGreaterThan,
    TargetHealthGreaterThan,
    TargetHealthLessThan,
    TargetHealthBetween,
    ManaLessThan,
    ManaGreaterThan,
    GoldGreaterThan,
    GoldLessThan,
    LevelGreaterThan,
    LevelLessThan,
    LevelIs,
    FactionRankGreaterThan,
    FactionRankLessThan,
    NameEquals,
    PlayerInRoom,
    PlayerNotInRoom,
    PlayerIsInCell,
    PlayerIsNotInCell,
    PlayerIsInMyCell,
    PlayerIsNotInMyCell,
    PlayersGreaterThan,
    PlayersLessThan,
    PlayerInMyCellGreaterThan,
    PlayerInMyCellLessThan,
    PlayerHPGreaterThan,
    PlayerHPLessThan,
    PlayerAuraEquals,
    PlayerAuraGreaterThan,
    PlayerAuraLessThan,
    TargetAuraEquals,
    TargetAuraGreaterThan,
    TargetAuraLessThan,
    TargetAuraDuration,
    IntIs,
    IntIsNot,
    IntGreaterThan,
    IntLessThan,
    IntEqualInt,
    IntNotEqualInt,
    VarEqualVar,
    VarNotEqualVar,
    UpdateVar,
    // Grimlite Rev statements
    AvailableMonstersGreaterThan,
    AvailableMonstersLessThan,
    VisibleMonstersGreaterThan,
    VisibleMonstersLessThan,
    HealthPercentageGreaterThan,
    HealthPercentageLessThan,
    PlayerEquippedClass,
    PlayerNotEquippedClass,
    PlayerInCombat,
    PlayerNotInCombat,
    SkillIsAvailable,
    SkillIsNotAvailable,
    PlayersInCellGreaterThan,
    PlayersInCellLessThan,
    PlayerAuraIsActive,
    PlayerAuraIsNotActive,
    TargetAuraIsActive,
    TargetAuraIsNotActive,
    PlayerAuraStringValIs,
    PlayerAuraStringValIsNot,
    TargetAuraStringValIs,
    TargetAuraStringValIsNot,
    PlayerAuraNotEquals,
    TargetAuraNotEquals,
    GetClassWithVar,
}

#[derive(Clone, Debug, Serialize)]
pub enum BotCommand {
    // Combat
    Kill {
        monster: String,
        hunt: bool,
    },
    KillFor {
        monster: String,
        item_name: String,
        quantity: String,
        is_temp: bool,
        hunt: bool,
    },
    ShortHunt {
        map: String,
        cell: String,
        pad: String,
        monster: String,
        item_name: String,
        quantity: String,
        is_temp: bool,
        delay_after_kill: u64,
    },
    QuestHunt {
        map: String,
        cell: String,
        pad: String,
        monster: String,
        item_name: String,
        quantity: String,
        quest_id: i32,
    },
    Attack {
        monster: String,
    },
    UseSkill {
        monster: String,
        index: String,
        wait: bool,
        force: bool,
    },
    SkillSet {
        name: String,
    },
    Rest {
        full: bool,
    },
    CancelTarget,

    // Map
    Join {
        map: String,
        cell: String,
        pad: String,
    },
    /// Classic `CmdJoin2`: `map`/`room` may contain `[var]` placeholders resolved at runtime;
    /// executed as joining `map-room` (private room) when `room` resolves non-empty.
    Join2 {
        map: String,
        room: String,
        cell: String,
        pad: String,
    },
    MoveToCell {
        cell: String,
        pad: String,
    },
    Walk {
        x: i32,
        y: i32,
    },
    SetSpawn,
    Yulgar,

    // Item
    GetDrop {
        item_name: String,
    },
    LoadShop {
        shop_id: i32,
    },
    Buy {
        shop_id: i32,
        item_name: String,
        qty: i32,
        #[serde(default)]
        by_id: bool,
        #[serde(default)]
        item_id: i32,
        #[serde(default)]
        shop_item_id: i32,
    },
    Sell {
        item_name: String,
    },
    Equip {
        item_name: String,
    },
    BankTransfer {
        item_name: String,
        to_bank: bool,
    },
    MapItem {
        item_id: i32,
    },
    Whitelist {
        item_name: String,
        add: bool,
    },

    // Quest
    AcceptQuest {
        quest_id: i32,
    },
    /// Classic `CmdAcceptQuest2`: raw quest id string (may be `[QuestID]`), resolved at runtime.
    AcceptQuest2 {
        quest_id: String,
    },
    CompleteQuest {
        quest_id: i32,
        item_id: i32,
        qty: i32,
    },
    /// Classic `CmdCompleteQuest2`: raw quest/item id strings resolved at runtime
    /// (empty `item_id` means no reward item selection).
    CompleteQuest2 {
        quest_id: String,
        item_id: String,
    },
    AddQuestList {
        quest_id: i32,
        item_id: i32,
    },
    RemoveQuestList {
        quest_id: i32,
    },

    // Misc
    Delay {
        ms: u64,
    },
    Label {
        name: String,
    },
    GotoLabel {
        name: String,
    },
    Index {
        index: i32,
        op: IndexOp,
    },
    Packet {
        packet: String,
        to_client: bool,
        spam_times: i32,
        delay_ms: u64,
    },
    /// Classic `CmdPacket2`: single server packet, then wait `delay_ms`.
    Packet2 {
        packet: String,
        delay_ms: u64,
    },
    /// Classic `CmdBackgroundPacket`: repeat `packet` every `delay_ms` on a background
    /// task keyed by `label` until a matching stop command (`stop: true`) or bot stop.
    BackgroundPacket {
        label: String,
        packet: String,
        delay_ms: u64,
        stop: bool,
    },
    /// Classic `CmdBotDelay2`: set the runtime bot delay (raw string, may contain `[var]`).
    BotDelay {
        delay: String,
    },
    Int {
        name: String,
        value: i32,
        op: IntOp,
    },
    SetVar {
        name: String,
        value: String,
    },
    Log {
        text: String,
        debug: bool,
    },
    Provoke {
        enabled: bool,
    },
    SetFPS {
        fps: i32,
    },
    Logout,
    Beep {
        times: i32,
    },
    GotoPlayer {
        player_name: String,
    },
    ClearTemp,
    ClientMessage {
        message: String,
        is_warning: bool,
    },
    LoadMap {
        swf: String,
    },
    LoadBot {
        bot_file_name: String,
        bot_file_path: String,
        pass_drop_list: bool,
        pass_skill_preset: bool,
    },
    Return,
    SpecialHandler {
        zone: String,
        mode: SpecialMode,
    },
    Stop,
    /// Classic `CmdStopBotWithMessage`: log `message`, then stop the bot.
    StopWithMessage {
        message: String,
    },
    Restart,
    Blank {
        text: String,
    },

    // Conditional Statement (skips next command if FALSE)
    Statement {
        kind: StatementKind,
        value1: String,
        value2: String,
    },

    // Cross-version commands (Grimoire classic / Grimlite Rev / Grimlite Li)
    CancelAutoAttack,
    /// Grimoire classic example-plugin command: kill monster N times.
    KillMany {
        monster: String,
        kills: i32,
    },
    BankSwap {
        bank_item: String,
        inventory_item: String,
    },
    BuyById {
        item_id: String,
        shop_id: String,
        shop_item_id: String,
        fast: bool,
    },
    EquipSet {
        set_name: String,
    },
    UseBoost {
        item_name: String,
    },
    Follow {
        player_name: String,
    },
    ChangeCosmetic {
        guild: bool,
        text: String,
    },
    PacketDelay {
        packet: String,
        to_client: bool,
        delay_ms: u64,
    },
    PacketSpamToggle {
        /// `Some(true)` start, `Some(false)` stop, `None` toggle.
        enabled: Option<bool>,
        packet: String,
        delay_ms: u64,
    },
    LoadShop2 {
        shop_id: String,
    },
    MapItem2 {
        item_id: String,
    },
    Int2 {
        name: String,
        value: String,
    },
    MoveToCell2 {
        cell: String,
        pad: String,
        target: String,
        stop: bool,
        max_cell: i32,
    },
    BuyBack {
        item_name: String,
        page_cap: i32,
    },
    TauntCycle {
        start: bool,
        cycle: i32,
        target: String,
        second: i32,
        order: i32,
    },
    /// Grimlite Ri party synchronization barrier (`CmdPartySync`): block until
    /// every member of `group` (up to 5 accounts in one GUI process) reaches
    /// the same `barrier`, optionally on the same map/cell. `timeout_secs`
    /// only escalates the waiting status/log; it never releases silently.
    /// Grimlite Ri automatic bank/bag management (`CmdAutoBank`): before a
    /// phase, pull keep-list items from bank to bag when present, and when
    /// the bag is full move non-keep, non-equipped, non-AC items to bank.
    AutoBank {
        items: String,
        bag_capacity: i32,
    },
    PartySync {
        group: String,
        barrier: String,
        party_size: i32,
        require_same_map_cell: bool,
        timeout_secs: i32,
    },

    // Unrecognized command preserved without failing `.gbot` load
    Unknown {
        type_name: String,
        raw: Value,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntOp {
    Set,
    Add,
    Sub,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IndexOp {
    Up,
    Down,
    Goto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialMode {
    Start,
    Stop,
    Switch,
}

impl BotCommand {
    pub fn to_gbot_value(&self) -> Value {
        use serde_json::json;
        match self {
            Self::Kill { monster, hunt } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire",
                "Monster": monster,
                "Hunt": hunt,
            }),
            Self::KillFor {
                monster,
                item_name,
                quantity,
                is_temp,
                hunt,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdKillFor, Grimoire",
                "Monster": monster,
                "ItemName": item_name,
                "Quantity": quantity,
                "ItemType": if *is_temp { 1 } else { 0 },
                "Hunt": hunt,
            }),
            Self::ShortHunt {
                map,
                cell,
                pad,
                monster,
                item_name,
                quantity,
                is_temp,
                delay_after_kill,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdShortHunt, Grimoire",
                "Map": map,
                "Cell": cell,
                "Pad": pad,
                "Monster": monster,
                "ItemName": item_name,
                "Quantity": quantity,
                "ItemType": if *is_temp { 1 } else { 0 },
                "DelayAfterKill": delay_after_kill,
            }),
            Self::QuestHunt {
                map,
                cell,
                pad,
                monster,
                item_name,
                quantity,
                quest_id,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdQuestHunt, Grimoire",
                "Map": map,
                "Cell": cell,
                "Pad": pad,
                "Monster": monster,
                "ItemName": item_name,
                "Quantity": quantity,
                "QID": quest_id,
            }),
            Self::Attack { monster } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdAttack, Grimoire",
                "Monster": monster,
            }),
            Self::UseSkill {
                monster,
                index,
                wait,
                force,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdUseSkill, Grimoire",
                "Monster": monster,
                "Index": index,
                "Skill": index,
                "Wait": wait,
                "Force": force,
            }),
            Self::SkillSet { name } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdSkillSet, Grimoire",
                "Name": name,
            }),
            Self::Rest { full } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdRest, Grimoire",
                "Full": full,
            }),
            Self::CancelTarget => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdCancelTarget, Grimoire",
            }),
            Self::Join { map, cell, pad } => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire",
                "Map": map,
                "Cell": cell,
                "Pad": pad,
            }),
            Self::Join2 {
                map,
                room,
                cell,
                pad,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdJoin2, Grimoire",
                "Map": map,
                "Room": room,
                "Cell": cell,
                "Pad": pad,
            }),
            Self::MoveToCell { cell, pad } => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire",
                "Cell": cell,
                "Pad": pad,
            }),
            Self::Walk { x, y } => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdWalk, Grimoire",
                "X": x,
                "Y": y,
            }),
            Self::SetSpawn => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdSetSpawn, Grimoire",
            }),
            Self::Yulgar => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdYulgar, Grimoire",
            }),
            Self::GetDrop { item_name } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdGetDrop, Grimoire",
                "ItemName": item_name,
            }),
            Self::LoadShop { shop_id } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdLoad, Grimoire",
                "ShopId": shop_id,
            }),
            Self::Buy {
                shop_id,
                item_name,
                qty,
                by_id,
                item_id,
                shop_item_id,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdBuy, Grimoire",
                "ShopId": shop_id,
                "ItemName": item_name,
                "ItemId": item_id,
                "ShopItemId": shop_item_id,
                "Qty": qty,
                "ByID": by_id,
            }),
            Self::Sell { item_name } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdSell, Grimoire",
                "ItemName": item_name,
            }),
            Self::Equip { item_name } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdEquip, Grimoire",
                "ItemName": item_name,
            }),
            Self::BankTransfer { item_name, to_bank } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire",
                "ItemName": item_name,
                "TransferFromBank": !*to_bank,
            }),
            Self::MapItem { item_id } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdMapItem, Grimoire",
                "ItemId": item_id,
            }),
            Self::Whitelist { item_name, add } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdWhitelist, Grimoire",
                "ItemName": item_name,
                "Item": item_name,
                "state": if *add { 0 } else { 1 },
                "State": if *add { 0 } else { 1 },
            }),
            Self::AcceptQuest { quest_id } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdAcceptQuest, Grimoire",
                "Quest": {
                    "$type": "Grimoire.Game.Data.Quest, Grimoire",
                    "QuestID": quest_id,
                },
            }),
            Self::AcceptQuest2 { quest_id } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdAcceptQuest2, Grimoire",
                "QuestID": quest_id,
            }),
            Self::CompleteQuest {
                quest_id,
                item_id,
                qty,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest, Grimoire",
                "Quest": {
                    "$type": "Grimoire.Game.Data.Quest, Grimoire",
                    "QuestID": quest_id,
                    "ItemId": item_id,
                },
                "CompleteTry": qty,
            }),
            Self::CompleteQuest2 { quest_id, item_id } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdCompleteQuest2, Grimoire",
                "QuestID": quest_id,
                "ItemID": item_id,
            }),
            Self::AddQuestList { quest_id, item_id } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdAddQuestList, Grimoire",
                "Id": quest_id,
                "ItemId": if *item_id > 0 { Value::String(item_id.to_string()) } else { Value::Null },
            }),
            Self::RemoveQuestList { quest_id } => json!({
                "$type": "Grimoire.Botting.Commands.Quest.CmdRemoveQuestList, Grimoire",
                "Id": quest_id,
            }),
            Self::Delay { ms } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdDelay, Grimoire",
                "Delay": ms,
            }),
            Self::Label { name } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire",
                "Name": name,
            }),
            Self::GotoLabel { name } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire",
                "Label": name,
            }),
            Self::Index { index, op } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdIndex, Grimoire",
                "Index": index,
                "Type": match op { IndexOp::Up => 0, IndexOp::Down => 1, IndexOp::Goto => 2 },
            }),
            Self::Packet {
                packet,
                to_client,
                spam_times,
                delay_ms,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdPacket, Grimoire",
                "Packet": packet,
                "Client": to_client,
                "SpamTimes": spam_times,
                "Delay": delay_ms,
            }),
            Self::Packet2 { packet, delay_ms } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdPacket2, Grimoire",
                "Packet": packet,
                "Delay": delay_ms,
            }),
            Self::BackgroundPacket {
                label,
                packet,
                delay_ms,
                stop,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdBackgroundPacket, Grimoire",
                "Label": label,
                "Packet": packet,
                "Delay": delay_ms,
                "ActionW": if *stop { 1 } else { 0 },
            }),
            Self::BotDelay { delay } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdBotDelay2, Grimoire",
                "Delay": delay,
            }),
            Self::Int { name, value, op } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdInt, Grimoire",
                "Int": name,
                "Value": value,
                "type": match op { IntOp::Set => 0, IntOp::Add => 1, IntOp::Sub => 2 },
            }),
            Self::SetVar { name, value } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdSetVar, Grimoire",
                "Value1": name,
                "Value2": value,
            }),
            Self::Log { text, debug } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdLog, Grimoire",
                "Text": text,
                "Debug": debug,
            }),
            Self::Provoke { enabled } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdProvoke, Grimoire",
                "Set": enabled,
            }),
            Self::SetFPS { fps } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdSetFPS, Grimoire",
                "FPS": fps,
            }),
            Self::Logout => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdLogout, Grimoire",
            }),
            Self::Beep { times } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdBeep, Grimoire",
                "Times": times,
            }),
            Self::GotoPlayer { player_name } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdGotoPlayer, Grimoire",
                "PlayerName": player_name,
            }),
            Self::ClearTemp => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdClearTemp, Grimoire",
            }),
            Self::ClientMessage {
                message,
                is_warning,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdClientMessage, Grimoire",
                "Messages": message,
                "IsWarning": is_warning,
            }),
            Self::LoadMap { swf } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdLoadMap, Grimoire",
                "Swf": swf,
            }),
            Self::LoadBot {
                bot_file_name,
                bot_file_path,
                pass_drop_list,
                pass_skill_preset,
            } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdLoadBot, Grimoire",
                "BotFileName": bot_file_name,
                "BotFilePath": bot_file_path,
                "PassDropList": pass_drop_list,
                "PassSkillPreset": pass_skill_preset,
            }),
            Self::Return => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdReturn, Grimoire",
            }),
            Self::SpecialHandler { zone, mode } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdSpecialHandler, Grimoire",
                "Zone": zone,
                "Mode": match mode { SpecialMode::Start => 0, SpecialMode::Stop => 1, SpecialMode::Switch => 2 },
            }),
            Self::Stop => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdStop, Grimoire",
            }),
            Self::StopWithMessage { message } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdStopBotWithMessage, Grimoire",
                "Message": message,
            }),
            Self::Restart => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdRestart, Grimoire",
            }),
            Self::Blank { text } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdBlank3, Grimoire",
                "Text": text,
            }),
            Self::Statement {
                kind,
                value1,
                value2,
            } => json!({
                "$type": format!(
                    "Grimoire.Botting.Commands.Misc.Statements.{}, Grimoire",
                    match kind {
                        StatementKind::PlayerAuraNotEquals => "CmdPlayerAuraValIsNot",
                        StatementKind::TargetAuraNotEquals => "CmdTargetAuraValIsNot",
                        other => {
                            // Leak-free: Debug name equals the C# class suffix
                            // for every other statement kind.
                            Box::leak(format!("Cmd{other:?}").into_boxed_str()) as &str
                        }
                    }
                ),
                "Value1": value1,
                "Value2": value2,
            }),
            Self::KillMany { monster, kills } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdKillMany, Grimoire",
                "Monster": monster,
                "Kills": kills,
            }),
            Self::CancelAutoAttack => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdCancelAutoAttack, Grimoire",
            }),
            Self::BankSwap { bank_item, inventory_item } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdBankSwap, Grimoire",
                "BankItemName": bank_item,
                "InventoryItemName": inventory_item,
            }),
            Self::BuyById { item_id, shop_id, shop_item_id, fast } => json!({
                "$type": if *fast {
                    "Grimoire.Botting.Commands.Item.CmdBuyFastByID, Grimoire"
                } else {
                    "Grimoire.Botting.Commands.Item.CmdBuyByID, Grimoire"
                },
                "ItemID": item_id,
                "ShopID": shop_id,
                "ShopItemID": shop_item_id,
            }),
            Self::EquipSet { set_name } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdEquipSet, Grimoire",
                "ItemName": set_name,
            }),
            Self::UseBoost { item_name } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdUseBoost, Grimoire",
                "ItemName": item_name,
            }),
            Self::Follow { player_name } => json!({
                "$type": "Grimoire.Botting.Commands.Combat.CmdFollow, Grimoire",
                "PlayerName": player_name,
            }),
            Self::ChangeCosmetic { guild, text } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdChange, Grimoire",
                "Guild": guild,
                "Text": text,
            }),
            Self::PacketDelay { packet, to_client, delay_ms } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdPacketDelay, Grimoire",
                "Packet": packet,
                "Client": to_client,
                "Delay": delay_ms,
            }),
            Self::PacketSpamToggle { enabled, packet, delay_ms } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdPacketlist2, Grimoire",
                "Type": match enabled { Some(true) => 1, Some(false) => 0, None => 2 },
                "Packet": packet,
                "Delay": delay_ms,
            }),
            Self::LoadShop2 { shop_id } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdLoad2, Grimoire",
                "ShopId": shop_id,
            }),
            Self::MapItem2 { item_id } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdMapItem2, Grimoire",
                "ItemId": item_id,
            }),
            Self::Int2 { name, value } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdInt2, Grimoire",
                "IntKey": name,
                "Value": value,
            }),
            Self::MoveToCell2 { cell, pad, target, stop, max_cell } => json!({
                "$type": "Grimoire.Botting.Commands.Map.CmdMoveToCell2, Grimoire",
                "Cell": cell,
                "Pad": pad,
                "target": target,
                "stop": stop,
                "maxcell": max_cell,
            }),
            Self::BuyBack { item_name, page_cap } => json!({
                "$type": "Grimoire.Botting.Commands.Item.CmdBuyBack, Grimoire",
                "ItemName": item_name,
                "PageNumberCap": page_cap,
            }),
            Self::TauntCycle { start, cycle, target, second, order } => json!({
                "$type": "Grimoire.Botting.Commands.Misc.CmdTauntcycle, Grimoire",
                "type": if *start { 0 } else { 1 },
                "cycle": cycle,
                "target": target,
                "second": second,
                "order": order,
            }),
            Self::AutoBank { items, bag_capacity } => json!({
                "$type": "GrimliteRi.Botting.Commands.Item.CmdAutoBank, GrimliteRi",
                "Items": items,
                "BagCapacity": bag_capacity,
            }),
            Self::PartySync { group, barrier, party_size, require_same_map_cell, timeout_secs } => json!({
                "$type": "GrimliteRi.Botting.Commands.Misc.CmdPartySync, GrimliteRi",
                "Group": group,
                "Barrier": barrier,
                "PartySize": party_size,
                "RequireSameMapCell": require_same_map_cell,
                "TimeoutSeconds": timeout_secs,
            }),
            Self::Unknown { raw, .. } => raw.clone(),
        }
    }
}

impl fmt::Display for BotCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kill { monster, hunt } => {
                let verb = if *hunt { "Hunt" } else { "Kill" };
                write!(f, "{verb} {monster}")
            }
            Self::KillFor {
                monster,
                item_name,
                quantity,
                is_temp,
                hunt,
            } => {
                let verb = if *hunt { "Hunt" } else { "Kill" };
                let kind = if *is_temp { "temp" } else { "item" };
                write!(f, "{verb} for {kind}: {monster} -> {item_name} x{quantity}")
            }
            Self::ShortHunt {
                map,
                monster,
                item_name,
                quantity,
                ..
            } => {
                write!(
                    f,
                    "Short hunt [{map}]: {monster} -> {item_name} x{quantity}"
                )
            }
            Self::QuestHunt {
                map,
                monster,
                item_name,
                quantity,
                quest_id,
                ..
            } => {
                write!(
                    f,
                    "Quest hunt [{map}] (Q:{quest_id}): {monster} -> {item_name} x{quantity}"
                )
            }
            Self::Attack { monster } => write!(f, "Attack {monster}"),
            Self::UseSkill {
                monster,
                index,
                wait,
                force,
            } => {
                let w = if *wait { " [Wait]" } else { "" };
                let fc = if *force { " [Force]" } else { "" };
                write!(f, "Skill [{monster}]{w}{fc} {index}")
            }
            Self::SkillSet { name } => write!(f, "Skill set: [{name}]"),
            Self::Rest { full } => write!(f, "Rest{}", if *full { " (full)" } else { "" }),
            Self::CancelTarget => write!(f, "Leave combat"),
            Self::Join { map, cell, pad } => write!(f, "Join {map}, {cell}, {pad}"),
            Self::Join2 {
                map,
                room,
                cell,
                pad,
            } => {
                if room.is_empty() {
                    write!(f, "Join {map}, {cell}, {pad}")
                } else {
                    write!(f, "Join {map}-{room}, {cell}, {pad}")
                }
            }
            Self::MoveToCell { cell, pad } => write!(f, "Move to cell {cell}, {pad}"),
            Self::Walk { x, y } => write!(f, "Walk to ({x}, {y})"),
            Self::SetSpawn => write!(f, "Set spawn point"),
            Self::Yulgar => write!(f, "Join Yulgar"),
            Self::GetDrop { item_name } => write!(f, "Get drop: {item_name}"),
            Self::LoadShop { shop_id } => write!(f, "Load shop {shop_id}"),
            Self::Buy {
                shop_id,
                item_name,
                qty,
                by_id,
                item_id,
                shop_item_id,
            } => {
                if *by_id {
                    if *qty > 1 {
                        write!(f, "Buy {item_id}:{shop_item_id} x{qty} (shop {shop_id})")
                    } else {
                        write!(f, "Buy {item_id}:{shop_item_id} (shop {shop_id})")
                    }
                } else if *qty > 1 {
                    write!(f, "Buy {item_name} x{qty} (shop {shop_id})")
                } else {
                    write!(f, "Buy {item_name} (shop {shop_id})")
                }
            }
            Self::Sell { item_name } => write!(f, "Sell {item_name}"),
            Self::Equip { item_name } => write!(f, "Equip/Use {item_name}"),
            Self::BankTransfer { item_name, to_bank } => {
                if *to_bank {
                    write!(f, "Transfer to bank: {item_name}")
                } else {
                    write!(f, "Transfer from bank: {item_name}")
                }
            }
            Self::MapItem { item_id } => write!(f, "Get map item {item_id}"),
            Self::Whitelist { item_name, add } => {
                write!(
                    f,
                    "{} whitelist: {item_name}",
                    if *add { "Add" } else { "Remove" }
                )
            }
            Self::AcceptQuest { quest_id } => write!(f, "Accept quest {quest_id}"),
            Self::AcceptQuest2 { quest_id } => write!(f, "Accept quest {quest_id}"),
            Self::CompleteQuest {
                quest_id,
                item_id,
                qty,
            } => {
                let q_str = if *qty < 0 {
                    "Max".to_string()
                } else {
                    format!("{qty}x")
                };
                if *item_id > 0 {
                    write!(f, "Complete quest [{q_str}]: {quest_id} (item {item_id})")
                } else {
                    write!(f, "Complete quest [{q_str}]: {quest_id}")
                }
            }
            Self::CompleteQuest2 { quest_id, item_id } => {
                if item_id.trim().is_empty() {
                    write!(f, "Complete quest: {quest_id}")
                } else {
                    write!(f, "Complete quest: {quest_id} (item {item_id})")
                }
            }
            Self::AddQuestList { quest_id, item_id } => {
                if *item_id > 0 {
                    write!(f, "Add quest list: {quest_id} (item {item_id})")
                } else {
                    write!(f, "Add quest list: {quest_id}")
                }
            }
            Self::RemoveQuestList { quest_id } => {
                write!(f, "Remove quest list: {quest_id}")
            }
            Self::Delay { ms } => write!(f, "Delay {ms} ms"),
            Self::Label { name } => write!(f, "[{name}]"),
            Self::GotoLabel { name } => write!(f, "Goto label [{name}]"),
            Self::Index { index, op } => match op {
                IndexOp::Up => write!(f, "Index up: {index}"),
                IndexOp::Down => write!(f, "Index down: {index}"),
                IndexOp::Goto => write!(f, "Goto index: {index}"),
            },
            Self::Packet {
                packet,
                to_client,
                spam_times,
                ..
            } => {
                let dir = if *to_client { "client" } else { "server" };
                if *spam_times > 1 {
                    write!(f, "Send {dir} packet (x{spam_times}): {packet}")
                } else {
                    write!(f, "Send {dir} packet: {packet}")
                }
            }
            Self::Packet2 { packet, delay_ms } => {
                write!(f, "Send server packet (delay {delay_ms} ms): {packet}")
            }
            Self::BackgroundPacket {
                label,
                packet,
                delay_ms,
                stop,
            } => {
                if *stop {
                    write!(f, "Stop background packet [{label}]")
                } else {
                    write!(
                        f,
                        "Background packet [{label}] every {delay_ms} ms: {packet}"
                    )
                }
            }
            Self::BotDelay { delay } => write!(f, "Bot delay: {delay} ms"),
            Self::Int { name, value, op } => match op {
                IntOp::Set => write!(f, "Int {name} = {value}"),
                IntOp::Add => write!(f, "Int {name} += {value}"),
                IntOp::Sub => write!(f, "Int {name} -= {value}"),
            },
            Self::SetVar { name, value } => write!(f, "Set var [{name}] = {value}"),
            Self::Log { text, debug } => {
                let kind = if *debug { "Debug" } else { "Script" };
                let action = if text.contains("{CLEAR}") {
                    "Clear"
                } else {
                    "Log"
                };
                write!(f, "{action} {kind}: {text}")
            }
            Self::Provoke { enabled } => {
                write!(f, "Provoke {}", if *enabled { "ON" } else { "OFF" })
            }
            Self::SetFPS { fps } => write!(f, "Set FPS: {fps}"),
            Self::Logout => write!(f, "Logout"),
            Self::Beep { times } => write!(f, "Play sound ({times}x)"),
            Self::GotoPlayer { player_name } => write!(f, "Goto player: {player_name}"),
            Self::ClearTemp => write!(f, "Clear TempVar"),
            Self::ClientMessage {
                message,
                is_warning,
            } => {
                let kind = if *is_warning { "warning" } else { "info" };
                write!(f, "Send {kind}: {message}")
            }
            Self::LoadMap { swf } => write!(f, "Load map: {swf}"),
            Self::LoadBot {
                bot_file_name,
                bot_file_path,
                ..
            } => {
                let label = if !bot_file_name.trim().is_empty() {
                    bot_file_name.trim()
                } else {
                    bot_file_path.trim()
                };
                write!(f, "Load bot: {label}")
            }
            Self::Return => write!(f, "Return"),
            Self::SpecialHandler { zone, mode } => {
                let prefix = match mode {
                    SpecialMode::Start => "Special Start",
                    SpecialMode::Stop => "Special Stop",
                    SpecialMode::Switch => "Special Switch",
                };
                write!(f, "{prefix}: {zone}")
            }
            Self::Stop => write!(f, "Stop bot"),
            Self::StopWithMessage { message } => write!(f, "Stop bot: {message}"),
            Self::Restart => write!(f, "Restart bot"),
            Self::Blank { text } => write!(f, "{text}"),
            Self::Statement {
                kind,
                value1,
                value2,
            } => {
                if value2.is_empty() {
                    write!(f, "If {kind:?}: {value1}")
                } else {
                    write!(f, "If {kind:?}: {value1}, {value2}")
                }
            }
            Self::CancelAutoAttack => write!(f, "Cancel auto attack"),
            Self::KillMany { monster, kills } => write!(f, "Kill {monster} {kills} times"),
            Self::BankSwap { bank_item, inventory_item } => {
                write!(f, "Bank swap: {bank_item} <-> {inventory_item}")
            }
            Self::BuyById { item_id, shop_id, shop_item_id, fast } => write!(
                f,
                "Buy{} by ID: {item_id} (shop {shop_id}, shop item {shop_item_id})",
                if *fast { " fast" } else { "" }
            ),
            Self::EquipSet { set_name } => write!(f, "Equip set: {set_name}"),
            Self::UseBoost { item_name } => write!(f, "Use boost: {item_name}"),
            Self::Follow { player_name } => write!(f, "Follow player: {player_name}"),
            Self::ChangeCosmetic { guild, text } => {
                write!(f, "{}: {text}", if *guild { "Guild" } else { "Name" })
            }
            Self::PacketDelay { packet, to_client, delay_ms } => write!(
                f,
                "Send delayed {} packet ({delay_ms} ms): {packet}",
                if *to_client { "client" } else { "server" }
            ),
            Self::PacketSpamToggle { enabled, packet, delay_ms } => match enabled {
                Some(true) => write!(f, "Spam packet ON ({delay_ms} ms): {packet}"),
                Some(false) => write!(f, "Spam packet OFF"),
                None => write!(f, "Spam packet toggle: {packet}"),
            },
            Self::LoadShop2 { shop_id } => write!(f, "Load shop {shop_id}"),
            Self::MapItem2 { item_id } => write!(f, "Get map item {item_id}"),
            Self::Int2 { name, value } => write!(f, "Set int [{name}] = {value}"),
            Self::MoveToCell2 { cell, target, stop, .. } => {
                if *stop {
                    write!(f, "Stop cell jump")
                } else if !target.trim().is_empty() && target.trim() != "*" {
                    write!(f, "Jump and find: {target}")
                } else {
                    write!(f, "Jump between cells: {}", cell.replace(',', "|"))
                }
            }
            Self::BuyBack { item_name, .. } => write!(f, "Buy back: {item_name}"),
            Self::TauntCycle { start, cycle, target, second, .. } => {
                if *start {
                    write!(f, "Start taunt cycle: {cycle}T [{target}] every {second}s")
                } else {
                    write!(f, "Stop taunt cycle")
                }
            }
            Self::AutoBank { items, .. } => write!(f, "Auto bank/bag: {items}"),
            Self::PartySync { group, barrier, party_size, .. } => {
                write!(f, "Party sync [{group}] tunggu {party_size} akun di {barrier}")
            }
            Self::Unknown { type_name, .. } => write!(f, "[Unsupported: {type_name}]"),
        }
    }
}

fn str_field(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(val) = v.get(*k) {
            if let Some(s) = val.as_str() {
                return s.to_string();
            }
            if let Some(n) = val.as_i64() {
                return n.to_string();
            }
        }
    }
    String::new()
}

fn int_field(v: &Value, keys: &[&str], default: i32) -> i32 {
    for k in keys {
        if let Some(val) = v.get(*k) {
            if let Some(n) = val.as_i64() {
                return n as i32;
            }
            if let Some(s) = val.as_str()
                && let Ok(n) = s.trim().parse::<i32>()
            {
                return n;
            }
        }
    }
    default
}

fn bool_field(v: &Value, keys: &[&str], default: bool) -> bool {
    for k in keys {
        if let Some(val) = v.get(*k) {
            match val {
                Value::Bool(b) => return *b,
                Value::Number(n) => {
                    if let Some(n) = n.as_i64() {
                        return n != 0;
                    }
                }
                Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" => return true,
                    "false" | "0" | "no" => return false,
                    _ => {}
                },
                _ => {}
            }
        }
    }
    default
}

/// Reads a C# enum field serialized either as an integer (Newtonsoft
/// default) or as its name string, mapping names via `names` (index order).
fn enum_field(v: &Value, keys: &[&str], names: &[&str], default: i32) -> i32 {
    for k in keys {
        if let Some(val) = v.get(*k) {
            if let Some(n) = val.as_i64() {
                return n as i32;
            }
            if let Some(s) = val.as_str() {
                let s = s.trim();
                if let Ok(n) = s.parse::<i32>() {
                    return n;
                }
                if let Some(pos) = names.iter().position(|n| n.eq_ignore_ascii_case(s)) {
                    return pos as i32;
                }
            }
        }
    }
    default
}

impl<'de> Deserialize<'de> for BotCommand {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(deserializer)?;
        let full_type = v.get("$type").and_then(|t| t.as_str()).unwrap_or("");
        let short = full_type
            .split(',')
            .next()
            .unwrap_or("")
            .rsplit('.')
            .next()
            .unwrap_or(full_type);

        let cmd = match short {
            "CmdKill" => Self::Kill {
                monster: str_field(&v, &["Monster"]),
                hunt: bool_field(&v, &["Hunt"], false),
            },
            "CmdKillFor" => Self::KillFor {
                monster: str_field(&v, &["Monster"]),
                item_name: str_field(&v, &["ItemName"]),
                quantity: str_field(&v, &["Quantity"]),
                is_temp: int_field(&v, &["ItemType"], 0) == 1,
                hunt: bool_field(&v, &["Hunt"], false),
            },
            "CmdShortHunt" => Self::ShortHunt {
                map: str_field(&v, &["Map"]),
                cell: {
                    let c = str_field(&v, &["Cell"]);
                    if c.is_empty() { "Enter".to_string() } else { c }
                },
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
                monster: str_field(&v, &["Monster"]),
                item_name: str_field(&v, &["ItemName"]),
                quantity: str_field(&v, &["Quantity"]),
                is_temp: int_field(&v, &["ItemType"], 0) == 1,
                delay_after_kill: int_field(&v, &["DelayAfterKill"], 50).max(0) as u64,
            },
            "CmdQuestHunt" => Self::QuestHunt {
                map: str_field(&v, &["Map"]),
                cell: {
                    let c = str_field(&v, &["Cell"]);
                    if c.is_empty() { "Enter".to_string() } else { c }
                },
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
                monster: str_field(&v, &["Monster"]),
                item_name: str_field(&v, &["ItemName"]),
                quantity: str_field(&v, &["Quantity"]),
                quest_id: int_field(&v, &["QID", "QuestId"], 0),
            },
            "CmdAttack" => Self::Attack {
                monster: str_field(&v, &["Monster"]),
            },
            "CmdUseSkill" => Self::UseSkill {
                monster: {
                    let m = str_field(&v, &["Monster"]);
                    if m.is_empty() { "*".to_string() } else { m }
                },
                index: str_field(&v, &["Index", "Skill"]),
                wait: bool_field(&v, &["Wait"], false),
                force: bool_field(&v, &["Force"], false),
            },
            "CmdUseSkill2" => Self::UseSkill {
                monster: {
                    let m = str_field(&v, &["Monster"]);
                    if m.is_empty() { "*".to_string() } else { m }
                },
                index: {
                    let idx = str_field(&v, &["Index"]);
                    if !idx.trim().is_empty() {
                        idx
                    } else {
                        // Classic scripts may only carry `Skill: "1: Shackle"`.
                        let skill = str_field(&v, &["Skill"]);
                        skill
                            .split(':')
                            .next()
                            .unwrap_or("")
                            .trim()
                            .to_string()
                    }
                },
                wait: bool_field(&v, &["Wait"], false),
                force: bool_field(&v, &["Force"], false),
            },
            "CmdSkillSet" => Self::SkillSet {
                name: str_field(&v, &["Name"]),
            },
            "CmdRest" => Self::Rest {
                full: bool_field(&v, &["Full"], false),
            },
            "CmdCancelTarget" => Self::CancelTarget,
            "CmdJoin" => Self::Join {
                map: str_field(&v, &["Map"]),
                cell: {
                    let c = str_field(&v, &["Cell"]);
                    if c.is_empty() { "Enter".to_string() } else { c }
                },
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
            },
            "CmdJoin2" => Self::Join2 {
                map: str_field(&v, &["Map"]),
                room: str_field(&v, &["Room"]),
                cell: {
                    let c = str_field(&v, &["Cell"]);
                    if c.is_empty() { "Enter".to_string() } else { c }
                },
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
            },
            "CmdMoveToCell" => Self::MoveToCell {
                cell: str_field(&v, &["Cell"]),
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
            },
            "CmdWalk" => Self::Walk {
                x: int_field(&v, &["X"], 0),
                y: int_field(&v, &["Y"], 0),
            },
            "CmdSetSpawn" => Self::SetSpawn,
            "CmdYulgar" => Self::Yulgar,
            "CmdGetDrop" => Self::GetDrop {
                item_name: str_field(&v, &["ItemName"]),
            },
            "CmdLoad" => Self::LoadShop {
                shop_id: int_field(&v, &["ShopId"], 0),
            },
            "CmdBuy" | "CmdBuyFast" | "CmdBuy2" => Self::Buy {
                shop_id: int_field(&v, &["ShopId"], 0),
                item_name: str_field(&v, &["ItemName"]),
                qty: int_field(&v, &["Qty"], 1).max(1),
                by_id: bool_field(&v, &["ByID"], false),
                item_id: int_field(&v, &["ItemId"], 0),
                shop_item_id: int_field(&v, &["ShopItemId"], 0),
            },
            "CmdSell" => Self::Sell {
                item_name: str_field(&v, &["ItemName"]),
            },
            "CmdEquip" => Self::Equip {
                item_name: str_field(&v, &["ItemName"]),
            },
            "CmdBankTransfer" => Self::BankTransfer {
                item_name: str_field(&v, &["ItemName"]),
                to_bank: !bool_field(&v, &["TransferFromBank"], false),
            },
            "CmdMapItem" => Self::MapItem {
                item_id: int_field(&v, &["ItemId"], 0),
            },
            "CmdWhitelist" => Self::Whitelist {
                // Classic scripts use `Item`/`State`; newer ones `ItemName`/`state`.
                // State 0 and 3 both mean "add to whitelist" (3 = add + pickup in LOO scripts).
                item_name: str_field(&v, &["ItemName", "Item"]),
                add: matches!(int_field(&v, &["state", "State"], 3), 0 | 3),
            },
            "CmdAcceptQuest" => {
                let id = v
                    .get("Quest")
                    .map(|q| int_field(q, &["QuestID", "Id"], 0))
                    .unwrap_or_else(|| int_field(&v, &["QuestID", "QuestId", "Id"], 0));
                Self::AcceptQuest { quest_id: id }
            }
            "CmdCompleteQuest" => {
                let id = v
                    .get("Quest")
                    .map(|q| int_field(q, &["QuestID", "Id"], 0))
                    .unwrap_or_else(|| int_field(&v, &["QuestID", "QuestId", "Id"], 0));
                let item_id = v
                    .get("Quest")
                    .map(|q| int_field(q, &["ItemId", "ItemID"], -1))
                    .unwrap_or(-1);
                let qty = int_field(&v, &["CompleteTry"], 1);
                Self::CompleteQuest {
                    quest_id: id,
                    item_id,
                    qty: if qty == 0 { 1 } else { qty },
                }
            }
            "CmdAcceptQuest2" => Self::AcceptQuest2 {
                quest_id: {
                    let raw = str_field(&v, &["QuestID", "QuestId", "Id"]);
                    if raw.is_empty() {
                        v.get("Quest")
                            .map(|q| str_field(q, &["QuestID", "Id"]))
                            .unwrap_or_default()
                    } else {
                        raw
                    }
                },
            },
            "CmdCompleteQuest2" => Self::CompleteQuest2 {
                quest_id: {
                    let raw = str_field(&v, &["QuestID", "QuestId", "Id"]);
                    if raw.is_empty() {
                        v.get("Quest")
                            .map(|q| str_field(q, &["QuestID", "Id"]))
                            .unwrap_or_default()
                    } else {
                        raw
                    }
                },
                item_id: str_field(&v, &["ItemID", "ItemId"]),
            },
            "CmdAddQuestList" | "CmdQuestlist" | "CmdQuestList" => Self::AddQuestList {
                quest_id: int_field(&v, &["Id", "QuestID", "QuestId"], 0),
                item_id: int_field(&v, &["ItemId", "ItemID"], -1),
            },
            "CmdRemoveQuestList" => Self::RemoveQuestList {
                quest_id: int_field(&v, &["Id", "QuestID", "QuestId"], 0),
            },
            "CmdDelay" => Self::Delay {
                ms: int_field(&v, &["Delay"], 1000).max(0) as u64,
            },
            "CmdLabel" => Self::Label {
                name: str_field(&v, &["Name"]),
            },
            "CmdGotoLabel" => Self::GotoLabel {
                name: str_field(&v, &["Label"]),
            },
            "CmdIndex" => Self::Index {
                index: int_field(&v, &["Index"], 1),
                op: match int_field(&v, &["Type"], 0) {
                    1 => IndexOp::Down,
                    2 => IndexOp::Goto,
                    _ => IndexOp::Up,
                },
            },
            "CmdPacket" => Self::Packet {
                packet: str_field(&v, &["Packet"]),
                to_client: bool_field(&v, &["Client"], false),
                spam_times: int_field(&v, &["SpamTimes"], 1).max(1),
                delay_ms: int_field(&v, &["Delay"], 0).max(0) as u64,
            },
            "CmdPacket2" => Self::Packet2 {
                packet: str_field(&v, &["Packet"]),
                delay_ms: int_field(&v, &["Delay"], 0).max(0) as u64,
            },
            "CmdBackgroundPacket" => {
                let packet = str_field(&v, &["Packet"]);
                Self::BackgroundPacket {
                    label: str_field(&v, &["Label"]),
                    // Classic stop form: `ActionW: 1` with a blank/sentinel packet.
                    stop: int_field(&v, &["ActionW", "Action"], 0) == 1
                        || packet.trim().eq_ignore_ascii_case("-LEAVE ME BLANK-"),
                    packet,
                    delay_ms: int_field(&v, &["Delay"], 500).max(0) as u64,
                }
            }
            "CmdBotDelay2" | "CmdBotDelay" => Self::BotDelay {
                delay: str_field(&v, &["Delay"]),
            },
            "CmdInt" => {
                let op = match int_field(&v, &["type"], 0) {
                    1 => IntOp::Add,
                    2 => IntOp::Sub,
                    _ => IntOp::Set,
                };
                let raw_val = int_field(&v, &["Value"], 0);
                let value = if matches!(op, IntOp::Add | IntOp::Sub) && raw_val == 0 {
                    1
                } else {
                    raw_val
                };
                Self::Int {
                    name: str_field(&v, &["Int"]),
                    value,
                    op,
                }
            }
            "CmdSetVar" => Self::SetVar {
                name: str_field(&v, &["Value1"]),
                value: str_field(&v, &["Value2"]),
            },
            "CmdLog" => Self::Log {
                text: str_field(&v, &["Text"]),
                debug: bool_field(&v, &["Debug"], false),
            },
            "CmdProvoke" => Self::Provoke {
                enabled: bool_field(&v, &["Set"], true),
            },
            "CmdToggleProvoke" => Self::Provoke {
                // Classic field is `Type` (0 = off, 1 = on); a missing `Type`
                // deserializes as the C# enum default 0 = off in Grimoire.
                enabled: if v.get("Type").is_some() {
                    int_field(&v, &["Type"], 0) != 0
                } else if v.get("Set").is_some() {
                    bool_field(&v, &["Set"], false)
                } else {
                    false
                },
            },
            "CmdSetFPS" => Self::SetFPS {
                fps: int_field(&v, &["FPS"], 30),
            },
            "CmdLogout" => Self::Logout,
            "CmdBeep" => Self::Beep {
                times: int_field(&v, &["Times"], 10).max(1),
            },
            "CmdGotoPlayer" => Self::GotoPlayer {
                player_name: str_field(&v, &["PlayerName"]),
            },
            "CmdClearTemp" => Self::ClearTemp,
            "CmdClientMessage" => Self::ClientMessage {
                message: str_field(&v, &["Messages", "Message"]),
                is_warning: bool_field(&v, &["IsWarning"], false),
            },
            "CmdLoadMap" => Self::LoadMap {
                swf: str_field(&v, &["Swf", "Map", "File"]),
            },
            "CmdLoadBot" => Self::LoadBot {
                bot_file_name: str_field(&v, &["BotFileName", "FileName"]),
                bot_file_path: str_field(&v, &["BotFilePath", "FilePath"]),
                pass_drop_list: bool_field(&v, &["PassDropList"], true),
                pass_skill_preset: bool_field(&v, &["PassSkillPreset"], false),
            },
            "CmdReturn" => Self::Return,
            "CmdSpecialHandler" => Self::SpecialHandler {
                zone: str_field(&v, &["Zone"]),
                mode: match int_field(&v, &["Mode"], 0) {
                    1 => SpecialMode::Stop,
                    2 => SpecialMode::Switch,
                    _ => SpecialMode::Start,
                },
            },
            "CmdStop" => Self::Stop,
            "CmdStopBotWithMessage" => Self::StopWithMessage {
                message: str_field(&v, &["Message", "Text"]),
            },
            "CmdRestart" => Self::Restart,
            "CmdBlank" | "CmdBlank2" | "CmdBlank3" => Self::Blank {
                text: str_field(&v, &["Text"]),
            },
            // Cross-version commands (Grimoire classic / Grimlite Rev / Grimlite Li)
            "CmdCancelAutoAttack" => Self::CancelAutoAttack,
            "CmdKillMany" => Self::KillMany {
                monster: str_field(&v, &["Monster"]),
                kills: int_field(&v, &["Kills"], 1).max(1),
            },
            "CmdBankList" => Self::Blank {
                // No-op in both Rev and Li sources.
                text: "Bank Item list".to_string(),
            },
            "CmdBankSwap" => Self::BankSwap {
                bank_item: str_field(&v, &["BankItemName"]),
                inventory_item: str_field(&v, &["InventoryItemName"]),
            },
            "CmdBuyByID" => Self::BuyById {
                item_id: str_field(&v, &["ItemID", "ItemId"]),
                shop_id: str_field(&v, &["ShopID", "ShopId"]),
                shop_item_id: str_field(&v, &["ShopItemID", "ShopItemId"]),
                fast: false,
            },
            "CmdBuyFastByID" => Self::BuyById {
                item_id: str_field(&v, &["ItemID", "ItemId"]),
                shop_id: str_field(&v, &["ShopID", "ShopId"]),
                shop_item_id: str_field(&v, &["ShopItemID", "ShopItemId"]),
                fast: true,
            },
            "CmdBuyBack" => Self::BuyBack {
                item_name: str_field(&v, &["ItemName"]),
                page_cap: int_field(&v, &["PageNumberCap"], 0),
            },
            "CmdChange" => Self::ChangeCosmetic {
                guild: bool_field(&v, &["Guild"], false),
                text: str_field(&v, &["Text"]),
            },
            "CmdEquipSet" => Self::EquipSet {
                set_name: str_field(&v, &["ItemName", "Name"]),
            },
            "CmdFollow" => Self::Follow {
                player_name: str_field(&v, &["PlayerName", "Name"]),
            },
            "CmdLoad2" | "CmdLoadTravel" => Self::LoadShop2 {
                shop_id: str_field(&v, &["ShopId", "ShopID"]),
            },
            "CmdLoadMapSwf" => Self::LoadMap {
                swf: str_field(&v, &["Name", "Swf", "Map", "File"]),
            },
            "CmdMapItem2" => Self::MapItem2 {
                item_id: str_field(&v, &["ItemId", "ItemID"]),
            },
            "CmdPacketDelay" => Self::PacketDelay {
                packet: str_field(&v, &["Packet"]),
                to_client: bool_field(&v, &["Client"], false),
                delay_ms: int_field(&v, &["Delay"], 0).max(0) as u64,
            },
            "CmdPacketlist2" => Self::PacketSpamToggle {
                enabled: match enum_field(&v, &["Type"], &["Off", "On"], 2) {
                    0 => Some(false),
                    1 => Some(true),
                    _ => None,
                },
                packet: str_field(&v, &["Packet"]),
                delay_ms: int_field(&v, &["Delay"], 500).max(0) as u64,
            },
            "CmdPacketlist" => Self::PacketSpamToggle {
                // Li compat shim for Rev: State On/Off/Add/Remove/Clear/SetDelay.
                enabled: match enum_field(
                    &v,
                    &["State", "state"],
                    &["On", "Off", "Add", "Remove", "Clear", "SetDelay"],
                    0,
                ) {
                    1 | 3 | 4 => Some(false),
                    _ => Some(true),
                },
                packet: str_field(&v, &["Packet"]),
                delay_ms: int_field(&v, &["Delay"], 500).max(0) as u64,
            },
            "CmdPacketSpammer" => Self::PacketSpamToggle {
                // Li: type Add/Remove/Start/Stop/Clear/Restart/SetDelay.
                enabled: match enum_field(
                    &v,
                    &["type", "Type"],
                    &["Add", "Remove", "Start", "Stop", "Clear", "Restart", "SetDelay"],
                    2,
                ) {
                    1 | 3 | 4 => Some(false),
                    _ => Some(true),
                },
                packet: str_field(&v, &["Packet"]),
                delay_ms: int_field(&v, &["Delay"], 500).max(0) as u64,
            },
            "CmdBackgroundPacket2" => Self::BackgroundPacket {
                label: str_field(&v, &["Label"]),
                packet: str_field(&v, &["Packet"]),
                delay_ms: int_field(&v, &["Delay"], 500).max(0) as u64,
                stop: enum_field(&v, &["ActionW", "Action"], &["ADD", "STOP"], 0) == 1,
            },
            "CmdPing" => Self::Beep {
                times: int_field(&v, &["Count"], 10).max(1),
            },
            "CmdSetClientLevel" => Self::Blank {
                // Client-level cheat has no equivalent here; Li shim is a no-op.
                text: "Set client level to max".to_string(),
            },
            "CmdTauntcycle" => Self::TauntCycle {
                start: enum_field(&v, &["type", "Type"], &["Start", "Stop"], 0) == 0,
                cycle: int_field(&v, &["cycle", "Cycle"], 2),
                target: {
                    let t = str_field(&v, &["target", "Target"]);
                    if t.is_empty() { "*".to_string() } else { t }
                },
                second: int_field(&v, &["second", "Second"], 14),
                order: int_field(&v, &["order", "Order"], -1),
            },
            "CmdAutoBank" => Self::AutoBank {
                items: str_field(&v, &["Items", "KeepItems", "ItemNames"]),
                bag_capacity: int_field(&v, &["BagCapacity", "Capacity"], 0).max(0),
            },
            "CmdPartySync" => Self::PartySync {
                group: {
                    let g = str_field(&v, &["Group", "Party", "PartyName"]);
                    if g.trim().is_empty() { "party".to_string() } else { g }
                },
                barrier: {
                    let b = str_field(&v, &["Barrier", "Phase", "Name", "Label"]);
                    if b.trim().is_empty() { "sync".to_string() } else { b }
                },
                party_size: int_field(&v, &["PartySize", "Size", "Members"], 5).clamp(1, 5),
                require_same_map_cell: bool_field(
                    &v,
                    &["RequireSameMapCell", "SameMapCell"],
                    false,
                ),
                timeout_secs: int_field(&v, &["TimeoutSeconds", "Timeout"], 0).max(0),
            },
            "CmdToggleProvokeInMap" => Self::Provoke {
                enabled: int_field(&v, &["Type"], 1) != 0,
            },
            "CmdTravel" => Self::Join {
                map: str_field(&v, &["Map"]),
                cell: {
                    let c = str_field(&v, &["Cell"]);
                    if c.is_empty() { "Enter".to_string() } else { c }
                },
                pad: {
                    let p = str_field(&v, &["Pad"]);
                    if p.is_empty() { "Spawn".to_string() } else { p }
                },
            },
            "CmdUseBoost" => Self::UseBoost {
                item_name: str_field(&v, &["ItemName"]),
            },
            "CmdInt2" => Self::Int2 {
                name: str_field(&v, &["IntKey", "Int"]),
                value: str_field(&v, &["Value"]),
            },
            "CmdMoveToCell2" => Self::MoveToCell2 {
                cell: str_field(&v, &["Cell"]),
                pad: str_field(&v, &["Pad"]),
                target: {
                    let t = str_field(&v, &["target", "Target"]);
                    if t.is_empty() { "*".to_string() } else { t }
                },
                stop: bool_field(&v, &["stop", "Stop"], false),
                max_cell: int_field(&v, &["maxcell", "MaxCell"], 5),
            },
            "CmdDelayedAnims" => Self::Statement {
                kind: StatementKind::SpecialAnims,
                value1: str_field(&v, &["Value1"]),
                value2: str_field(&v, &["Value2"]),
            },
            other => {
                if let Some(kind) = parse_statement_kind(other) {
                    Self::Statement {
                        kind,
                        value1: str_field(&v, &["Value1"]),
                        value2: str_field(&v, &["Value2"]),
                    }
                } else {
                    Self::Unknown {
                        type_name: other.to_string(),
                        raw: v,
                    }
                }
            }
        };
        Ok(cmd)
    }
}

fn parse_statement_kind(name: &str) -> Option<StatementKind> {
    use StatementKind as S;
    Some(match name {
        "CmdInInventory" => S::InInventory,
        "CmdNotInInventory" => S::NotInInventory,
        "CmdInTemp" => S::InTemp,
        "CmdNotInTemp" => S::NotInTemp,
        "CmdInBank" => S::InBank,
        "CmdNotInBank" => S::NotInBank,
        "CmdInBankOrInvent" => S::InBankOrInvent,
        "CmdNotInBankAndInvent" => S::NotInBankAndInvent,
        "CmdInHouse" => S::InHouse,
        "CmdNotInHouse" => S::NotInHouse,
        "CmdEquipped" => S::Equipped,
        "CmdNotEquipped" => S::NotEquipped,
        "CmdIsMaxStack" => S::IsMaxStack,
        "CmdIsNotMaxStack" => S::IsNotMaxStack,
        "CmdItemPickupable" => S::ItemPickupable,
        "CmdItemNotPickupable" => S::ItemNotPickupable,
        "CmdListInInv" => S::ListInInv,
        "CmdMapIs" => S::MapIs,
        "CmdMapIsNot" => S::MapIsNot,
        "CmdCellIs" => S::CellIs,
        "CmdCellIsNot" => S::CellIsNot,
        "CmdQuestInProgress" => S::QuestInProgress,
        "CmdQuestNotInProgress" => S::QuestNotInProgress,
        "CmdQuestCompleted" => S::QuestCompleted,
        "CmdQuestNotCompleted" => S::QuestNotCompleted,
        "CmdQuestAvailable" => S::QuestAvailable,
        "CmdQuestNotAvailable" => S::QuestNotAvailable,
        "CmdMonsterInRoom" => S::MonsterInRoom,
        "CmdMonsterNotInRoom" => S::MonsterNotInRoom,
        "CmdMonsterHealthGreaterThan" => S::MonsterHealthGreaterThan,
        "CmdMonsterHealthLessThan" => S::MonsterHealthLessThan,
        "CmdMonstersGreaterThan" => S::MonstersGreaterThan,
        "CmdMonstersLessThan" => S::MonstersLessThan,
        "CmdSpecialAnims" => S::SpecialAnims,
        "CmdHasTarget" => S::HasTarget,
        "CmdNotHasTarget" => S::NotHasTarget,
        "CmdInCombat" => S::InCombat,
        "CmdNotInCombat" => S::NotInCombat,
        "CmdIsMember" => S::IsMember,
        "CmdIsNotMember" => S::IsNotMember,
        "CmdHealthLessThan" => S::HealthLessThan,
        "CmdHealthGreaterThan" => S::HealthGreaterThan,
        "CmdTargetHealthGreaterThan" => S::TargetHealthGreaterThan,
        "CmdTargetHealthLessThan" => S::TargetHealthLessThan,
        "CmdTargetHealthBetween" => S::TargetHealthBetween,
        "CmdManaLessThan" => S::ManaLessThan,
        "CmdManaGreaterThan" => S::ManaGreaterThan,
        "CmdGoldGreaterThan" => S::GoldGreaterThan,
        "CmdGoldLessThan" => S::GoldLessThan,
        "CmdLevelGreaterThan" => S::LevelGreaterThan,
        "CmdLevelLessThan" => S::LevelLessThan,
        "CmdLevelIs" => S::LevelIs,
        "CmdFactionRankGreaterThan" => S::FactionRankGreaterThan,
        "CmdFactionRankLessThan" => S::FactionRankLessThan,
        "CmdNameEquals" => S::NameEquals,
        "CmdPlayerInRoom" => S::PlayerInRoom,
        "CmdPlayerNotInRoom" => S::PlayerNotInRoom,
        "CmdPlayerIsInCell" => S::PlayerIsInCell,
        "CmdPlayerIsNotInCell" => S::PlayerIsNotInCell,
        "CmdPlayerIsInMyCell" => S::PlayerIsInMyCell,
        "CmdPlayerIsNotInMyCell" => S::PlayerIsNotInMyCell,
        "CmdPlayersGreaterThan" => S::PlayersGreaterThan,
        "CmdPlayersLessThan" => S::PlayersLessThan,
        "CmdPlayerInMyCellGreaterThan" => S::PlayerInMyCellGreaterThan,
        "CmdPlayerInMyCellLessThan" => S::PlayerInMyCellLessThan,
        "CmdPlayerHPGreaterThan" | "CmdPlayersHPGreaterThan" => S::PlayerHPGreaterThan,
        "CmdPlayerHPLessThan" | "CmdPlayersHPLessThan" => S::PlayerHPLessThan,
        "CmdPlayerAuraEquals" => S::PlayerAuraEquals,
        "CmdPlayerAuraGreaterThan" => S::PlayerAuraGreaterThan,
        "CmdPlayerAuraLessThan" => S::PlayerAuraLessThan,
        "CmdTargetAuraEquals" => S::TargetAuraEquals,
        "CmdTargetAuraGreaterThan" => S::TargetAuraGreaterThan,
        "CmdTargetAuraLessThan" => S::TargetAuraLessThan,
        "CmdTargetAuraDuration" => S::TargetAuraDuration,
        "CmdIntIs" => S::IntIs,
        "CmdIntIsNot" => S::IntIsNot,
        "CmdIntGreaterThan" => S::IntGreaterThan,
        "CmdIntLessThan" => S::IntLessThan,
        "CmdIntEqualInt" => S::IntEqualInt,
        "CmdIntNotEqualInt" => S::IntNotEqualInt,
        "CmdVarEqualVar" => S::VarEqualVar,
        "CmdVarNotEqualVar" => S::VarNotEqualVar,
        "CmdUpdateVar" => S::UpdateVar,
        // Grimlite Rev statements
        "CmdAvailableMonstersGreaterThan" => S::AvailableMonstersGreaterThan,
        "CmdAvailableMonstersLessThan" => S::AvailableMonstersLessThan,
        "CmdVisibleMonstersGreaterThan" => S::VisibleMonstersGreaterThan,
        "CmdVisibleMonstersLessThan" => S::VisibleMonstersLessThan,
        "CmdHealthPercentageGreaterThan" => S::HealthPercentageGreaterThan,
        "CmdHealthPercentageLessThan" => S::HealthPercentageLessThan,
        "CmdPlayerEquippedClass" => S::PlayerEquippedClass,
        "CmdPlayerNotEquippedClass" => S::PlayerNotEquippedClass,
        "CmdPlayerInCombat" => S::PlayerInCombat,
        "CmdPlayerNotInCombat" => S::PlayerNotInCombat,
        "CmdSkillIsAvailable" => S::SkillIsAvailable,
        "CmdSkillIsNotAvailable" => S::SkillIsNotAvailable,
        "CmdPlayersInCellGreaterThan" => S::PlayersInCellGreaterThan,
        "CmdPlayersInCellLessThan" => S::PlayersInCellLessThan,
        "CmdPlayersInMyCellGreaterThan" => S::PlayerInMyCellGreaterThan,
        "CmdPlayersInMyCellLessThan" => S::PlayerInMyCellLessThan,
        "CmdPlayerAuraIsActive" => S::PlayerAuraIsActive,
        "CmdPlayerAuraIsNotActive" => S::PlayerAuraIsNotActive,
        "CmdTargetAuraIsActive" => S::TargetAuraIsActive,
        "CmdTargetAuraIsNotActive" => S::TargetAuraIsNotActive,
        "CmdPlayerAuraStringValIs" => S::PlayerAuraStringValIs,
        "CmdPlayerAuraStringValIsNot" => S::PlayerAuraStringValIsNot,
        "CmdTargetAuraStringValIs" => S::TargetAuraStringValIs,
        "CmdTargetAuraStringValIsNot" => S::TargetAuraStringValIsNot,
        "CmdPlayerAuraValIs" => S::PlayerAuraEquals,
        "CmdPlayerAuraValIsGreaterThan" => S::PlayerAuraGreaterThan,
        "CmdPlayerAuraValIsLessThan" => S::PlayerAuraLessThan,
        "CmdPlayerAuraValIsNot" => S::PlayerAuraNotEquals,
        "CmdTargetAuraValIs" => S::TargetAuraEquals,
        "CmdTargetAuraValIsGreaterThan" => S::TargetAuraGreaterThan,
        "CmdTargetAuraValIsLessThan" => S::TargetAuraLessThan,
        "CmdTargetAuraValIsNot" => S::TargetAuraNotEquals,
        "CmdGetClassWithVar" => S::GetClassWithVar,
        _ => return None,
    })
}

/// Path to the persisted custom Bots folder location (shared across Desktop and Android).
pub fn bots_folder_config_path() -> PathBuf {
    crate::options::app_data_dir().join("bots_folder.txt")
}

/// Persistent sandboxed mirror of a user-picked Bots folder (`app_data_dir/custom_bots`),
/// used on Android SAF and macOS App Sandbox where direct picker URIs/paths expire.
pub fn custom_bots_mirror_dir() -> PathBuf {
    crate::options::app_data_dir().join("custom_bots")
}

/// Loads the user-configured Bots folder if it still exists on disk.
pub fn load_saved_bots_folder() -> Option<PathBuf> {
    let raw = std::fs::read_to_string(bots_folder_config_path()).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = PathBuf::from(trimmed);
    path.is_dir().then_some(path)
}

/// Detects bundled/adjacent `bots/` folders across Windows, macOS (`.app`), Linux, and Android.
pub fn detect_default_bots_folder() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        // Windows / Linux release archive: bots/ next to executable
        candidates.push(exe_dir.join("bots"));
        if let Some(parent_dir) = exe_dir.parent() {
            // Linux FHS / AppImage / `~/.local` layout: `<prefix>/share/grimlite-ri/bots`
            candidates.push(parent_dir.join("share").join("grimlite-ri").join("bots"));
            // macOS .app bundle: Contents/Resources/bots and bots/ next to Grimlite Ri.app
            candidates.push(parent_dir.join("Resources").join("bots"));
            if let Some(app_dir) = parent_dir.parent()
                && let Some(bundle_parent) = app_dir.parent()
            {
                candidates.push(bundle_parent.join("bots"));
            }
        }
    }
    candidates.push(PathBuf::from("bots"));
    candidates.push(crate::options::app_data_dir().join("bots"));

    candidates.into_iter().find(|p| p.is_dir())
}

/// Normalizes a `.gbot` relative path across OS conventions (`\` -> `/`, trims `./` & `../`).
pub fn normalize_gbot_rel_path(raw: &str) -> String {
    let replaced = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        let s = seg.trim();
        if s.is_empty() || s == "." {
            continue;
        }
        if s == ".." {
            parts.pop();
            continue;
        }
        // Strip Windows drive prefix (e.g. `C:`) when trying relative lookup on non-Windows OS
        if parts.is_empty() && s.len() == 2 && s.as_bytes()[1] == b':' {
            continue;
        }
        parts.push(s);
    }
    parts.join("/")
}

/// Generates candidate relative paths by stripping Grimlite-Li `Bots/` root prefixes.
pub fn gbot_relative_candidates(raw: &str) -> Vec<String> {
    let norm = normalize_gbot_rel_path(raw);
    if norm.is_empty() {
        return Vec::new();
    }
    let mut out = vec![norm.clone()];
    let lower = norm.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("bots/") {
        let idx = norm.len() - rest.len();
        out.push(norm[idx..].to_string());
    } else if let Some(pos) = lower.find("/bots/") {
        out.push(norm[pos + "/bots/".len()..].to_string());
    }
    out
}

/// Resolves a sub-bot path for `CmdLoadBot` across Windows, macOS, and Android.
pub fn resolve_gbot_path(
    file_path: &str,
    file_name: &str,
    current_bot_dir: Option<&Path>,
) -> Option<PathBuf> {
    let trimmed = file_path.trim();
    if !trimmed.is_empty() {
        let direct = PathBuf::from(trimmed);
        if direct.is_file() {
            return Some(direct);
        }
        let slash_norm = PathBuf::from(trimmed.replace('\\', "/"));
        if slash_norm.is_file() {
            return Some(slash_norm);
        }
    }

    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(dir) = current_bot_dir {
        roots.push(dir.to_path_buf());
        if let Some(parent) = dir.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    if let Some(saved) = load_saved_bots_folder() {
        roots.push(saved);
    }
    let mirror = custom_bots_mirror_dir();
    if mirror.is_dir() {
        roots.push(mirror);
    }
    if let Some(default_dir) = detect_default_bots_folder() {
        roots.push(default_dir);
    }

    let rel_candidates = gbot_relative_candidates(trimmed);
    for root in &roots {
        for rel in &rel_candidates {
            let candidate = root.join(rel);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // Fallback: match by filename anywhere inside known bot roots (handles foreign PC paths).
    let target_name = if !file_name.trim().is_empty() {
        Path::new(file_name.trim())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_name.trim())
            .to_string()
    } else {
        let norm = trimmed.replace('\\', "/");
        norm.rsplit('/').next().unwrap_or("").trim().to_string()
    };
    if target_name.is_empty() {
        return None;
    }
    for root in &roots {
        if let Some(found) = find_file_case_insensitive(root, &target_name) {
            return Some(found);
        }
    }
    None
}

fn find_file_case_insensitive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut dirs = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(target_name))
        {
            return Some(path);
        }
    }
    for sub in dirs {
        if let Some(found) = find_file_case_insensitive(&sub, target_name) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_grimlite_li_gbot_json() {
        let sample = r#"{
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Author": "Questwalker",
            "Description": "Sample farm",
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    { "$type": "Grimoire.Botting.Commands.Map.CmdJoin, Grimoire", "Map": "greenguardwest-9999", "Cell": "West4", "Pad": "Left" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire", "Name": "LOOP" },
                    { "$type": "Grimoire.Botting.Commands.Combat.CmdKill, Grimoire", "Monster": "Frogzard" },
                    { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdNotInInventory, Grimoire", "Value1": "Frogzard Tooth", "Value2": "10" },
                    { "$type": "Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire", "Label": "LOOP" }
                ]
            },
            "Drops": {
                "$values": ["Frogzard Tooth"]
            }
        }"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse .gbot");
        assert_eq!(cfg.author, "Questwalker");
        assert_eq!(cfg.commands.len(), 5);
        assert_eq!(cfg.drops, vec!["Frogzard Tooth"]);
        assert!(matches!(cfg.commands[0], BotCommand::Join { .. }));
        assert!(matches!(
            cfg.commands[3],
            BotCommand::Statement {
                kind: StatementKind::NotInInventory,
                ..
            }
        ));

        // Round-trip serialize -> deserialize
        let exported = cfg.to_gbot_json().expect("serialize .gbot");
        let reparsed = BotConfig::from_gbot_json(&exported).expect("reparse .gbot");
        assert_eq!(reparsed.commands.len(), 5);
        assert_eq!(reparsed.drops, vec!["Frogzard Tooth"]);
    }

    #[test]
    fn parses_equipped_statements() {
        let sample = r#"{
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdEquipped, Grimoire", "Value1": "Chaos Avenger", "Value2": "" },
                    { "$type": "Grimoire.Botting.Commands.Misc.Statements.CmdNotEquipped, Grimoire", "Value1": "Scroll of Life Steal", "Value2": "" }
                ]
            }
        }"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse equipped statements");
        assert_eq!(cfg.commands.len(), 2);
        assert!(matches!(
            &cfg.commands[0],
            BotCommand::Statement {
                kind: StatementKind::Equipped,
                value1,
                ..
            } if value1 == "Chaos Avenger"
        ));
        assert!(matches!(
            &cfg.commands[1],
            BotCommand::Statement {
                kind: StatementKind::NotEquipped,
                value1,
                ..
            } if value1 == "Scroll of Life Steal"
        ));
    }

    #[test]
    fn parses_all_extended_statements() {
        let names = [
            "CmdInHouse",
            "CmdNotInHouse",
            "CmdIsMaxStack",
            "CmdIsNotMaxStack",
            "CmdItemPickupable",
            "CmdItemNotPickupable",
            "CmdListInInv",
            "CmdQuestAvailable",
            "CmdQuestNotAvailable",
            "CmdMonsterHealthGreaterThan",
            "CmdMonsterHealthLessThan",
            "CmdMonstersGreaterThan",
            "CmdMonstersLessThan",
            "CmdSpecialAnims",
            "CmdInCombat",
            "CmdNotInCombat",
            "CmdIsMember",
            "CmdIsNotMember",
            "CmdTargetHealthGreaterThan",
            "CmdTargetHealthLessThan",
            "CmdTargetHealthBetween",
            "CmdLevelIs",
            "CmdFactionRankGreaterThan",
            "CmdFactionRankLessThan",
            "CmdPlayerInRoom",
            "CmdPlayerNotInRoom",
            "CmdPlayerIsInCell",
            "CmdPlayerIsNotInCell",
            "CmdPlayerIsInMyCell",
            "CmdPlayerIsNotInMyCell",
            "CmdPlayersGreaterThan",
            "CmdPlayersLessThan",
            "CmdPlayerInMyCellGreaterThan",
            "CmdPlayerInMyCellLessThan",
            "CmdPlayerHPGreaterThan",
            "CmdPlayerHPLessThan",
            "CmdPlayerAuraEquals",
            "CmdPlayerAuraGreaterThan",
            "CmdPlayerAuraLessThan",
            "CmdTargetAuraEquals",
            "CmdTargetAuraGreaterThan",
            "CmdTargetAuraLessThan",
            "CmdTargetAuraDuration",
            "CmdUpdateVar",
        ];
        for name in names {
            assert!(
                parse_statement_kind(name).is_some(),
                "missing parser mapping for {name}"
            );
        }
    }

    #[test]
    fn parses_and_serializes_boosts() {
        let sample = r#"{
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Boosts": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Game.Data.InventoryItem, Grimoire]], mscorlib",
                "$values": [
                    {
                        "$type": "Grimoire.Game.Data.InventoryItem, Grimoire",
                        "ItemID": 27555,
                        "sName": "DAILY XP Boost! (1 hr)",
                        "sType": "ServerUse"
                    },
                    {
                        "$type": "Grimoire.Game.Data.InventoryItem, Grimoire",
                        "ItemID": 27556,
                        "sName": "Class Points Boost! (1 hr)"
                    }
                ]
            }
        }"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse boosts");
        assert_eq!(
            cfg.boosts,
            vec![
                BoostEntry {
                    id: 27555,
                    name: "DAILY XP Boost! (1 hr)".to_string(),
                },
                BoostEntry {
                    id: 27556,
                    name: "Class Points Boost! (1 hr)".to_string(),
                },
            ]
        );

        let serialized = cfg.to_gbot_json().expect("serialize boosts");
        let reparsed = BotConfig::from_gbot_json(&serialized).expect("reparse boosts");
        assert_eq!(reparsed.boosts, cfg.boosts);
    }

    #[test]
    fn parses_and_serializes_load_bot_and_return() {
        let sample = r#"{
            "$type": "Grimoire.Botting.Configuration, Grimoire",
            "Commands": {
                "$type": "System.Collections.Generic.List`1[[Grimoire.Botting.IBotCommand, Grimoire]], mscorlib",
                "$values": [
                    {
                        "$type": "Grimoire.Botting.Commands.Misc.CmdLoadBot, Grimoire",
                        "BotFileName": "06 - The lovers embrace.gbot",
                        "BotFilePath": "Bots\\Arcana\\06 - The lovers embrace.gbot",
                        "PassDropList": true,
                        "PassSkillPreset": true
                    },
                    {
                        "$type": "Grimoire.Botting.Commands.Misc.CmdReturn, Grimoire"
                    }
                ]
            }
        }"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse load bot and return");
        assert_eq!(cfg.commands.len(), 2);
        assert!(matches!(
            &cfg.commands[0],
            BotCommand::LoadBot {
                bot_file_name,
                bot_file_path,
                pass_drop_list: true,
                pass_skill_preset: true,
            } if bot_file_name == "06 - The lovers embrace.gbot"
                && bot_file_path == "Bots\\Arcana\\06 - The lovers embrace.gbot"
        ));
        assert!(matches!(cfg.commands[1], BotCommand::Return));

        let serialized = cfg.to_gbot_json().expect("serialize load bot and return");
        let reparsed = BotConfig::from_gbot_json(&serialized).expect("reparse load bot");
        assert_eq!(reparsed.commands.len(), 2);
        assert!(matches!(reparsed.commands[1], BotCommand::Return));
    }

    /// One representative command per type used by the classic
    /// `Lord of Order v2` script (41 distinct `$type`s, 3429 commands).
    #[test]
    fn parses_classic_lord_of_order_command_types() {
        let commands = [
            // (json, expected debug prefix)
            (r#"{"$type":"Grimoire.Botting.Commands.Quest.CmdAcceptQuest2, Grimoire","QuestID":"[QuestID]"}"#, "AcceptQuest2"),
            (r#"{"$type":"Grimoire.Botting.Commands.Item.CmdBankTransfer, Grimoire","ItemName":"[ItemDropName]","TransferFromBank":true}"#, "BankTransfer"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdBlank2, Grimoire","Text":""}"#, "Blank"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdBlank3, Grimoire","Text":"","R":220,"G":220,"B":220}"#, "Blank"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdBotDelay2, Grimoire","Delay":"10"}"#, "BotDelay"),
            (r#"{"$type":"Grimoire.Botting.Commands.Item.CmdBuy2, Grimoire","ShopId":"1221","ItemName":"Dreadrock Donation Receipt"}"#, "Buy"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdCellIsNot, Grimoire","Value1":"Enter","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdClientMessage, Grimoire","Messages":"hi","IsWarning":false}"#, "ClientMessage"),
            (r#"{"$type":"Grimoire.Botting.Commands.Quest.CmdCompleteQuest2, Grimoire","QuestID":"[QuestID]","ItemID":""}"#, "CompleteQuest2"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdDelay, Grimoire","Delay":500}"#, "Delay"),
            (r#"{"$type":"Grimoire.Botting.Commands.Item.CmdEquip, Grimoire","ItemName":"[PlayerClass1]"}"#, "Equip"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdFactionRankLessThan, Grimoire","Value1":"Chaos","Value2":"10"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdGoldLessThan, Grimoire","Value1":"[GoldCount]","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdGotoLabel, Grimoire","Label":"CHECK"}"#, "GotoLabel"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdInBank, Grimoire","Value1":"Item","Value2":"1"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdInInventory, Grimoire","Value1":"Item","Value2":"1"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdInTemp, Grimoire","Value1":"Item","Value2":"1"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdIndex, Grimoire","Type":1,"Index":19}"#, "Index"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdInt, Grimoire","Int":"goldfarm"}"#, "Int"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdIntIs, Grimoire","Value1":"goldfarm","Value2":"0"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Map.CmdJoin2, Grimoire","Map":"[MapName]","Room":"[Room No.]","Cell":"Enter","Pad":"Right"}"#, "Join2"),
            (r#"{"$type":"Grimoire.Botting.Commands.Combat.CmdKill, Grimoire","Monster":"[MonsterName]"}"#, "Kill"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdLabel, Grimoire","Name":"CHECK"}"#, "Label"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdMapIsNot, Grimoire","Value1":"[MapName]","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Map.CmdMoveToCell, Grimoire","Cell":"Enter","Pad":"Spawn"}"#, "MoveToCell"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdNotEquipped, Grimoire","Value1":"[PlayerClass1]","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdNotInInventory, Grimoire","Value1":"Item","Value2":"1"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdNotInTemp, Grimoire","Value1":"Item","Value2":"1"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdPacket2, Grimoire","Packet":"%xt%zm%getMapItem%1%8206%\\n","Delay":500}"#, "Packet2"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdQuestAvailable, Grimoire","Value1":"7980","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdQuestCompleted, Grimoire","Value1":"7980","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdQuestNotAvailable, Grimoire","Value1":"7980","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdQuestNotCompleted, Grimoire","Value1":"7980","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdQuestNotInProgress, Grimoire","Value1":"7980","Value2":""}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Quest.CmdQuestlist, Grimoire","QuestID":"7980"}"#, "AddQuestList"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdSetVar, Grimoire","Value1":"Room No.","Value2":"1e99"}"#, "SetVar"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdStopBotWithMessage, Grimoire","Message":"Quest done!"}"#, "StopWithMessage"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.CmdToggleProvoke, Grimoire","Type":1}"#, "Provoke"),
            (r#"{"$type":"Grimoire.Botting.Commands.Misc.Statements.CmdUpdateVar, Grimoire","Value1":"QuestID","Value2":"7165"}"#, "Statement"),
            (r#"{"$type":"Grimoire.Botting.Commands.Combat.CmdUseSkill2, Grimoire","Monster":"[MonsterName]","Skill":"1: Shackle","Index":"1","SafeHp":100,"SafeMp":100}"#, "UseSkill"),
            (r#"{"$type":"Grimoire.Botting.Commands.Item.CmdWhitelist, Grimoire","Item":"[ItemDropName]","State":3}"#, "Whitelist"),
        ];
        assert_eq!(commands.len(), 41);
        let values: Vec<&str> = commands.iter().map(|(json, _)| *json).collect();
        let sample = format!(
            r#"{{"Commands":{{"$values":[{}]}}}}"#,
            values.join(",")
        );
        let cfg = BotConfig::from_gbot_json(&sample).expect("parse classic types");
        assert_eq!(cfg.commands.len(), 41);
        for (cmd, (_, expected)) in cfg.commands.iter().zip(commands.iter()) {
            assert!(
                !matches!(cmd, BotCommand::Unknown { .. }),
                "unexpected Unknown for {expected}: {cmd:?}"
            );
            assert!(
                format!("{cmd:?}").starts_with(expected),
                "expected {expected}, got {cmd:?}"
            );
        }
        // Field-level checks for the classic variants.
        assert!(matches!(
            &cfg.commands[0],
            BotCommand::AcceptQuest2 { quest_id } if quest_id == "[QuestID]"
        ));
        assert!(matches!(
            &cfg.commands[5],
            BotCommand::Buy { shop_id: 1221, item_name, .. } if item_name == "Dreadrock Donation Receipt"
        ));
        assert!(matches!(
            &cfg.commands[20],
            BotCommand::Join2 { map, room, cell, pad }
                if map == "[MapName]" && room == "[Room No.]" && cell == "Enter" && pad == "Right"
        ));
        assert!(matches!(
            &cfg.commands[34],
            BotCommand::AddQuestList { quest_id: 7980, .. }
        ));
        assert!(matches!(
            &cfg.commands[37],
            BotCommand::Provoke { enabled: true }
        ));
        assert!(matches!(
            &cfg.commands[39],
            BotCommand::UseSkill { monster, index, .. }
                if monster == "[MonsterName]" && index == "1"
        ));
        assert!(matches!(
            &cfg.commands[40],
            BotCommand::Whitelist { item_name, add: true } if item_name == "[ItemDropName]"
        ));
        // Round-trip: classic variants serialize back to their classic $types.
        let exported = cfg.to_gbot_json().expect("serialize classic types");
        for classic in [
            "CmdJoin2",
            "CmdAcceptQuest2",
            "CmdCompleteQuest2",
            "CmdPacket2",
            "CmdBotDelay2",
            "CmdStopBotWithMessage",
        ] {
            assert!(exported.contains(classic), "missing {classic} in export");
        }
        let reparsed = BotConfig::from_gbot_json(&exported).expect("reparse classic types");
        assert_eq!(reparsed.commands.len(), 41);
        assert!(
            reparsed
                .commands
                .iter()
                .all(|c| !matches!(c, BotCommand::Unknown { .. }))
        );
    }

    #[test]
    fn toggle_provoke_type_zero_and_absent_mean_off() {
        let sample = r#"{"Commands":{"$values":[
            {"$type":"Grimoire.Botting.Commands.Misc.CmdToggleProvoke, Grimoire","Type":0},
            {"$type":"Grimoire.Botting.Commands.Misc.CmdToggleProvoke, Grimoire"},
            {"$type":"Grimoire.Botting.Commands.Misc.CmdProvoke, Grimoire"}
        ]}}"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse provoke");
        assert!(matches!(cfg.commands[0], BotCommand::Provoke { enabled: false }));
        assert!(matches!(cfg.commands[1], BotCommand::Provoke { enabled: false }));
        assert!(matches!(cfg.commands[2], BotCommand::Provoke { enabled: true }));
    }

    #[test]
    fn parses_all_bundled_bot_scripts_without_unknown() {
        let bots_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bots");
        let mut files = Vec::new();
        collect_gbot_files(&bots_dir, &mut files);
        files.sort();
        assert_eq!(files.len(), 77, "expected 68 bundled + 9 ultimate-party5 .gbot scripts");
        let mut total = 0usize;
        for file in &files {
            let raw = std::fs::read_to_string(file)
                .unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
            let cfg = BotConfig::from_gbot_json(&raw)
                .unwrap_or_else(|e| panic!("parse {}: {e}", file.display()));
            total += cfg.commands.len();
            let unknown: Vec<String> = cfg
                .commands
                .iter()
                .filter_map(|c| match c {
                    BotCommand::Unknown { type_name, .. } => Some(type_name.clone()),
                    _ => None,
                })
                .collect();
            assert!(
                unknown.is_empty(),
                "{} has unsupported commands: {unknown:?}",
                file.display()
            );
        }
        assert_eq!(total, 3137);
    }

    #[test]
    fn parses_all_grimoire_rev_li_command_types() {
        // Inventory from GentleGanku/GrimliteRev + jib-akbr/Grimlite-Li
        // sources (every `class Cmd*`), which together cover Grimoire
        // classic, Grimlite Rev, Grimlite Li, and Grimlite Ri scripts.
        const TYPES: &[&str] = &[
                    "CmdAcceptQuest",
                    "CmdAcceptQuest2",
                    "CmdAddQuestList",
                    "CmdAttack",
                    "CmdAvailableMonstersGreaterThan",
                    "CmdAvailableMonstersLessThan",
                    "CmdBackgroundPacket",
                    "CmdBackgroundPacket2",
                    "CmdBankList",
                    "CmdBankSwap",
                    "CmdBankTransfer",
                    "CmdBeep",
                    "CmdBlank",
                    "CmdBlank2",
                    "CmdBlank3",
                    "CmdBotDelay",
                    "CmdBotDelay2",
                    "CmdBuy",
                    "CmdBuy2",
                    "CmdBuyBack",
                    "CmdBuyByID",
                    "CmdBuyFast",
                    "CmdBuyFastByID",
                    "CmdCancelAutoAttack",
                    "CmdCancelTarget",
                    "CmdCellIs",
                    "CmdCellIsNot",
                    "CmdChange",
                    "CmdClearTemp",
                    "CmdClientMessage",
                    "CmdCompleteQuest",
                    "CmdCompleteQuest2",
                    "CmdDelay",
                    "CmdDelayedAnims",
                    "CmdEquip",
                    "CmdEquipSet",
                    "CmdEquipped",
                    "CmdFactionRankGreaterThan",
                    "CmdFactionRankLessThan",
                    "CmdFollow",
                    "CmdGetClassWithVar",
                    "CmdGetDrop",
                    "CmdGoldGreaterThan",
                    "CmdGoldLessThan",
                    "CmdGotoLabel",
                    "CmdGotoPlayer",
                    "CmdHasTarget",
                    "CmdHealthGreaterThan",
                    "CmdHealthLessThan",
                    "CmdHealthPercentageGreaterThan",
                    "CmdHealthPercentageLessThan",
                    "CmdInBank",
                    "CmdInBankOrInvent",
                    "CmdInCombat",
                    "CmdInHouse",
                    "CmdInInventory",
                    "CmdInTemp",
                    "CmdIndex",
                    "CmdInt",
                    "CmdInt2",
                    "CmdIntEqualInt",
                    "CmdIntGreaterThan",
                    "CmdIntIs",
                    "CmdIntIsNot",
                    "CmdIntLessThan",
                    "CmdIntNotEqualInt",
                    "CmdIsMaxStack",
                    "CmdIsMember",
                    "CmdIsNotMaxStack",
                    "CmdIsNotMember",
                    "CmdItemNotPickupable",
                    "CmdItemPickupable",
                    "CmdJoin",
                    "CmdJoin2",
                    "CmdKill",
                    "CmdKillFor",
                    "CmdKillMany",
                    "CmdLabel",
                    "CmdLevelGreaterThan",
                    "CmdLevelIs",
                    "CmdLevelLessThan",
                    "CmdListInInv",
                    "CmdLoad",
                    "CmdLoad2",
                    "CmdLoadBot",
                    "CmdLoadMapSwf",
                    "CmdLoadTravel",
                    "CmdLog",
                    "CmdLogout",
                    "CmdManaGreaterThan",
                    "CmdManaLessThan",
                    "CmdMapIs",
                    "CmdMapIsNot",
                    "CmdMapItem",
                    "CmdMapItem2",
                    "CmdMonsterHealthGreaterThan",
                    "CmdMonsterHealthLessThan",
                    "CmdMonsterInRoom",
                    "CmdMonsterNotInRoom",
                    "CmdMonstersGreaterThan",
                    "CmdMonstersLessThan",
                    "CmdMoveToCell",
                    "CmdMoveToCell2",
                    "CmdNameEquals",
                    "CmdNotEquipped",
                    "CmdNotHasTarget",
                    "CmdNotInBank",
                    "CmdNotInBankAndInvent",
                    "CmdNotInCombat",
                    "CmdNotInHouse",
                    "CmdNotInInventory",
                    "CmdNotInTemp",
                    "CmdPacket",
                    "CmdPacket2",
                    "CmdPacketDelay",
                    "CmdPacketSpammer",
                    "CmdPacketlist",
                    "CmdPacketlist2",
                    "CmdPing",
                    "CmdPlayerAuraEquals",
                    "CmdPlayerAuraGreaterThan",
                    "CmdPlayerAuraIsActive",
                    "CmdPlayerAuraIsNotActive",
                    "CmdPlayerAuraLessThan",
                    "CmdPlayerAuraStringValIs",
                    "CmdPlayerAuraStringValIsNot",
                    "CmdPlayerAuraValIs",
                    "CmdPlayerAuraValIsGreaterThan",
                    "CmdPlayerAuraValIsLessThan",
                    "CmdPlayerAuraValIsNot",
                    "CmdPlayerEquippedClass",
                    "CmdPlayerInCombat",
                    "CmdPlayerInMyCellGreaterThan",
                    "CmdPlayerInMyCellLessThan",
                    "CmdPlayerInRoom",
                    "CmdPlayerIsInCell",
                    "CmdPlayerIsInMyCell",
                    "CmdPlayerIsNotInCell",
                    "CmdPlayerIsNotInMyCell",
                    "CmdPlayerNotEquippedClass",
                    "CmdPlayerNotInCombat",
                    "CmdPlayerNotInRoom",
                    "CmdPlayersGreaterThan",
                    "CmdPlayersHPGreaterThan",
                    "CmdPlayersHPLessThan",
                    "CmdPlayersInCellGreaterThan",
                    "CmdPlayersInCellLessThan",
                    "CmdPlayersInMyCellGreaterThan",
                    "CmdPlayersInMyCellLessThan",
                    "CmdPlayersLessThan",
                    "CmdProvoke",
                    "CmdQuestAvailable",
                    "CmdQuestCompleted",
                    "CmdQuestHunt",
                    "CmdQuestInProgress",
                    "CmdQuestNotAvailable",
                    "CmdQuestNotCompleted",
                    "CmdQuestNotInProgress",
                    "CmdQuestlist",
                    "CmdRemoveQuestList",
                    "CmdRest",
                    "CmdRestart",
                    "CmdReturn",
                    "CmdSell",
                    "CmdSetClientLevel",
                    "CmdSetFPS",
                    "CmdSetSpawn",
                    "CmdSetVar",
                    "CmdShortHunt",
                    "CmdSkillIsAvailable",
                    "CmdSkillIsNotAvailable",
                    "CmdSkillSet",
                    "CmdSpecialAnims",
                    "CmdSpecialHandler",
                    "CmdStop",
                    "CmdStopBotWithMessage",
                    "CmdTargetAuraDuration",
                    "CmdTargetAuraEquals",
                    "CmdTargetAuraGreaterThan",
                    "CmdTargetAuraIsActive",
                    "CmdTargetAuraIsNotActive",
                    "CmdTargetAuraLessThan",
                    "CmdTargetAuraStringValIs",
                    "CmdTargetAuraStringValIsNot",
                    "CmdTargetAuraValIs",
                    "CmdTargetAuraValIsGreaterThan",
                    "CmdTargetAuraValIsLessThan",
                    "CmdTargetAuraValIsNot",
                    "CmdTargetHealthBetween",
                    "CmdTargetHealthGreaterThan",
                    "CmdTargetHealthLessThan",
                    "CmdTauntcycle",
                    "CmdToggleProvoke",
                    "CmdToggleProvokeInMap",
                    "CmdTravel",
                    "CmdUpdateVar",
                    "CmdUseBoost",
                    "CmdUseSkill",
                    "CmdUseSkill2",
                    "CmdVarEqualVar",
                    "CmdVarNotEqualVar",
                    "CmdVisibleMonstersGreaterThan",
                    "CmdVisibleMonstersLessThan",
                    "CmdWalk",
                    "CmdWhitelist",
                    "CmdYulgar",
        ];
        assert_eq!(TYPES.len(), 206);
        let commands: Vec<String> = TYPES
            .iter()
            .map(|t| format!(
                "{{ \"$type\": \"Grimoire.Botting.Commands.Misc.{t}, Grimoire\", \"Value1\": \"1\", \"Value2\": \"2\", \"Monster\": \"*\", \"ItemName\": \"Item\", \"Map\": \"yulgar\", \"Cell\": \"Enter\", \"Pad\": \"Spawn\", \"Packet\": \"%xt%\", \"Delay\": 500, \"Name\": \"x\", \"Text\": \"x\", \"Label\": \"x\", \"QuestID\": \"1\", \"ShopId\": \"1\", \"ItemId\": \"1\" }}"
            ))
            .collect();
        let sample = format!(
            "{{ \"Commands\": {{ \"$values\": [{}] }} }}",
            commands.join(",")
        );
        let analysis = BotConfig::analyze_gbot_json(&sample).expect("parse all types");
        assert_eq!(analysis.total, TYPES.len());
        assert_eq!(analysis.unknown, 0, "unknown: {:?}", analysis.unknown_types);
        // Round-trip through the serializer must stay parseable/known.
        let cfg = BotConfig::from_gbot_json(&sample).expect("parse");
        let exported = cfg.to_gbot_json().expect("serialize");
        let re = BotConfig::analyze_gbot_json(&exported).expect("reparse");
        assert_eq!(re.unknown, 0, "round-trip unknown: {:?}", re.unknown_types);
    }

    #[test]
    fn parses_cross_version_root_field_types() {
        // Li serializes RelogUponItemBuyFailure as string; older scripts
        // use numeric strings / 0-1 booleans. None may reject the script.
        let sample = r#"{
            "Commands": { "$values": [
                { "$type": "Grimoire.Botting.Commands.Map.CmdJoin2, Grimoire", "Map": "yulgar", "Room": "12345" }
            ] },
            "BotDelay": "250",
            "EnablePickup": 1,
            "AutoRelogin": "true",
            "RelogUponItemBuyFailure": "true",
            "EnableRejectAll": true,
            "RestHp": "30",
            "Server": "Yorumi"
        }"#;
        let cfg = BotConfig::from_gbot_json(sample).expect("parse cross-version root");
        assert_eq!(cfg.bot_delay, 250);
        assert!(cfg.enable_pickup);
        assert!(cfg.auto_relogin);
        assert!(cfg.relog_upon_item_buy_failure);
        assert!(cfg.enable_reject_all);
        assert_eq!(cfg.rest_hp, 30);
        assert_eq!(cfg.server, "Yorumi");
        let analysis = BotConfig::analyze_gbot_json(sample).expect("analyze");
        assert_eq!(analysis.version, "Grimlite Rev");
        assert_eq!(analysis.unknown, 0);
    }

    fn collect_gbot_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_gbot_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("gbot") {
                out.push(path);
            }
        }
    }

    #[test]
    fn resolves_windows_style_gbot_paths_cross_platform() {
        let cands = gbot_relative_candidates(r"..\Bots\Arcana\06 - Sub.gbot");
        assert_eq!(
            cands,
            vec![
                "Bots/Arcana/06 - Sub.gbot".to_string(),
                "Arcana/06 - Sub.gbot".to_string(),
            ]
        );
    }
}
