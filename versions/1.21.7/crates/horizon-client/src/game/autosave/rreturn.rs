use super::super::{
    Dim, ExperienceOrb, FallingBlock, Game, ItemEntity, Mob,
    commands::OtherEntity,
    dragon::{Crystal, Dragon},
    fishing,
    lan::LanHost,
    machines::HopperState,
};
use crate::game::{
    boats::Boat,
    minecarts::Minecart,
    tnt::PrimedTnt,
};
use crate::mod_api::WorldPhase;
use horizon_client_input::keymapping::KeyAction;
use crate::game::dragon::rreturn_dragon::{DragonExt, FightExt};
use crate::game::end::rreturn_end::EndExt;
use crate::game::fishing::rreturn_fishing::{GameFishingExt, HookExt};
use crate::game::potions::rreturn_potions::{PotionStateExt, ThrownPotionsSnapshot};
use crate::game::remote::rreturn_remote::RemoteExt;
use crate::game::stats::rreturn_stats::StatsExt;
use horizon_world::nbt::{self, Limits as NbtLimits, Tag};
use horizon_world::attachments::Attachments;
use horizon_client::{
    advancements::Progress,
    block_entity_anim::{BlockEntityAnims, ChestLid},
    blocks::Fluid,
    boss_overlay::BossOverlay,
    bossbar::BossBars,
    chunk::{Chunk, Section},
    command_storage::CommandStorage,
    containers::BlockEntity,
    cooldowns::Cooldowns,
    effects::{EffectInstance, PlayerEffects, SavedEffect},
    entities::{ArmorStand, Cushion, ItemFrame, Painting},
    fast_hash::FxHashMap,
    gamerules::GameRules,
    items::ItemStack,
    lan::guest::SavedBody,
    lang,
    mobs::Species,
    particles::Particle,
    raid::Raids,
    recipe_book::Settings as RecipeBookSettings,
    save::{encode_block_entity, item_from_nbt, read_dat, write_dat, Level},
    scoreboard::Scoreboard,
    sculk::WardenSpawnTracker,
    stopwatches::Stopwatches,
    world::{HealthRules, Weather},
    worldborder::WorldBorder,
};
use horizon_core::{
    geometry::{Direction, Vec3},
    position::{BlockPos, ChunkPos},
    random::{LegacyRandom, RandomSource},
    ticks::ChunkTicks,
};
use horizon_world::food::Difficulty;
use horizon_protocol::{
    packets::{
        play::{self, Clientbound as C},
        recipes,
    },
    text::literal,
};
use horizon_world::{
    compression::Compression,
    ground_support::GroundState,
    level::{BlockEventData, BlockId, MovingPiston, Ticks},
    piston_shape::MovingPistonState,
    registry::BlockStateId,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    fs::{self, File, OpenOptions},
    io::{Cursor, Read, Seek, SeekFrom, Write},
    ops::ControlFlow,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc, Mutex, OnceLock, RwLock,
    },
    time::Instant,
};

pub const LANG_EN_US_JSON: &str = "{\n  \"mod.rreturn.description\": \"Return by Death. Completely rewind the timeline and the world state to your last checkpoint upon death.\",\n  \"key.category.rreturn\": \"RReturn\",\n  \"key.rreturn.scrub\": \"Time Scrub (Rewind)\",\n  \"key.rreturn.save\": \"Create Checkpoint\",\n  \"key.rreturn.load\": \"Return to Checkpoint\",\n  \"key.rreturn.anchor_menu\": \"Key Player Menu\",\n  \"rreturn.setting.auto_save\": \"Auto-Save\",\n  \"rreturn.setting.auto_save.tooltip\": \"Automatically create checkpoints during gameplay\",\n  \"rreturn.setting.adaptive_mode\": \"Adaptive Mode\",\n  \"rreturn.setting.adaptive_mode.tooltip\": \"Smart auto-saving before threats, during combat, and after victory\",\n  \"rreturn.setting.fixed_interval_sec\": \"Fixed Interval (sec)\",\n  \"rreturn.setting.fixed_interval_sec.tooltip\": \"Save interval when adaptive mode is disabled\",\n  \"rreturn.setting.anchor_mode\": \"Key Player Mode\",\n  \"rreturn.setting.anchor_mode.tooltip\": \"Target player mode around which the timeline is built\",\n  \"rreturn.setting.rollback_cooldown_sec\": \"Rollback Cooldown (sec)\",\n  \"rreturn.setting.rollback_cooldown_sec.tooltip\": \"Minimum delay between consecutive rollbacks\",\n  \"rreturn.setting.save_on_boss_defeat\": \"Checkpoint on Boss Defeat\",\n  \"rreturn.setting.save_on_boss_defeat.tooltip\": \"Automatically lock in progress after defeating a boss\",\n  \"rreturn.setting.f3_loop_hitboxes\": \"F3 Loop Hitboxes\",\n  \"rreturn.setting.f3_loop_hitboxes.tooltip\": \"Display colored hitboxes when comparing timeline loops\",\n  \"rreturn.setting.logs\": \"File Logging\",\n  \"rreturn.setting.logs.tooltip\": \"Record detailed timeline events and benchmarks to logs/rreturn/rreturn.log\",\n  \"rreturn.setting.dev_mode\": \"Developer Mode\",\n  \"rreturn.setting.dev_mode.tooltip\": \"Enable debug commands without operator checks\",\n  \"rreturn.setting.scrub_enabled\": \"Time Scrub (Rewind)\",\n  \"rreturn.setting.scrub_enabled.tooltip\": \"Enable timeline history recording and interactive rewind (U key)\",\n  \"rreturn.mode.nearest\": \"Nearest Player\",\n  \"rreturn.mode.manual\": \"Fixed Anchor\",\n  \"rreturn.mode.loop\": \"Time Loop\",\n  \"rreturn.mode.adaptive\": \"Adaptive\",\n  \"gui.rreturn.anchor.no_permission\": \"[RReturn] You do not have permission to manage key players.\",\n  \"config.rreturn.anchorMode.fixed\": \"Single Player\",\n  \"config.rreturn.anchorMode.multi\": \"Multiple Key Players\",\n  \"config.rreturn.anchorMode.everyone\": \"All Players\",\n  \"config.rreturn.anchorMode.rotating\": \"Rotation\",\n  \"ui.rreturn.on\": \"ON\",\n  \"ui.rreturn.off\": \"OFF\",\n  \"ui.rreturn.auto_save\": \"Auto-Save: %s\",\n  \"ui.rreturn.adaptive_save\": \"Adaptive Save: %s\",\n  \"ui.rreturn.interval\": \"Auto-Save Interval: %s s\",\n  \"ui.rreturn.anchor_mode\": \"Key Player Mode: %s\",\n  \"ui.rreturn.cooldown_off\": \"Rollback Cooldown: Off\",\n  \"ui.rreturn.cooldown\": \"Rollback Cooldown: %s s\",\n  \"ui.rreturn.boss_save\": \"Checkpoint on Boss Defeat: %s\",\n  \"ui.rreturn.logs\": \"Logs: %s\",\n  \"ui.rreturn.f3_hitboxes\": \"F3 Loop Hitboxes: %s\",\n  \"ui.rreturn.dev_mode\": \"Developer Mode: %s\",\n  \"ui.rreturn.scrub\": \"Time Scrub: %s\",\n  \"command.rreturn.no_permission\": \"[RReturn] You do not have permission (enable cheats for manual control).\",\n  \"command.rreturn.set.success\": \"[RReturn] Checkpoint created successfully.\",\n  \"command.rreturn.set.failed\": \"[RReturn] Failed to create checkpoint (I/O error).\",\n  \"command.rreturn.load.success\": \"[RReturn] Timeline rolled back to checkpoint (tick=%s).\",\n  \"command.rreturn.load.failed\": \"[RReturn] Rollback aborted: No timeline origin found.\",\n  \"command.rreturn.set.slot_success\": \"[RReturn] Checkpoint saved to slot '%s' successfully.\",\n  \"command.rreturn.set.slot_failed\": \"[RReturn] Failed to save checkpoint to slot '%s' (I/O error).\",\n  \"command.rreturn.load.slot_success\": \"[RReturn] Timeline rolled back to slot '%s' (tick=%s).\",\n  \"command.rreturn.load.slot_failed\": \"[RReturn] Rollback aborted: No timeline origin found for slot '%s'.\",\n  \"command.rreturn.anchor.mode\": \"[RReturn] Key player mode: %s\",\n  \"command.rreturn.f3.status\": \"[RReturn] F3 loop hitboxes: %s\",\n  \"command.rreturn.dev.status\": \"[RReturn] Developer Mode: %s\",\n  \"command.rreturn.scrub.disabled\": \"[RReturn] Time Scrub is disabled in settings.\",\n  \"command.rreturn.scrub.status\": \"[RReturn] Time Scrub: %s\",\n  \"message.rreturn.scrub.commit\": \"[RReturn] Timeline successfully rewound by %s s.\",\n  \"message.rreturn.scrub.cancel\": \"[RReturn] Timeline rewind cancelled.\"\n}\n";
pub const LANG_RU_RU_JSON: &str = "{\n  \"mod.rreturn.description\": \"Посмертный возврат. Полностью откатывает время и состояние мира к последней точке сохранения при гибели.\",\n  \"key.category.rreturn\": \"RReturn\",\n  \"key.rreturn.scrub\": \"Управление временем\",\n  \"key.rreturn.save\": \"Создать точку сохранения\",\n  \"key.rreturn.load\": \"Вернуться к точке сохранения\",\n  \"key.rreturn.anchor_menu\": \"Меню ключевых игроков\",\n  \"rreturn.setting.auto_save\": \"Автосохранение\",\n  \"rreturn.setting.auto_save.tooltip\": \"Автоматически создавать точки сохранения во время игры\",\n  \"rreturn.setting.adaptive_mode\": \"Адаптивный режим\",\n  \"rreturn.setting.adaptive_mode.tooltip\": \"Интеллектуальное автосохранение перед опасностью, боем и после победы\",\n  \"rreturn.setting.fixed_interval_sec\": \"Фиксированный интервал (сек)\",\n  \"rreturn.setting.fixed_interval_sec.tooltip\": \"Периодичность сохранения при выключенном адаптивном режиме\",\n  \"rreturn.setting.anchor_mode\": \"Режим ключевого игрока\",\n  \"rreturn.setting.anchor_mode.tooltip\": \"Выбор игрока, вокруг которого строится временная шкала\",\n  \"rreturn.setting.rollback_cooldown_sec\": \"Перезарядка отката (сек)\",\n  \"rreturn.setting.rollback_cooldown_sec.tooltip\": \"Минимальная задержка между повторными откатами времени\",\n  \"rreturn.setting.save_on_boss_defeat\": \"Точка при победе над боссом\",\n  \"rreturn.setting.save_on_boss_defeat.tooltip\": \"Автоматически фиксировать прогресс после победы над боссом\",\n  \"rreturn.setting.f3_loop_hitboxes\": \"Подсветка петель F3+B\",\n  \"rreturn.setting.f3_loop_hitboxes.tooltip\": \"Отображение цветных хитбоксов при сравнении временных петель\",\n  \"rreturn.setting.logs\": \"Логирование в файл\",\n  \"rreturn.setting.logs.tooltip\": \"Запись детальных событий отката и бенчмарков в logs/rreturn/rreturn.log\",\n  \"rreturn.setting.dev_mode\": \"Режим разработчика\",\n  \"rreturn.setting.dev_mode.tooltip\": \"Разрешить отладочные команды без проверки оператора\",\n  \"rreturn.setting.scrub_enabled\": \"Управление временем\",\n  \"rreturn.setting.scrub_enabled.tooltip\": \"Включить запись временной шкалы и интерактивную перемотку времени (клавиша U)\",\n  \"rreturn.mode.nearest\": \"Ближайший игрок\",\n  \"rreturn.mode.manual\": \"Фиксированный якорь\",\n  \"rreturn.mode.loop\": \"Петля времени\",\n  \"rreturn.mode.adaptive\": \"Адаптивный\",\n  \"gui.rreturn.anchor.no_permission\": \"[RReturn] У вас нет прав оператора для управления ключевыми игроками.\",\n  \"config.rreturn.anchorMode.fixed\": \"Один игрок\",\n  \"config.rreturn.anchorMode.multi\": \"Несколько ключевых игроков\",\n  \"config.rreturn.anchorMode.everyone\": \"Все игроки\",\n  \"config.rreturn.anchorMode.rotating\": \"Циклическая смена\",\n  \"ui.rreturn.on\": \"ВКЛ\",\n  \"ui.rreturn.off\": \"ВЫКЛ\",\n  \"ui.rreturn.auto_save\": \"Автосохранение: %s\",\n  \"ui.rreturn.adaptive_save\": \"Адаптивное сохранение: %s\",\n  \"ui.rreturn.interval\": \"Интервал автосохранения: %s сек\",\n  \"ui.rreturn.anchor_mode\": \"Режим ключевого игрока: %s\",\n  \"ui.rreturn.cooldown_off\": \"Перезарядка отката: Выкл\",\n  \"ui.rreturn.cooldown\": \"Перезарядка отката: %s сек\",\n  \"ui.rreturn.boss_save\": \"Точка сохранения при победе над боссом: %s\",\n  \"ui.rreturn.logs\": \"Логи: %s\",\n  \"ui.rreturn.f3_hitboxes\": \"Подсветка петель F3+B: %s\",\n  \"ui.rreturn.dev_mode\": \"Режим разработчика: %s\",\n  \"ui.rreturn.scrub\": \"Управление временем: %s\",\n  \"command.rreturn.no_permission\": \"[RReturn] У вас нет прав оператора (включите читы в мире для ручного управления).\",\n  \"command.rreturn.set.success\": \"[RReturn] Точка сохранения успешно создана.\",\n  \"command.rreturn.set.failed\": \"[RReturn] Не удалось создать точку сохранения (ошибка записи на диск).\",\n  \"command.rreturn.load.success\": \"[RReturn] Мир возвращён к точке сохранения (тик=%s).\",\n  \"command.rreturn.load.failed\": \"[RReturn] Откат отменён: точка сохранения не найдена.\",\n  \"command.rreturn.set.slot_success\": \"[RReturn] Точка сохранения успешно записана в слот '%s'.\",\n  \"command.rreturn.set.slot_failed\": \"[RReturn] Не удалось сохранить точку сохранения в слот '%s' (ошибка записи на диск).\",\n  \"command.rreturn.load.slot_success\": \"[RReturn] Мир возвращён к слоту '%s' (тик=%s).\",\n  \"command.rreturn.load.slot_failed\": \"[RReturn] Откат отменён: точка сохранения для слота '%s' не найдена.\",\n  \"command.rreturn.anchor.mode\": \"[RReturn] Режим ключевого игрока: %s\",\n  \"command.rreturn.f3.status\": \"[RReturn] Подсветка петель F3+B: %s\",\n  \"command.rreturn.dev.status\": \"[RReturn] Режим разработчика: %s\",\n  \"command.rreturn.scrub.disabled\": \"[RReturn] Перемотка времени отключена в настройках.\",\n  \"command.rreturn.scrub.status\": \"[RReturn] Управление временем: %s\",\n  \"message.rreturn.scrub.commit\": \"[RReturn] Время успешно перемотано на %sс назад.\",\n  \"message.rreturn.scrub.cancel\": \"[RReturn] Перемотка времени отменена.\"\n}\n";


pub const MOD_ID: &str = "rreturn";
pub const MOD_VERSION: &str = env!("CARGO_PKG_VERSION");

static LANG_MAPS: OnceLock<(HashMap<String, String>, HashMap<String, String>)> = OnceLock::new();

fn lang_maps() -> &'static (HashMap<String, String>, HashMap<String, String>) {
    LANG_MAPS.get_or_init(|| {
        let en: HashMap<String, String> =
            serde_json::from_str(LANG_EN_US_JSON).unwrap_or_default();
        let ru: HashMap<String, String> =
            serde_json::from_str(LANG_RU_RU_JSON).unwrap_or_default();
        (en, ru)
    })
}

pub fn is_ru_locale() -> bool {
    lang::code().to_ascii_lowercase().starts_with("ru")
}

pub fn tr(key: &str) -> String {
    let (en, ru) = lang_maps();
    if is_ru_locale() {
        if let Some(val) = ru.get(key) {
            return val.clone();
        }
    }
    en.get(key).cloned().unwrap_or_else(|| key.to_owned())
}

pub fn tr_args(key: &str, args: &[&str]) -> String {
    let mut out = tr(key);
    for arg in args {
        if let Some(pos) = out.find("%s") {
            out.replace_range(pos..pos + 2, arg);
        }
    }
    out
}

pub fn is_valid_slot_name(name: &str) -> bool {
    let len = name.len();
    (1..=32).contains(&len)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[derive(Clone, Default)]
pub struct UnloadedChunkEntities {
    pub mobs: Vec<Mob>,
    pub dropped: Vec<ItemEntity>,
    pub orbs: Vec<ExperienceOrb>,
    pub projectiles: Vec<horizon_client::projectiles::Projectile>,
    pub boats: Vec<Boat>,
    pub carts: Vec<Minecart>,
    pub tnts: Vec<PrimedTnt>,
    pub falling: Vec<FallingBlock>,
    pub paintings: Vec<Painting>,
    pub item_frames: Vec<ItemFrame>,
    pub armor_stands: Vec<ArmorStand>,
    pub cushions: Vec<Cushion>,
    pub others: Vec<OtherEntity>,
    pub crystals: Vec<Crystal>,
    pub tridents: Vec<TridentSnapshot>,
    pub rockets: Vec<RocketSnapshot>,
    pub breath_clouds: Vec<BreathSnapshot>,
    pub fangs: Vec<super::super::fangs::Fangs>,
    pub ominous_spawners: Vec<(u32, Tag)>,
    pub persist_uuids: HashMap<u32, [i32; 4]>,
    pub persist_raw: HashMap<u32, Tag>,
    pub persist_passenger_slots: HashMap<u32, Vec<super::super::persist::PassengerSlot>>,
}

#[derive(Clone)]
pub struct UnloadedChunkRestore {
    pub dim: Dim,
    pub pos: (i32, i32),
    pub chunk: Option<Arc<Chunk>>,
    pub block_entities: Vec<((i32, i32, i32), BlockEntity)>,
    pub block_names: Vec<((i32, i32, i32), Tag)>,
    pub entities: UnloadedChunkEntities,
}

#[derive(Clone)]
pub enum RollbackOrigin<'a> {
    DiskSlot(&'a str),
    ScrubSnapshot {
        target_tick: i64,
        touched_unloaded: Vec<UnloadedChunkRestore>,
        future_region_files: Vec<PathBuf>,
    },
}

fn is_local_dev_allowed(game: &Game<'_>, requester: Option<u128>) -> bool {
    if game.remote.is_some() && game.integrated.is_none() {
        return false;
    }
    let is_local_or_owner = match (requester, &game.lan) {
        (None, _) => true,
        (Some(req), Some(host)) => host.owner.as_ref().is_some_and(|o| o.uuid == req),
        _ => false,
    };
    is_local_or_owner
        && (with_state(|st| st.dev_mode)
            || std::env::var_os("RRETURN_DEV").is_some_and(|v| v == "1" || v == "true"))
}

fn is_cheats_allowed_in_world(game: &Game<'_>) -> bool {
    if game.allow_commands() {
        return true;
    }
    if game.ui.registries.permission >= 2 {
        return true;
    }
    if let Some(srv) = &game.integrated {
        if srv
            .call(|s| s.allow_commands() || s.ui.registries.permission >= 2)
            .unwrap_or(false)
        {
            return true;
        }
    }
    if let Some(host) = &game.lan {
        if let Some(owner) = &host.owner {
            if host.hub.ops.get(&owner.uuid).copied().unwrap_or(0) >= 2 {
                return true;
            }
        }
    }
    false
}

pub fn has_cheat_permission(game: &Game<'_>, requester: Option<u128>) -> bool {
    if is_local_dev_allowed(game, requester) {
        return true;
    }
    if !is_cheats_allowed_in_world(game) {
        return false;
    }
    let Some(req) = requester else {
        return true;
    };
    if let Some(host) = &game.lan {
        if host.owner.as_ref().is_some_and(|o| o.uuid == req) {
            return true;
        }
        if host.hub.ops.get(&req).copied().unwrap_or(0) >= 2 {
            return true;
        }
        return host
            .hub
            .guests
            .iter()
            .find(|g| g.uuid == req)
            .is_some_and(|g| g.permission >= 2);
    }
    true
}

pub fn has_level_4_permission(game: &Game<'_>, requester: Option<u128>) -> bool {
    if is_local_dev_allowed(game, requester) {
        return true;
    }
    if !is_cheats_allowed_in_world(game) {
        return false;
    }
    let Some(req) = requester else {
        return true;
    };
    if let Some(host) = &game.lan {
        if host.owner.as_ref().is_some_and(|o| o.uuid == req) {
            return true;
        }
        if host.hub.ops.get(&req).copied().unwrap_or(0) >= 4 {
            return true;
        }
        return host
            .hub
            .guests
            .iter()
            .find(|g| g.uuid == req)
            .is_some_and(|g| g.permission >= 4);
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorMode {
    Fixed,
    Multi,
    Everyone,
    Rotating,
}

impl AnchorMode {
    pub fn id(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Multi => "multi",
            Self::Everyone => "everyone",
            Self::Rotating => "rotating",
        }
    }

    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Fixed => "config.rreturn.anchorMode.fixed",
            Self::Multi => "config.rreturn.anchorMode.multi",
            Self::Everyone => "config.rreturn.anchorMode.everyone",
            Self::Rotating => "config.rreturn.anchorMode.rotating",
        }
    }

    pub fn by_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "1" | "multi" => Self::Multi,
            "2" | "everyone" => Self::Everyone,
            "3" | "rotating" => Self::Rotating,
            _ => Self::Fixed,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fixed => Self::Multi,
            Self::Multi => Self::Everyone,
            Self::Everyone => Self::Rotating,
            Self::Rotating => Self::Fixed,
        }
    }
}

#[derive(Clone, Debug)]
pub struct AnchorSettings {
    pub mode: AnchorMode,
    pub rotation_seconds: i32,
    pub rollback_cooldown_seconds: i32,
    pub pinned: Vec<u128>,
}

impl Default for AnchorSettings {
    fn default() -> Self {
        Self {
            mode: AnchorMode::Fixed,
            rotation_seconds: 300,
            rollback_cooldown_seconds: 0,
            pinned: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct RollbackBenchmark {
    pub total_ms: f64,
    pub globals_ms: f64,
    pub blocks_ms: f64,
    pub containers_ms: f64,
    pub entities_ms: f64,
    pub player_ms: f64,
}

pub struct RReturnState {
    pub current_slot: String,
    pub auto_save: bool,
    pub adaptive_mode: bool,
    pub use_random_interval: bool,
    pub fixed_interval_sec: i32,
    pub random_min_sec: i32,
    pub random_max_sec: i32,
    pub adaptive_interval_sec: i32,
    pub min_save_gap_sec: i32,
    pub relax_time_sec: i32,
    pub post_combat_save_pct: i32,
    pub save_on_boss_defeat: bool,
    pub logs: bool,
    pub policy: RollbackPolicy,
    pub anchor: AnchorSettings,
    pub anchor_ids: HashSet<u128>,
    pub has_checkpoint: bool,
    pub last_save_tick: i64,
    pub current_interval_ticks: i64,
    pub last_rollback_tick: Option<i64>,
    pub last_boss_death_tick: i64,
    pub current_intensity: f64,
    pub peak_intensity: f64,
    pub relax_ticks: i32,
    pub pending_death_rollback: Option<u128>,
    pub pending_save_request: bool,
    pub pending_load_request: bool,
    pub last_benchmark: Option<RollbackBenchmark>,
    pub f3_loop_hitboxes: bool,
    pub dev_mode: bool,
    pub scrub_enabled: bool,
}

impl Default for RReturnState {
    fn default() -> Self {
        Self {
            current_slot: "default".to_owned(),
            auto_save: true,
            adaptive_mode: true,
            use_random_interval: false,
            fixed_interval_sec: 300,
            random_min_sec: 300,
            random_max_sec: 600,
            adaptive_interval_sec: 300,
            min_save_gap_sec: 30,
            relax_time_sec: 5,
            post_combat_save_pct: 70,
            save_on_boss_defeat: true,
            logs: false,
            scrub_enabled: false,
            policy: RollbackPolicy::default(),
            anchor: AnchorSettings::default(),
            anchor_ids: HashSet::new(),
            has_checkpoint: false,
            last_save_tick: 0,
            current_interval_ticks: 6000,
            last_rollback_tick: None,
            last_boss_death_tick: -9999,
            current_intensity: 0.0,
            peak_intensity: 0.0,
            relax_ticks: 0,
            pending_death_rollback: None,
            pending_save_request: false,
            pending_load_request: false,
            last_benchmark: None,
            f3_loop_hitboxes: true,
            dev_mode: std::env::var_os("RRETURN_DEV").is_some_and(|v| v == "1" || v == "true"),
        }
    }
}

static STATE: OnceLock<Mutex<RReturnState>> = OnceLock::new();

fn state_lock() -> &'static Mutex<RReturnState> {
    STATE.get_or_init(|| Mutex::new(RReturnState::default()))
}

pub fn with_state<R>(f: impl FnOnce(&RReturnState) -> R) -> R {
    let guard = state_lock().lock().unwrap_or_else(|e| e.into_inner());
    f(&guard)
}

pub fn with_state_mut<R>(f: impl FnOnce(&mut RReturnState) -> R) -> R {
    let mut guard = state_lock().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

pub fn mod_chat(game: &mut Game<'_>, msg: &str) {
    if with_state(|st| st.dev_mode) {
        game.native_chat(msg);
    }
}

pub fn raids_dat_path(world_root: &Path, dim: Dim) -> PathBuf {
    horizon_client::save::dimension_dir(world_root, dim.id())
        .join("data/minecraft/raids.dat")
}

pub fn fight_dat_path(world_root: &Path) -> PathBuf {
    horizon_client::save::dimension_dir(world_root, "minecraft:the_end")
        .join("data/minecraft/ender_dragon_fight.dat")
}

pub fn trader_dat_path(world_root: &Path) -> PathBuf {
    world_root.join("data/minecraft/wandering_trader.dat")
}

pub fn resolve_anchors(
    settings: &AnchorSettings,
    online: &[u128],
    game_time: i64,
    requester: Option<u128>,
) -> Vec<u128> {
    match settings.mode {
        AnchorMode::Fixed => {
            if let Some(req) = requester {
                vec![req]
            } else if !settings.pinned.is_empty() {
                settings.pinned.clone()
            } else if let Some(&first) = online.first() {
                vec![first]
            } else {
                Vec::new()
            }
        }
        AnchorMode::Multi => {
            if !settings.pinned.is_empty() {
                settings.pinned.clone()
            } else {
                online.to_vec()
            }
        }
        AnchorMode::Everyone => online.to_vec(),
        AnchorMode::Rotating => {
            if online.is_empty() {
                return Vec::new();
            }
            let rotation_ticks = i64::from(settings.rotation_seconds.max(5)) * 20;
            let index = ((game_time / rotation_ticks).max(0) as usize) % online.len();
            vec![online[index]]
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RollbackPolicy {
    pub blocks: bool,
    pub biomes: bool,
    pub block_entities: bool,
    pub block_ticks: bool,
    pub fluid_ticks: bool,
    pub block_events: bool,
    pub entities_presence: bool,
    pub dropped_items: bool,
    pub experience_orbs: bool,
    pub player_position: bool,
    pub player_motion: bool,
    pub player_health: bool,
    pub player_hunger: bool,
    pub player_experience: bool,
    pub player_inventory: bool,
    pub player_ender_chest: bool,
    pub player_potion_effects: bool,
    pub player_cooldowns: bool,
    pub player_abilities: bool,
    pub player_recipe_book: bool,
    pub player_spawn_point: bool,
    pub player_stats: bool,
    pub preserve_new_player_inventory: bool,
    pub world_time: bool,
    pub world_weather: bool,
    pub world_raids: bool,
    pub world_dragon_fight: bool,
    pub world_scoreboard: bool,
    pub world_level_rng: bool,
    pub world_difficulty: bool,
    pub world_spawn: bool,
    pub server_bossbars: bool,
    pub server_forced_chunks: bool,
    pub server_world_border: bool,
    pub server_game_rules: bool,
}

impl Default for RollbackPolicy {
    fn default() -> Self {
        Self {
            blocks: true,
            biomes: true,
            block_entities: true,
            block_ticks: true,
            fluid_ticks: true,
            block_events: true,
            entities_presence: true,
            dropped_items: true,
            experience_orbs: true,
            player_position: true,
            player_motion: true,
            player_health: true,
            player_hunger: true,
            player_experience: true,
            player_inventory: true,
            player_ender_chest: true,
            player_potion_effects: true,
            player_cooldowns: true,
            player_abilities: true,
            player_recipe_book: true,
            player_spawn_point: true,
            player_stats: true,
            preserve_new_player_inventory: false,
            world_time: true,
            world_weather: true,
            world_raids: true,
            world_dragon_fight: true,
            world_scoreboard: true,
            world_level_rng: true,
            world_difficulty: true,
            world_spawn: true,
            server_bossbars: true,
            server_forced_chunks: true,
            server_world_border: true,
            server_game_rules: true,
        }
    }
}

impl RollbackPolicy {
    pub fn to_json(&self) -> serde_json::Value {
        let mut map = serde_json::Map::with_capacity(35);
        for (key, val) in [
            ("blocks", self.blocks),
            ("biomes", self.biomes),
            ("block_entities", self.block_entities),
            ("block_ticks", self.block_ticks),
            ("fluid_ticks", self.fluid_ticks),
            ("block_events", self.block_events),
            ("entities_presence", self.entities_presence),
            ("dropped_items", self.dropped_items),
            ("experience_orbs", self.experience_orbs),
            ("player_position", self.player_position),
            ("player_motion", self.player_motion),
            ("player_health", self.player_health),
            ("player_hunger", self.player_hunger),
            ("player_experience", self.player_experience),
            ("player_inventory", self.player_inventory),
            ("player_ender_chest", self.player_ender_chest),
            ("player_potion_effects", self.player_potion_effects),
            ("player_cooldowns", self.player_cooldowns),
            ("player_abilities", self.player_abilities),
            ("player_recipe_book", self.player_recipe_book),
            ("player_spawn_point", self.player_spawn_point),
            ("player_stats", self.player_stats),
            (
                "preserve_new_player_inventory",
                self.preserve_new_player_inventory,
            ),
            ("world_time", self.world_time),
            ("world_weather", self.world_weather),
            ("world_raids", self.world_raids),
            ("world_dragon_fight", self.world_dragon_fight),
            ("world_scoreboard", self.world_scoreboard),
            ("world_level_rng", self.world_level_rng),
            ("world_difficulty", self.world_difficulty),
            ("world_spawn", self.world_spawn),
            ("server_bossbars", self.server_bossbars),
            ("server_forced_chunks", self.server_forced_chunks),
            ("server_world_border", self.server_world_border),
            ("server_game_rules", self.server_game_rules),
        ] {
            map.insert(key.to_owned(), serde_json::Value::Bool(val));
        }
        serde_json::Value::Object(map)
    }

    pub fn set_field(&mut self, key: &str, val: bool) -> bool {
        let norm = key.trim().to_ascii_lowercase().replace('.', "_");
        match norm.as_str() {
            "blocks" => self.blocks = val,
            "biomes" => self.biomes = val,
            "block_entities" => self.block_entities = val,
            "block_ticks" => self.block_ticks = val,
            "fluid_ticks" => self.fluid_ticks = val,
            "block_events" => self.block_events = val,
            "entities_presence" | "entities" => self.entities_presence = val,
            "dropped_items" => self.dropped_items = val,
            "experience_orbs" => self.experience_orbs = val,
            "player_position" | "position" => self.player_position = val,
            "player_motion" | "motion" => self.player_motion = val,
            "player_health" | "health" => self.player_health = val,
            "player_hunger" | "hunger" => self.player_hunger = val,
            "player_experience" | "experience" | "xp" => self.player_experience = val,
            "player_inventory" | "inventory" => self.player_inventory = val,
            "player_ender_chest" | "ender_chest" => self.player_ender_chest = val,
            "player_potion_effects" | "effects" => self.player_potion_effects = val,
            "player_cooldowns" | "cooldowns" => self.player_cooldowns = val,
            "player_abilities" | "abilities" => self.player_abilities = val,
            "player_recipe_book" | "recipe_book" => self.player_recipe_book = val,
            "player_spawn_point" | "spawn_point" => self.player_spawn_point = val,
            "player_stats" | "stats" => self.player_stats = val,
            "preserve_new_player_inventory" => self.preserve_new_player_inventory = val,
            "world_time" | "time" => self.world_time = val,
            "world_weather" | "weather" => self.world_weather = val,
            "world_raids" | "raids" => self.world_raids = val,
            "world_dragon_fight" | "dragon_fight" => self.world_dragon_fight = val,
            "world_scoreboard" | "scoreboard" => self.world_scoreboard = val,
            "world_level_rng" | "level_rng" | "rng" => self.world_level_rng = val,
            "world_difficulty" | "difficulty" => self.world_difficulty = val,
            "world_spawn" | "spawn" => self.world_spawn = val,
            "server_bossbars" | "bossbars" => self.server_bossbars = val,
            "server_forced_chunks" | "forced_chunks" => self.server_forced_chunks = val,
            "server_world_border" | "world_border" | "border" => self.server_world_border = val,
            "server_game_rules" | "game_rules" | "rules" => self.server_game_rules = val,
            _ => return false,
        }
        true
    }
}


#[derive(Clone, Debug)]
pub struct DragonSnapshot {
    pub id: u32,
    pub tag: Tag,
}

impl DragonSnapshot {
    pub fn from_live(d: &Dragon) -> Self {
        Self {
            id: d.id,
            tag: d.rreturn_pack(),
        }
    }

    pub fn to_live(&self, seed: i64) -> Option<Dragon> {
        Dragon::rreturn_unpack(&self.tag, seed)
    }
}

#[derive(Clone)]
pub struct BreathSnapshot {
    pub id: u32,
    pub nbt: Tag,
    pub at: [f64; 3],
    pub radius: f32,
    pub age: i32,
    pub duration: i32,
    pub from_dragon: bool,
    pub potion_none: bool,
    pub victims: Vec<(super::super::potions::Victim, i32)>,
}

#[derive(Clone)]
pub struct GuestSnapshot {
    pub uuid: u128,
    pub dimension: String,
    pub position: [f64; 3],
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub head_yaw: f32,
    pub on_ground: bool,
    pub ground: GroundState,
    pub game_mode: i32,
    pub previous_game_mode: Option<i32>,
    pub flying: bool,
    pub flying_speed: f32,
    pub allow_flight: bool,
    pub sprinting: bool,
    pub sneaking: bool,
    pub fall_flying: bool,
    pub sleeping: bool,
    pub shoulders: [Option<i32>; 2],
    pub living_flags: i8,
    pub stuck: (i32, i32),
    pub bed: Option<[i32; 3]>,
    pub sleep_timer: u32,
    pub vehicle: Option<u32>,
    pub vehicle_order: u64,
    pub vehicle_good: Option<[f64; 3]>,
    pub spawn: Option<[f64; 3]>,
    pub respawn_elsewhere: Option<(String, [i32; 3], f32, bool)>,
    pub last_death: Option<(String, [i32; 3])>,
    pub health: f32,
    pub absorption: f32,
    pub food: i32,
    pub saturation: f32,
    pub exhaustion: f32,
    pub food_timer: i32,
    pub fire_ticks: i32,
    pub air: i32,
    pub ticks_frozen: i32,
    pub fall_distance: f64,
    pub xp_level: i32,
    pub xp_progress: f32,
    pub xp_total: i32,
    pub xp_seed: i32,
    pub inventory: Vec<Option<ItemStack>>,
    pub armor: [Option<ItemStack>; 4],
    pub offhand: Option<ItemStack>,
    pub carried: Option<ItemStack>,
    pub ender_items: Vec<Option<ItemStack>>,
    pub selected: usize,
    pub craft_grid: [Option<ItemStack>; 4],
    pub craft_result: Option<ItemStack>,
    pub effects: Vec<EffectInstance>,
    pub effects_tick_count: i32,
    pub effects_changes: u32,
    pub shield_cooldown: u32,
    pub cooldowns: Cooldowns,
    pub recipe_book: RecipeBookSettings,
    pub advancements: Progress,
    pub stats: BTreeMap<String, BTreeMap<String, i32>>,
    pub seen_credits: bool,
    pub post_effects: Vec<String>,
    pub attachments: horizon_world::attachments::Attachments,
    pub saved: Option<Tag>,
    pub hook: Option<HookSnapshot>,
    pub motion: Option<horizon_client::motion::PlayerMotion>,
}

#[derive(Clone, Copy, Debug)]
pub struct DiskMobRuntime {
    pub age: u32,
    pub invulnerable: i32,
    pub last_hurt: f32,
    pub swell: i32,
    pub previous_swell: i32,
    pub ambient_timer: i32,
    pub rng_state: u64,
    pub anger: i32,
    pub anger_end: i64,
    pub anger_stamp: Option<(i32, u32)>,
    pub counter: i32,
    pub counter2: i32,
    pub anim_ticks: i32,
    pub egg_time: i32,
    pub flag: bool,
    pub flag2: bool,
    pub vector: [f64; 3],
    pub ints: [i32; 6],
    pub body_adopted: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DiskItemRuntime {
    pub ticks: u32,
    pub bob_offset: f32,
    pub rng_state: u64,
}

#[derive(Clone, Debug)]
pub struct HookSnapshot {
    pub id: u32,
    pub position: [f64; 3],
    pub previous: [f64; 3],
    pub velocity: [f64; 3],
    pub rng_state: u64,
    pub nibble: i32,
    pub time_until_lured: i32,
    pub time_until_hooked: i32,
    pub fish_angle: f32,
    pub open_water: bool,
    pub state_bobbing: bool,
}

pub fn extract_active_cooldowns(cooldowns: &Cooldowns) -> Vec<(Arc<str>, i32)> {
    let mut cl = cooldowns.clone();
    let mut out = Vec::new();
    let mut ticks = 0i32;
    while !cl.is_empty() && ticks < 72_000 {
        ticks += 1;
        for group in cl.tick() {
            out.push((group, ticks));
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct TridentSnapshot {
    pub join: horizon_client::join_seq::JoinSeq,
    pub id: u32,
    pub nbt: Tag,
    pub previous: Vec3,
    pub in_ground_time: u32,
    pub no_physics: bool,
    pub owner: u32,
    pub guest: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct RocketSnapshot {
    pub id: u32,
    pub nbt: Tag,
    pub attached: bool,
    pub guest: Option<u32>,
    pub owner: Option<horizon_client::mobs::Who>,
    pub attached_to: Option<u32>,
}

#[derive(Clone)]
pub struct LevelSnapshot {
    pub chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
    pub block_entities: HashMap<(i32, i32, i32), BlockEntity>,
    pub block_names: FxHashMap<(i32, i32, i32), Tag>,
    pub be_attachments: Vec<((i32, i32, i32), Attachments)>,
    pub world_attachments: Attachments,
    pub chest_openers: Vec<((i32, i32, i32), (i32, f64))>,
    pub border: WorldBorder,
    pub shulker_anims: Vec<([i32; 3], horizon_client::block_entity_anim::Shulker)>,
    pub gateway_anims: Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)>,
    pub fangs: Vec<super::super::fangs::Fangs>,
    pub ominous_spawners: Vec<(u32, Tag)>,
    pub portals_entities: HashMap<u32, horizon_client::nether_portal::PortalState>,
    pub lectern_pulses: Vec<((i32, i32, i32), i32)>,
    pub lid_openers: HashMap<(i32, i32, i32), i32>,
    pub inhabited: FxHashMap<(i32, i32), i64>,
    pub end_clock: i64,
    pub random: LegacyRandom,
    pub forced_chunks: HashSet<(i32, i32)>,
    pub chunk_ticks: HashMap<(i32, i32), (ChunkTicks, ChunkTicks)>,
    pub random_tick_value: i32,
    pub comparator_outputs: HashMap<BlockPos, i32>,
    pub torch_toggles: Vec<(BlockPos, i64)>,
    pub moving_pistons: Vec<(BlockPos, MovingPiston)>,
    pub piston_pushes: Vec<(BlockPos, MovingPiston, f32)>,
    pub block_events: Vec<BlockEventData>,
    pub hoppers: HashMap<(i32, i32, i32), HopperState>,
    pub mobs: horizon_client::join_seq::JoinList<Mob>,
    pub dropped: horizon_client::join_seq::JoinList<ItemEntity>,
    pub orbs: horizon_client::join_seq::JoinList<ExperienceOrb>,
    pub projectiles: horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>,
    pub boats: horizon_client::join_seq::JoinList<Boat>,
    pub carts: horizon_client::join_seq::JoinList<Minecart>,
    pub tnts: horizon_client::join_seq::JoinList<PrimedTnt>,
    pub falling: horizon_client::join_seq::JoinList<FallingBlock>,
    pub paintings: Vec<Painting>,
    pub item_frames: Vec<ItemFrame>,
    pub armor_stands: horizon_client::join_seq::JoinList<ArmorStand>,
    pub cushions: Vec<Cushion>,
    pub others: Vec<OtherEntity>,
    pub crystals: Vec<Crystal>,
    pub dragon: Option<DragonSnapshot>,
    pub tridents: Vec<TridentSnapshot>,
    pub rockets: Vec<RocketSnapshot>,
    pub breath_clouds: Vec<BreathSnapshot>,
    pub thrown_potions: ThrownPotionsSnapshot,
    pub knot_ids: HashMap<[i32; 3], u32>,
    pub persist_uuids: HashMap<u32, [i32; 4]>,
    pub persist_raw: HashMap<u32, Tag>,
    pub persist_passenger_slots: HashMap<u32, Vec<super::super::persist::PassengerSlot>>,
    pub raids_dat: Option<Vec<u8>>,
    pub raids_mem: Option<Raids>,
    pub last_hurt_by_player: HashMap<u32, snapshots::PlayerCredit>,
    pub love_cause: HashMap<u32, Option<u32>>,
}

#[derive(Clone)]
pub struct TimelineSnapshot {
    pub anchor_ids: HashSet<u128>,
    pub policy: RollbackPolicy,
    pub game_time: i64,
    pub day_time: i64,
    pub weather: Weather,
    pub health_rules: HealthRules,
    pub rules: GameRules,
    pub border: WorldBorder,
    pub bossbars: Tag,
    pub sculk_tracker: WardenSpawnTracker,
    pub sculk_darkness: (f32, f32),
    pub dragon_fight_dat: Option<Vec<u8>>,
    pub fight_tag: Option<Tag>,
    pub trader_dat: Option<Vec<u8>>,
    pub trader_tag: Option<Tag>,
    pub rand_sequences: horizon_client::random_sequences::RandomSequences,
    pub region_files: HashSet<PathBuf>,
    pub difficulty: u8,
    pub difficulty_locked: bool,
    pub clock_rate: f32,
    pub clock_frozen: bool,
    pub time_rate: f32,
    pub time_partial: f32,
    pub time_paused: bool,
    pub command_clocks: BTreeMap<String, (i64, super::super::chat::WorldClock)>,
    pub world_spawn: Option<[i32; 3]>,
    pub world_spawn_angle: [f32; 2],
    pub next_entity: u32,
    pub ticked_entities_through: u32,
    pub ordered_announced: horizon_client::join_seq::JoinSeq,
    pub cat_tick: i32,
    pub phantom_tick: i32,
    pub player_extra: Option<Tag>,
    pub shoulder_time: HashMap<[i32; 4], i64>,
    pub fangs: Vec<super::super::fangs::Fangs>,
    pub ominous_spawners: Vec<(u32, Tag)>,
    pub portals_entities: HashMap<u32, horizon_client::nether_portal::PortalState>,
    pub end_gateway_cooldowns: HashMap<u32, i32>,
    pub lectern_pulses: Vec<((i32, i32, i32), i32)>,
    pub player_beds: Vec<(Dim, [i32; 3])>,
    pub sleep_seen: (i64, i64),
    pub lead_killers: HashMap<u32, (u128, Dim)>,
    pub lid_openers: HashMap<(i32, i32, i32), i32>,
    pub entity_attachments: FxHashMap<u32, Attachments>,
    pub player_attachments: horizon_world::attachments::Attachments,
    pub guest_attachments: HashMap<u128, Attachments>,
    pub scheduled_events: Vec<super::super::functions::Scheduled>,
    pub scoreboard: Scoreboard,
    pub command_storage: Option<CommandStorage>,
    pub stopwatches_elapsed: Option<BTreeMap<String, i64>>,
    pub sound_seed_state: Option<u64>,
    pub cmd_post_effects: Vec<String>,
    pub guests: HashMap<u128, GuestSnapshot>,
    pub offline_player_data: HashMap<PathBuf, Vec<u8>>,
    pub levels: HashMap<Dim, LevelSnapshot>,
    pub mob_players: FxHashMap<u32, u32>,
    pub disk_restored: bool,
    pub client_using: Option<(usize, u32)>,
    pub client_use_duration: i32,
    pub client_use_ticks_set: bool,
    pub client_crossbow_sounds: [bool; 2],
}

#[derive(Clone)]
pub struct ClientBlockSnapshot {
    pub dim: Dim,
    pub chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
}

static CLIENT_SNAPSHOT: OnceLock<RwLock<Option<ClientBlockSnapshot>>> = OnceLock::new();
static CLIENT_SLOTS: OnceLock<RwLock<FxHashMap<String, ClientBlockSnapshot>>> = OnceLock::new();

fn client_snapshot_lock() -> &'static RwLock<Option<ClientBlockSnapshot>> {
    CLIENT_SNAPSHOT.get_or_init(|| RwLock::new(None))
}

fn client_slots_lock() -> &'static RwLock<FxHashMap<String, ClientBlockSnapshot>> {
    CLIENT_SLOTS.get_or_init(|| RwLock::new(FxHashMap::default()))
}

pub fn get_client_snapshot_clone() -> Option<ClientBlockSnapshot> {
    client_snapshot_lock().read().ok()?.clone()
}

pub fn set_client_snapshot(snap: Option<ClientBlockSnapshot>) {
    if let Ok(mut lock) = client_snapshot_lock().write() {
        *lock = snap;
    }
}

pub fn get_client_slot_snapshot_clone(slot: &str) -> Option<ClientBlockSnapshot> {
    if slot == "default" {
        return get_client_snapshot_clone();
    }
    client_slots_lock().read().ok()?.get(slot).cloned()
}

pub fn set_client_slot_snapshot(slot: &str, snap: ClientBlockSnapshot) {
    if slot == "default" {
        set_client_snapshot(Some(snap));
        return;
    }
    if let Ok(mut lock) = client_slots_lock().write() {
        lock.insert(slot.to_owned(), snap);
    }
}


pub static ROLLBACK_EPOCH: AtomicU64 = AtomicU64::new(0);

pub fn bump_rollback_epoch() {
    ROLLBACK_EPOCH.fetch_add(1, Ordering::SeqCst);
}

pub fn get_rollback_epoch() -> u64 {
    ROLLBACK_EPOCH.load(Ordering::SeqCst)
}

std::thread_local! {
    static CLIENT_LAST_EPOCH: RefCell<u64> = const { RefCell::new(0) };
}

pub fn sync_client_epoch() {
    CLIENT_LAST_EPOCH.with(|cell| *cell.borrow_mut() = get_rollback_epoch());
}

pub fn client_epoch_needs_sync() -> bool {
    let current_epoch = get_rollback_epoch();
    CLIENT_LAST_EPOCH.with(|cell| {
        let mut last = cell.borrow_mut();
        if *last != current_epoch {
            *last = current_epoch;
            true
        } else {
            false
        }
    })
}

pub fn clear_client_snapshots() {
    set_client_snapshot(None);
    if let Ok(mut lock) = client_slots_lock().write() {
        lock.clear();
    }
}

std::thread_local! {
    pub static SNAPSHOT: RefCell<Option<Arc<TimelineSnapshot>>> = const { RefCell::new(None) };
    pub static SLOTS: RefCell<HashMap<String, Arc<TimelineSnapshot>>> = RefCell::new(HashMap::new());
}

pub fn get_snapshot_clone() -> Option<Arc<TimelineSnapshot>> {
    SNAPSHOT.with(|cell| cell.borrow().as_ref().map(Arc::clone))
}

pub fn set_snapshot(snap: Option<Arc<TimelineSnapshot>>) {
    SNAPSHOT.with(|cell| *cell.borrow_mut() = snap);
}

pub fn clear_snapshot() {
    SNAPSHOT.with(|cell| *cell.borrow_mut() = None);
}

pub fn clear_all_slots() {
    clear_snapshot();
    SLOTS.with(|cell| cell.borrow_mut().clear());
}

pub fn get_slot_snapshot_clone(slot: &str) -> Option<Arc<TimelineSnapshot>> {
    if slot == "default" {
        return get_snapshot_clone();
    }
    SLOTS.with(|cell| cell.borrow().get(slot).map(Arc::clone))
}

pub fn set_slot_snapshot(slot: &str, snap: Arc<TimelineSnapshot>) {
    if slot == "default" {
        set_snapshot(Some(snap));
        return;
    }
    SLOTS.with(|cell| {
        cell.borrow_mut().insert(slot.to_owned(), snap);
    });
}

pub fn list_memory_slots() -> Vec<String> {
    SLOTS.with(|cell| cell.borrow().keys().cloned().collect())
}

pub fn delete_slot_snapshot(slot: &str) -> bool {
    if slot == "default" {
        let existed = SNAPSHOT.with(|cell| cell.borrow().is_some());
        clear_snapshot();
        return existed;
    }
    SLOTS.with(|cell| cell.borrow_mut().remove(slot).is_some())
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    FlushSave = 0,
    HydrateSnapshot = 1,
    RestoreDiskFiles = 2,
    SaveDirStreaming = 3,
    PlayersOnline = 4,
    ServerGlobals = 5,
    Bosses = 6,
    FutureMca = 7,
    ChunkBlocks = 8,
    ChunkBeLoad = 9,
    SpawnNbt = 10,
    ClientSnapUpdate = 11,
    CapturePlayers = 12,
    CaptureGlobals = 13,
    CaptureRaids = 14,
    CaptureWorldState = 15,
    CaptureChunks = 16,
}

const PHASE_COUNT: usize = 17;

#[derive(Clone, Debug)]
pub struct BenchmarkData {
    pub open: bool,
    pub title: String,
    pub start_time: Option<Instant>,
    pub start_tick: i64,
    pub nanos: [u64; PHASE_COUNT],
    pub counts: [u32; PHASE_COUNT],
    pub blocks_changed: usize,
    pub chunks: usize,
    pub mobs: usize,
    pub players: usize,
    pub last_report: String,
}

impl Default for BenchmarkData {
    fn default() -> Self {
        Self {
            open: false,
            title: String::new(),
            start_time: None,
            start_tick: 0,
            nanos: [0; PHASE_COUNT],
            counts: [0; PHASE_COUNT],
            blocks_changed: 0,
            chunks: 0,
            mobs: 0,
            players: 0,
            last_report: String::new(),
        }
    }
}

std::thread_local! {
    static BENCHMARK: RefCell<BenchmarkData> = RefCell::new(BenchmarkData::default());
}

pub fn bench_begin(title: &str, current_tick: i64) {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        b.open = true;
        b.title = title.to_owned();
        b.start_time = Some(Instant::now());
        b.start_tick = current_tick;
        b.nanos = [0; PHASE_COUNT];
        b.counts = [0; PHASE_COUNT];
        b.blocks_changed = 0;
        b.chunks = 0;
        b.mobs = 0;
        b.players = 0;
    });
}

pub fn bench_accum(phase: Phase, phase_start: Instant) {
    let elapsed = phase_start.elapsed().as_nanos() as u64;
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.open {
            let idx = phase as usize;
            if idx < PHASE_COUNT {
                b.nanos[idx] += elapsed;
                b.counts[idx] += 1;
            }
        }
    });
}

pub fn bench_add_blocks_changed(n: usize) {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.open {
            b.blocks_changed += n;
        }
    });
}

pub fn bench_add_chunks(n: usize) {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.open {
            b.chunks += n;
        }
    });
}

pub fn bench_add_mobs(n: usize) {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.open {
            b.mobs += n;
        }
    });
}

pub fn bench_add_players(n: usize) {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.open {
            b.players += n;
        }
    });
}

pub fn bench_end_and_log() -> String {
    BENCHMARK.with(|cell| {
        let mut b = cell.borrow_mut();
        if !b.open {
            return b.last_report.clone();
        }
        b.open = false;

        let total_nanos = b.start_time.map_or(0, |t| t.elapsed().as_nanos() as u64);
        let is_rollback = b.title.starts_with("ROLLBACK");

        let top_level = if is_rollback {
            &[
                Phase::FlushSave,
                Phase::HydrateSnapshot,
                Phase::RestoreDiskFiles,
                Phase::SaveDirStreaming,
                Phase::PlayersOnline,
                Phase::ServerGlobals,
                Phase::Bosses,
                Phase::FutureMca,
                Phase::ChunkBlocks,
                Phase::ChunkBeLoad,
                Phase::SpawnNbt,
                Phase::ClientSnapUpdate,
            ][..]
        } else {
            &[
                Phase::CapturePlayers,
                Phase::CaptureGlobals,
                Phase::CaptureRaids,
                Phase::CaptureWorldState,
                Phase::CaptureChunks,
            ][..]
        };

        let work_nanos: u64 = top_level.iter().map(|&p| b.nanos[p as usize]).sum();

        let mut out = String::with_capacity(1024);
        out.push_str(&format!(
            "[RReturn][Benchmark] === {}: {:.2} ms (wall) | work {:.2} ms ===",
            b.title,
            total_nanos as f64 / 1_000_000.0,
            work_nanos as f64 / 1_000_000.0
        ));

        let nanos = b.nanos;
        let get_ms = |p: Phase| nanos[p as usize] as f64 / 1_000_000.0;
        let sum_ms = |phases: &[Phase]| -> f64 {
            phases
                .iter()
                .map(|&p| nanos[p as usize] as f64 / 1_000_000.0)
                .sum()
        };

        if is_rollback {
            let disk_init = sum_ms(&[
                Phase::FlushSave,
                Phase::HydrateSnapshot,
                Phase::RestoreDiskFiles,
                Phase::SaveDirStreaming,
            ]);
            if disk_init > 0.0 {
                out.push_str(&format!("\n|-- Disk & Snapshot Init: {:.2} ms", disk_init));
                let fs_ms = get_ms(Phase::FlushSave);
                if fs_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- Flush & Save Live: {:.2} ms", fs_ms));
                }
                let hyd_ms = get_ms(Phase::HydrateSnapshot);
                if hyd_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- Hydrate Snapshot: {:.2} ms", hyd_ms));
                }
                let disk_ms = get_ms(Phase::RestoreDiskFiles);
                if disk_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- Restore Disk Files: {:.2} ms", disk_ms));
                }
                let st_ms = get_ms(Phase::SaveDirStreaming);
                if st_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- SaveDir & Streaming: {:.2} ms", st_ms));
                }
            }

            let players_work = get_ms(Phase::PlayersOnline);
            if players_work > 0.0 || b.players > 0 {
                out.push_str(&format!("\n|-- Players ({}): {:.2} ms", b.players, players_work));
            }

            let world = sum_ms(&[Phase::ServerGlobals, Phase::Bosses, Phase::FutureMca]);
            if world > 0.0 {
                out.push_str(&format!("\n|-- World & Globals: {:.2} ms", world));
                let sg = get_ms(Phase::ServerGlobals);
                if sg > 0.0 {
                    out.push_str(&format!("\n|   |-- ServerGlobals: {:.2} ms", sg));
                }
                let b_ms = get_ms(Phase::Bosses);
                if b_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- Bosses & Sculk: {:.2} ms", b_ms));
                }
                let mca_ms = get_ms(Phase::FutureMca);
                if mca_ms > 0.0 {
                    out.push_str(&format!("\n|   |-- Clean Future MCA: {:.2} ms", mca_ms));
                }
            }

            let chunk_sum = sum_ms(&[Phase::ChunkBlocks, Phase::ChunkBeLoad]);
            if chunk_sum > 0.0 || b.chunks > 0 {
                out.push_str(&format!(
                    "\n|-- Chunks ({}, blocks changed {}): {:.2} ms",
                    b.chunks, b.blocks_changed, chunk_sum
                ));
                let cb = get_ms(Phase::ChunkBlocks);
                if cb > 0.0 {
                    out.push_str(&format!("\n|   |-- Blocks: {:.2} ms", cb));
                }
                let bel = get_ms(Phase::ChunkBeLoad);
                if bel > 0.0 {
                    out.push_str(&format!("\n|   |-- Block Entities: {:.2} ms", bel));
                }
            }

            let entity_sum = get_ms(Phase::SpawnNbt);
            if entity_sum > 0.0 || b.mobs > 0 {
                out.push_str(&format!("\n|-- Entities ({}): {:.2} ms", b.mobs, entity_sum));
            }

            let cs_ms = get_ms(Phase::ClientSnapUpdate);
            if cs_ms > 0.0 {
                out.push_str(&format!("\n|-- Client Snap Update: {:.2} ms", cs_ms));
            }
        } else {
            out.push_str(&format!(
                "\n|-- Globals: {:.2} ms",
                get_ms(Phase::CaptureGlobals)
            ));
            out.push_str(&format!(
                "\n|-- Raids & Dragon: {:.2} ms",
                get_ms(Phase::CaptureRaids)
            ));
            out.push_str(&format!(
                "\n|-- World State: {:.2} ms",
                get_ms(Phase::CaptureWorldState)
            ));
            out.push_str(&format!(
                "\n|-- Chunks ({}): {:.2} ms",
                b.chunks,
                get_ms(Phase::CaptureChunks)
            ));
        }

        b.last_report = out.clone();
        out
    })
}

pub fn append_to_rreturn_log(world_root: &std::path::Path, text: &str) {

    if let Some(instance_dir) = world_root.parent().and_then(|p| p.parent()) {
        let logs_dir = instance_dir.join("logs").join("rreturn");
        let _ = std::fs::create_dir_all(&logs_dir);
        let log_file = logs_dir.join("rreturn.log");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_file) {
            let _ = writeln!(f, "{}", text);
        }
    }

    let world_logs_dir = world_root.join("logs").join("rreturn");
    let _ = std::fs::create_dir_all(&world_logs_dir);
    let world_log = world_logs_dir.join("benchmark.log");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(world_log) {
        let _ = writeln!(f, "{}", text);
    }
}


pub fn is_guest_safe(game: &Game<'_>, g: &horizon_client::lan::guest::Guest) -> bool {
    if !g.placed || g.dead || g.health <= 1.0 {
        return false;
    }
    if g.effects.list.iter().any(|e| e.id == "levitation") {
        return false;
    }
    let (fire_ticks, fall_distance) = match g.motion.as_deref() {
        Some(m) => (m.fire_ticks, m.fall_distance as f32),
        None => (0, 0.0),
    };
    if fire_ticks > 0 {
        return false;
    }
    let bx = g.position[0].floor() as i32;
    let by = g.position[1].floor() as i32;
    let bz = g.position[2].floor() as i32;
    let facts = game.res.facts();
    let here_fluid = facts.get(game.world.block(bx, by, bz)).fluid;
    if here_fluid == Fluid::Lava {
        return false;
    }
    let pos_vec = Vec3::new(g.position[0], g.position[1], g.position[2]);
    let imminent_tnt = game
        .tnts
        .iter()
        .any(|t| t.fuse <= 60 && t.position.distance_squared(pos_vec) <= 64.0);
    let imminent_creeper = game.mobs.iter().any(|m| {
        m.alive()
            && m.species() == Species::Creeper
            && (m.extra.counter > 0 || m.extra.flag)
            && m.position.distance_squared(pos_vec) <= 49.0
    });
    if imminent_tnt || imminent_creeper {
        return false;
    }
    if !g.on_ground && !g.flying && !g.creative() && !g.spectator() {
        let min_y = game.world.shape.min_y;
        let mut probe_y = by;
        let mut found_ground = false;
        let mut expected_damage = 0.0f32;
        for _ in 0..256 {
            probe_y -= 1;
            if probe_y < min_y {
                break;
            }
            let st = game.world.block(bx, probe_y, bz);
            let f = facts.get(st);
            if facts.is_air(st) && f.fluid == Fluid::None {
                continue;
            }
            if f.fluid == Fluid::Lava {
                return false;
            }
            found_ground = true;
            if f.fluid == Fluid::None {
                let total_fall = fall_distance + (g.position[1] as f32 - probe_y as f32);
                expected_damage = total_fall - 3.0;
            }
            break;
        }
        if !found_ground || expected_damage >= g.health {
            return false;
        }
    }
    true
}

pub fn pack_pos(x: i32, y: i32, z: i32) -> i64 {
    ((x as i64 & 0x3FF_FFFF) << 38) | ((z as i64 & 0x3FF_FFFF) << 12) | (y as i64 & 0xFFF)
}

pub fn unpack_pos(packed: i64) -> (i32, i32, i32) {
    let x = (packed >> 38) as i32;
    let z = ((packed << 26) >> 38) as i32;
    let y = ((packed << 52) >> 52) as i32;
    (x, y, z)
}

pub fn flood_escape_space(
    game: &Game<'_>,
    start: [i32; 3],
    blocked: Option<&HashSet<i64>>,
    allow_drops: bool,
) -> (usize, usize) {
    const MAX_VISITED: usize = 200;
    const MAX_DIST: i32 = 6;
    const DX: [i32; 4] = [0, 0, -1, 1];
    const DZ: [i32; 4] = [-1, 1, 0, 0];

    let min_dy = if allow_drops { -3 } else { -2 };
    let facts = game.res.facts();
    let mut visited = HashSet::with_capacity(MAX_VISITED);
    let mut queue = VecDeque::with_capacity(MAX_VISITED);
    let start_long = pack_pos(start[0], start[1], start[2]);
    visited.insert(start_long);
    queue.push_back(start_long);
    let mut cliffs = 0usize;

    while let Some(curr) = queue.pop_front() {
        if visited.len() >= MAX_VISITED {
            break;
        }
        let (cx, cy, cz) = unpack_pos(curr);
        for dir in 0..4 {
            let nx = cx + DX[dir];
            let nz = cz + DZ[dir];
            let mut target = None;
            let mut is_cliff = false;
            for dy in (min_dy..=1).rev() {
                let ny = cy + dy;
                let st_f = facts.get(game.world.block(nx, ny, nz));
                let fl_f = facts.get(game.world.block(nx, ny - 1, nz));
                let state_blocks = st_f.full_collision || st_f.legacy_solid;
                let floor_blocks = fl_f.full_collision || fl_f.legacy_solid;
                let floor_fluid = fl_f.fluid != Fluid::None;
                let floor_lava = fl_f.fluid == Fluid::Lava;
                let standable = if allow_drops {
                    floor_blocks || floor_fluid
                } else {
                    floor_blocks
                };
                if !state_blocks && standable {
                    target = Some((nx, ny, nz));
                    if allow_drops && (dy <= min_dy || floor_lava) {
                        is_cliff = true;
                    }
                    break;
                }
            }
            if is_cliff {
                cliffs += 1;
            }
            let Some((tx, ty, tz)) = target else {
                continue;
            };
            let t_long = pack_pos(tx, ty, tz);
            if visited.contains(&t_long) {
                continue;
            }
            if blocked.is_some_and(|b| b.contains(&t_long)) {
                continue;
            }
            let dist = (tx - start[0]).abs() + (ty - start[1]).abs() + (tz - start[2]).abs();
            if dist <= MAX_DIST {
                visited.insert(t_long);
                queue.push_back(t_long);
            }
        }
    }
    (visited.len(), cliffs)
}

pub fn calculate_guest_threat(game: &Game<'_>, g: &horizon_client::lan::guest::Guest) -> f64 {
    if !is_guest_safe(game, g) {
        return -1.0;
    }
    let hp_pct = (g.health / 20.0).clamp(0.0, 1.0);
    let mut env_threat = f64::from(1.0 - hp_pct) * 60.0;
    if g.food < 6 {
        env_threat += 15.0;
    }
    let air = g.motion.as_deref().map_or(300, |m| m.air);
    if air < 150 {
        let air_pct = air as f32 / 300.0;
        env_threat += f64::from(0.5 - air_pct) * 80.0;
    }
    if g.effects
        .list
        .iter()
        .any(|e| matches!(e.id, "poison" | "wither"))
    {
        env_threat += 40.0;
    }

    let p_vec = Vec3::new(g.position[0], g.position[1], g.position[2]);
    let mut mobs_tracking = 0;
    let mut mobs_attacking = 0;
    let mut mob_cells = HashSet::new();
    for m in &game.mobs {
        if !m.alive() || !m.hostile() {
            continue;
        }
        let d2 = m.position.distance_squared(p_vec);
        if d2 > 256.0 {
            continue;
        }
        if m.ai.target.is_some() || d2 < 16.0 {
            mobs_tracking += 1;
            if d2 < 9.0 || m.ai.aggressive {
                mobs_attacking += 1;
            }
            let mx = m.position.x.floor() as i32;
            let my = m.position.y.floor() as i32;
            let mz = m.position.z.floor() as i32;
            mob_cells.insert(pack_pos(mx, my, mz));
        }
    }

    let mob_threat = (f64::from(mobs_tracking) * 5.0 + f64::from(mobs_attacking) * 25.0).min(60.0);
    if mob_threat == 0.0 {
        env_threat *= 0.5;
    }
    let mut total_threat = (env_threat + mob_threat).min(100.0);
    if mobs_tracking > 0 {
        let start = [
            g.position[0].floor() as i32,
            g.position[1].floor() as i32,
            g.position[2].floor() as i32,
        ];
        let (free_space, cliffs) = flood_escape_space(game, start, None, true);
        let (safe_space, _) = flood_escape_space(game, start, Some(&mob_cells), false);
        if free_space > 0 {
            let cornered = 1.0 - (safe_space as f64 / free_space as f64);
            total_threat = (total_threat + cornered * 15.0 + (cliffs.min(4) as f64) * 2.5).min(100.0);
        }
    }
    total_threat
}

pub fn tick_autosave_on_server(game: &mut Game<'_>) {
    let now = game.world.game_time;

    let (auto_save, adaptive_mode, has_checkpoint) =
        with_state(|st| (st.auto_save, st.adaptive_mode, st.has_checkpoint));
    if auto_save && !has_checkpoint && !game.world.chunks.is_empty() {
        let initial_player = game.lan.as_ref().and_then(|h| {
            h.hub
                .guests
                .iter()
                .find(|g| g.placed && is_guest_safe(game, g))
                .map(|g| g.uuid)
        });
        if let Some(uuid) = initial_player {
            if create_checkpoint_on_server(game, Some(uuid)) {
                with_state_mut(|st| {
                    st.current_interval_ticks = if st.use_random_interval {
                        let min = st.random_min_sec.max(5);
                        let max = st.random_max_sec.max(min + 1);
                        let mut rng = LegacyRandom::new(now);
                        let extra = rng.next_int_bound((max - min) + 1).unwrap_or(0);
                        i64::from(min + extra) * 20
                    } else {
                        i64::from(st.fixed_interval_sec.max(5)) * 20
                    };
                });
                if with_state(|st| st.logs) {
                    log::info!("[RReturn] Initial checkpoint created on player join.");
                }
            }
            return;
        }
    }

    let boss_just_died = game.dragon.as_ref().is_some_and(|d| d.death_time == 1)
        || game.mobs.iter().any(|m| {
            m.species() == Species::Wither && !m.alive() && m.death_time == 1
        });
    if boss_just_died {
        let should_boss_save = with_state_mut(|st| {
            if st.save_on_boss_defeat && now - st.last_boss_death_tick > 100 {
                st.last_boss_death_tick = now;
                true
            } else {
                false
            }
        });
        if should_boss_save {
            let safe = game
                .lan
                .as_ref()
                .is_some_and(|h| h.hub.guests.iter().any(|g| is_guest_safe(game, g)));
            if safe {
                if create_checkpoint_on_server(game, None) && with_state(|st| st.logs) {
                    log::info!("[RReturn] Boss defeat checkpoint created.");
                }
                return;
            }
        }
    }

    if !auto_save {
        return;
    }

    if !adaptive_mode {
        let due = with_state(|st| now - st.last_save_tick >= st.current_interval_ticks.max(100));
        if !due {
            return;
        }
        let all_anchors_safe = game.lan.as_ref().is_some_and(|host| {
            let online: Vec<u128> = host
                .hub
                .guests
                .iter()
                .filter(|g| g.placed)
                .map(|g| g.uuid)
                .collect();
            let anchors = with_state(|st| resolve_anchors(&st.anchor, &online, now, None));
            let mut count = 0usize;
            for g in host
                .hub
                .guests
                .iter()
                .filter(|g| g.placed && anchors.contains(&g.uuid))
            {
                count += 1;
                if !is_guest_safe(game, g) {
                    return false;
                }
            }
            count > 0
        });
        if all_anchors_safe && create_checkpoint_on_server(game, None) {
            with_state_mut(|st| {
                st.current_interval_ticks = if st.use_random_interval {
                    let min = st.random_min_sec.max(5);
                    let max = st.random_max_sec.max(min + 1);
                    let mut rng = LegacyRandom::new(now);
                    let extra = rng.next_int_bound((max - min) + 1).unwrap_or(0);
                    i64::from(min + extra) * 20
                } else {
                    i64::from(st.fixed_interval_sec.max(5)) * 20
                };
            });
            if with_state(|st| st.logs) {
                log::info!("[RReturn] Auto-saved checkpoint.");
            }
        }
        return;
    }

    let Some(host) = &game.lan else {
        return;
    };
    let online: Vec<u128> = host
        .hub
        .guests
        .iter()
        .filter(|g| g.placed)
        .map(|g| g.uuid)
        .collect();
    let anchors = with_state(|st| resolve_anchors(&st.anchor, &online, now, None));
    let mut max_threat = 0.0f64;
    let mut any_anchor_here = false;
    for g in host
        .hub
        .guests
        .iter()
        .filter(|g| g.placed && anchors.contains(&g.uuid) && g.dimension == game.dim.id())
    {
        any_anchor_here = true;
        let threat = calculate_guest_threat(game, g);
        if threat < 0.0 {
            with_state_mut(|st| st.relax_ticks = 0);
            return;
        }
        if threat > max_threat {
            max_threat = threat;
        }
    }
    if !any_anchor_here {
        return;
    }

    let mut rng = LegacyRandom::new(now ^ 0x5DEECE66D);
    let rand_f = rng.next_float();
    let should_save = with_state_mut(|st| {
        let since_last = now - st.last_save_tick;
        if max_threat > st.current_intensity {
            st.current_intensity += (max_threat - st.current_intensity) * 0.2;
            st.relax_ticks = 0;
        } else {
            st.current_intensity -= (st.current_intensity - max_threat) * 0.02;
        }
        if st.current_intensity > st.peak_intensity {
            st.peak_intensity = st.current_intensity;
        }

        let relax_req = (st.relax_time_sec * 20).max(20);
        let min_gap = (i64::from(st.min_save_gap_sec) * 20).max(100);
        let chance = st.post_combat_save_pct as f32 / 100.0;

        let mut trigger = false;
        if st.peak_intensity > 35.0 {
            if st.current_intensity < st.peak_intensity * 0.5 && max_threat <= 20.0 {
                st.relax_ticks += 1;
                if st.relax_ticks > relax_req {
                    if rand_f < chance {
                        trigger = true;
                    } else {
                        st.peak_intensity = 0.0;
                        st.current_intensity = 0.0;
                        st.relax_ticks = 0;
                    }
                }
            } else {
                st.relax_ticks = 0;
            }
        } else {
            let tranquil_ticks = i64::from(st.adaptive_interval_sec.max(60)) * 20;
            if since_last >= tranquil_ticks && max_threat <= 10.0 {
                trigger = true;
            }
        }
        trigger && since_last > min_gap
    });

    if should_save && create_checkpoint_on_server(game, None) && with_state(|st| st.logs) {
        log::info!("[RReturn] Adaptive checkpoint created.");
    }
}


pub fn snapshot_stopwatches_elapsed(sw: &Stopwatches) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    for id in sw.ids() {
        if let Some(secs) = sw.elapsed_seconds(&id) {
            out.insert(id, (secs * 1000.0).round() as i64);
        }
    }
    out
}

pub fn restore_stopwatches_elapsed(
    world_root: &Path,
    elapsed: &BTreeMap<String, i64>,
) -> Stopwatches {
    if elapsed.is_empty() {
        return Stopwatches::default();
    }
    let tmp_root = world_root.join("rreturn").join(".scrub_sw_tmp");
    let dat_path = tmp_root.join("data/minecraft/stopwatches.dat");
    if let Some(parent) = dat_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let map: horizon_world::nbt::Compound = elapsed
        .iter()
        .map(|(k, &ms)| (k.as_str().into(), Tag::Long(ms)))
        .collect();
    let tag = Tag::compound([
        ("data", Tag::compound([("stopwatches", Tag::Compound(map))])),
        ("DataVersion", Tag::Int(horizon_core::version::DATA_VERSION)),
    ]);
    let restored = if write_dat(&dat_path, tag).is_ok() {
        Stopwatches::load(&tmp_root)
    } else {
        Stopwatches::default()
    };
    let _ = fs::remove_dir_all(&tmp_root);
    restored
}

pub fn capture_chunk_ticks(
    chunks: &FxHashMap<(i32, i32), Arc<Chunk>>,
    ticks: &Ticks,
) -> HashMap<(i32, i32), (ChunkTicks, ChunkTicks)> {
    let mut out = HashMap::new();
    for &(cx, cz) in chunks.keys() {
        let cpos = ChunkPos::new(cx, cz);
        let b = ticks.blocks.chunk(cpos);
        let f = ticks.fluids.chunk(cpos);
        if b.is_some_and(|t| !t.positions.is_empty()) || f.is_some_and(|t| !t.positions.is_empty())
        {
            out.insert(
                (cx, cz),
                (
                    b.cloned().unwrap_or_default(),
                    f.cloned().unwrap_or_default(),
                ),
            );
        }
    }
    out
}

pub fn try_backup_offline_files(world_root: &Path) -> std::io::Result<HashMap<PathBuf, Vec<u8>>> {
    let mut map = HashMap::new();
    fn walk_dir(dir: &Path, map: &mut HashMap<PathBuf, Vec<u8>>) -> std::io::Result<()> {
        if !dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                walk_dir(&p, map)?;
            } else if p.is_file() {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                if ext == "dat" || ext == "json" {
                    let bytes = fs::read(&p)?;
                    map.insert(p, bytes);
                }
            }
        }
        Ok(())
    }
    walk_dir(&world_root.join("data"), &mut map)?;
    walk_dir(&world_root.join("dimensions"), &mut map)?;
    walk_dir(&world_root.join("players"), &mut map)?;
    walk_dir(&world_root.join("generated"), &mut map)?;
    Ok(map)
}

pub fn backup_offline_files(world_root: &Path) -> HashMap<PathBuf, Vec<u8>> {
    try_backup_offline_files(world_root).unwrap_or_default()
}

pub fn capture_level_snapshot(game: &Game<'_>, dim: Dim) -> LevelSnapshot {
    capture_level_snapshot_opts(game, dim, true)
}

pub fn capture_level_snapshot_in_memory(game: &Game<'_>, dim: Dim) -> LevelSnapshot {
    capture_level_snapshot_opts(game, dim, false)
}

fn capture_level_snapshot_opts(game: &Game<'_>, dim: Dim, read_disk_raids: bool) -> LevelSnapshot {
    let t_ch_0 = std::time::Instant::now();
    let raids_dat = if read_disk_raids {
        fs::read(raids_dat_path(&game.world_root, dim)).ok()
    } else {
        None
    };
    let raids_mem = Some(game.raiding.raids.clone());
    let chunks_map: FxHashMap<(i32, i32), Arc<Chunk>> = (&*game.world.chunks).clone();
    let mut be_attachments = Vec::new();
    for &(cx, cz) in chunks_map.keys() {
        be_attachments.extend(game.world.block_entities.chunk_attachments(cx, cz));
    }
    let chunk_ticks = capture_chunk_ticks(&chunks_map, &game.block_ticks);
    let t_ch = t_ch_0.elapsed();

    let t_ent_0 = std::time::Instant::now();
    let registry = game.pack.assets.registry;
    let tridents = game
        .tridents
        .iter()
        .map(|t| {
            let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&t.id);
            TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            }
        })
        .collect();
    let rockets = game
        .rockets
        .iter()
        .map(|r| {
            let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&r.id);
            RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            }
        })
        .collect();
    let breath_clouds = game
        .breath_clouds
        .iter()
        .map(|c| {
            let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&c.id);
            BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            }
        })
        .collect();
    LevelSnapshot {
        chunks: chunks_map,
        block_entities: (&*game.world.block_entities).clone(),
        block_names: game.world.block_names.clone(),
        be_attachments,
        world_attachments: game.world.attachments.clone(),
        chest_openers: game
            .world
            .chest_openers
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect(),
        border: game.border.clone(),
        shulker_anims: game
            .be_anims
            .shulkers
            .iter()
            .map(|(&k, v)| (k, v.clone()))
            .collect(),
        gateway_anims: game
            .be_anims
            .gateway_servers
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect(),
        fangs: game.fangs.list.clone(),
        ominous_spawners: game
            .ominous_spawners
            .iter()
            .map(|s| {
                (
                    s.id,
                    horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                        &s.item,
                        Vec3::new(s.position[0], s.position[1], s.position[2]),
                        s.spawn_item_after,
                        s.uuid,
                        s.raw.as_deref(),
                    ),
                )
            })
            .collect(),
        portals_entities: game.portals.entities.clone(),
        lectern_pulses: game.lectern_pulses.clone(),
        lid_openers: game.lid_openers.clone(),
        inhabited: game.world.inhabited.clone(),
        end_clock: game.world.end_clock,
        random: game.world.random.clone(),
        forced_chunks: game.streaming.forced.clone(),
        chunk_ticks,
        random_tick_value: game.block_ticks.random_tick_value,
        comparator_outputs: game.block_ticks.comparator_outputs.clone(),
        torch_toggles: game.block_ticks.torch_toggles.clone(),
        moving_pistons: game.block_ticks.moving_pistons.clone(),
        piston_pushes: game.block_ticks.piston_pushes.clone(),
        block_events: game.block_ticks.block_events.clone(),
        hoppers: game.hoppers.clone(),
        mobs: {
            let t_mb_0 = std::time::Instant::now();
            let mb = game.mobs.clone();
            let t_mb = t_mb_0.elapsed();
            let t_ent = t_ent_0.elapsed();
            record_raw_capture_sub_perf(
                t_ch.as_micros() as u64,
                t_mb.as_micros() as u64,
                t_ent.as_micros() as u64,
            );
            mb
        },
        dropped: game.dropped.clone(),
        orbs: game.orbs.clone(),
        projectiles: game.creatures.projectiles.clone(),
        boats: game.boats.clone(),
        carts: game.carts.clone(),
        tnts: game.tnts.clone(),
        falling: game.falling.clone(),
        paintings: game.paintings.clone(),
        item_frames: game.item_frames.clone(),
        armor_stands: game.armor_stands.clone(),
        cushions: game.cushions.clone(),
        others: game.others.clone(),
        crystals: game.crystals.clone(),
        dragon: game.dragon.as_ref().map(DragonSnapshot::from_live),
        tridents,
        rockets,
        breath_clouds,
        thrown_potions: game.potions.rreturn_capture_thrown(),
        knot_ids: game.knot_ids.clone(),
        persist_uuids: game.persist.uuids.clone(),
        persist_raw: game.persist.raw.clone(),
        persist_passenger_slots: game.persist.passenger_slots.clone(),
        raids_dat,
        raids_mem,
        last_hurt_by_player: snapshots::hurt_by_player_from_game(game),
        love_cause: game.love_cause.clone(),
    }
}

pub fn capture_parked_snapshot(
    game: &Game<'_>,
    dim: Dim,
    p: &crate::game::levels::Parked,
) -> LevelSnapshot {
    capture_parked_snapshot_opts(game, dim, p, true)
}

pub fn capture_parked_snapshot_in_memory(
    game: &Game<'_>,
    dim: Dim,
    p: &crate::game::levels::Parked,
) -> LevelSnapshot {
    capture_parked_snapshot_opts(game, dim, p, false)
}

fn capture_parked_snapshot_opts(
    game: &Game<'_>,
    dim: Dim,
    p: &crate::game::levels::Parked,
    read_disk_raids: bool,
) -> LevelSnapshot {
    let raids_dat = if read_disk_raids {
        fs::read(raids_dat_path(&game.world_root, dim)).ok()
    } else {
        None
    };
    let raids_mem = Some(p.raiding.raids.clone());
    let chunks_map: FxHashMap<(i32, i32), Arc<Chunk>> = (&*p.world.chunks).clone();
    let mut be_attachments = Vec::new();
    for &(cx, cz) in chunks_map.keys() {
        be_attachments.extend(p.world.block_entities.chunk_attachments(cx, cz));
    }
    let chunk_ticks = capture_chunk_ticks(&chunks_map, &p.block_ticks);
    let registry = game.pack.assets.registry;
    let tridents = p
        .tridents
        .iter()
        .map(|t| {
            let uuid = p.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&t.id);
            TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            }
        })
        .collect();
    let rockets = p
        .rockets
        .iter()
        .map(|r| {
            let uuid = p.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&r.id);
            RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            }
        })
        .collect();
    let breath_clouds = p
        .breath_clouds
        .iter()
        .map(|c| {
            let uuid = p.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&c.id);
            BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            }
        })
        .collect();
    LevelSnapshot {
        chunks: chunks_map,
        block_entities: (&*p.world.block_entities).clone(),
        block_names: p.world.block_names.clone(),
        be_attachments,
        world_attachments: p.world.attachments.clone(),
        chest_openers: p
            .world
            .chest_openers
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect(),
        border: p.border.clone(),
        shulker_anims: p
            .anims
            .shulkers
            .iter()
            .map(|(&k, v)| (k, v.clone()))
            .collect(),
        gateway_anims: p
            .anims
            .gateway_servers
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect(),
        fangs: p.fangs.list.clone(),
        ominous_spawners: p
            .ominous_spawners
            .iter()
            .map(|s| {
                (
                    s.id,
                    horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                        &s.item,
                        Vec3::new(s.position[0], s.position[1], s.position[2]),
                        s.spawn_item_after,
                        s.uuid,
                        s.raw.as_deref(),
                    ),
                )
            })
            .collect(),
        portals_entities: p.portal_states.clone(),
        lectern_pulses: p.lectern_pulses.clone(),
        lid_openers: p.lid_openers.clone(),
        inhabited: p.world.inhabited.clone(),
        end_clock: p.world.end_clock,
        random: p.world.random.clone(),
        forced_chunks: p.streaming.forced.clone(),
        chunk_ticks,
        random_tick_value: p.block_ticks.random_tick_value,
        comparator_outputs: p.block_ticks.comparator_outputs.clone(),
        torch_toggles: p.block_ticks.torch_toggles.clone(),
        moving_pistons: p.block_ticks.moving_pistons.clone(),
        piston_pushes: p.block_ticks.piston_pushes.clone(),
        block_events: p.block_ticks.block_events.clone(),
        hoppers: p.hoppers.clone(),
        mobs: p.mobs.clone(),
        dropped: p.dropped.clone(),
        orbs: p.orbs.clone(),
        projectiles: p.projectiles.clone(),
        boats: p.boats.clone(),
        carts: p.carts.clone(),
        tnts: p.tnts.clone(),
        falling: p.falling.clone(),
        paintings: p.paintings.clone(),
        item_frames: p.item_frames.clone(),
        armor_stands: p.armor_stands.clone(),
        cushions: p.cushions.clone(),
        others: p.others.clone(),
        crystals: p.crystals.clone(),
        dragon: p.dragon.as_ref().map(DragonSnapshot::from_live),
        tridents,
        rockets,
        breath_clouds,
        thrown_potions: ThrownPotionsSnapshot::default(),
        knot_ids: p.knot_ids.clone(),
        persist_uuids: p.persist.uuids.clone(),
        persist_raw: p.persist.raw.clone(),
        persist_passenger_slots: p.persist.passenger_slots.clone(),
        raids_dat,
        raids_mem,
        last_hurt_by_player: HashMap::new(),
        love_cause: HashMap::new(),
    }
}

pub fn create_checkpoint_on_server(game: &mut Game<'_>, requester: Option<u128>) -> bool {
    create_slot_checkpoint_on_server(game, requester, "default")
}

pub fn capture_guests_snapshot(game: &Game<'_>) -> (HashMap<u128, GuestSnapshot>, Vec<u128>) {
    let mut guests = HashMap::new();
    let mut online = Vec::new();
    if let Some(host) = &game.lan {
        for g in host.hub.guests.iter().filter(|g| g.placed) {
            online.push(g.uuid);
            let motion = g.motion.as_deref();
            let (
                velocity,
                absorption,
                exhaustion,
                food_timer,
                fire_ticks,
                air,
                fall_distance,
                ticks_frozen,
                ground,
            ) = match motion {
                Some(m) => (
                    m.velocity,
                    m.health.absorption(),
                    m.health.food.exhaustion,
                    m.health.food.timer,
                    m.fire_ticks,
                    m.air,
                    m.fall_distance,
                    m.ticks_frozen,
                    m.ground,
                ),
                None => {
                    let body = g.loaded_body.unwrap_or(SavedBody {
                        fire_ticks: -20,
                        air: 300,
                        fall_distance: 0.0,
                        velocity: [0.0, 0.0, 0.0],
                        food_exhaustion: 0.0,
                        food_tick_timer: 0,
                        ticks_frozen: 0,
                    });
                    (
                        Vec3::new(body.velocity[0], body.velocity[1], body.velocity[2]),
                        g.saved_absorption.unwrap_or(0.0),
                        body.food_exhaustion,
                        body.food_tick_timer,
                        body.fire_ticks,
                        body.air,
                        body.fall_distance,
                        body.ticks_frozen,
                        GroundState {
                            on_ground: g.on_ground,
                            ..Default::default()
                        },
                    )
                }
            };
            let is_owner = host.owner.as_ref().is_some_and(|o| o.uuid == g.uuid)
                || host.hub.guests.len() == 1;
            let (shield_cd, cooldowns, stats, hook) = match host.play.get(&g.conn) {
                Some(p) => (
                    p.shield_cooldown,
                    p.cooldowns.clone(),
                    p.stats.values.clone(),
                    p.hook.as_ref().map(|h| {
                        let (nibble, time_lured, time_hooked, fish_angle, open_water, bobbing) =
                            h.rreturn_fishing_state();
                        HookSnapshot {
                            id: h.id(),
                            position: [h.position.x, h.position.y, h.position.z],
                            previous: [h.previous.x, h.previous.y, h.previous.z],
                            velocity: h.rreturn_velocity(),
                            rng_state: h.random.state(),
                            nibble,
                            time_until_lured: time_lured,
                            time_until_hooked: time_hooked,
                            fish_angle,
                            open_water,
                            state_bobbing: bobbing,
                        }
                    }),
                ),
                None => (0, Cooldowns::default(), BTreeMap::new(), None),
            };
            let shield_cooldown = if is_owner && shield_cd == 0 {
                game.shield_cooldown
            } else {
                shield_cd
            };
            let hook = hook.or_else(|| {
                if is_owner {
                    game.hook.as_ref().map(|h| {
                        let (nibble, time_lured, time_hooked, fish_angle, open_water, bobbing) =
                            h.rreturn_fishing_state();
                        HookSnapshot {
                            id: h.id(),
                            position: [h.position.x, h.position.y, h.position.z],
                            previous: [h.previous.x, h.previous.y, h.previous.z],
                            velocity: h.rreturn_velocity(),
                            rng_state: h.random.state(),
                            nibble,
                            time_until_lured: time_lured,
                            time_until_hooked: time_hooked,
                            fish_angle,
                            open_water,
                            state_bobbing: bobbing,
                        }
                    })
                } else {
                    None
                }
            });
            let effects = g.effects.list.clone();
            let effects_tick_count = g.effects.tick_count;
            let effects_changes = g.effects.changes;
            guests.insert(
                g.uuid,
                GuestSnapshot {
                    uuid: g.uuid,
                    dimension: g.dimension.clone(),
                    position: g.position,
                    velocity,
                    yaw: g.yaw,
                    pitch: g.pitch,
                    head_yaw: g.head_yaw,
                    on_ground: g.on_ground,
                    ground,
                    game_mode: g.game_mode,
                    previous_game_mode: g.previous_game_mode,
                    flying: g.flying,
                    flying_speed: g.flying_speed,
                    allow_flight: g.allow_flight,
                    sprinting: g.sprinting,
                    sneaking: g.sneaking,
                    fall_flying: g.fall_flying,
                    sleeping: g.sleeping,
                    shoulders: g.shoulders,
                    living_flags: g.living_flags,
                    stuck: g.stuck,
                    bed: g.bed,
                    sleep_timer: g.sleep_timer,
                    vehicle: g.vehicle,
                    vehicle_order: g.vehicle_order,
                    vehicle_good: g.vehicle_good,
                    spawn: g.spawn,
                    respawn_elsewhere: g.respawn_elsewhere.clone(),
                    last_death: g.last_death.clone(),
                    health: g.health,
                    absorption,
                    food: g.food,
                    saturation: g.saturation,
                    exhaustion,
                    food_timer,
                    fire_ticks,
                    air,
                    ticks_frozen,
                    fall_distance,
                    xp_level: g.xp_level,
                    xp_progress: g.xp_progress,
                    xp_total: g.xp_total,
                    xp_seed: g.xp_seed,
                    inventory: g.inventory.clone(),
                    armor: g.armor.clone(),
                    offhand: g.offhand.clone(),
                    carried: g.carried.clone(),
                    ender_items: g.ender_items.clone(),
                    selected: g.selected,
                    craft_grid: g.craft_grid.clone(),
                    craft_result: g.craft_result.clone(),
                    effects,
                    effects_tick_count,
                    effects_changes,
                    shield_cooldown,
                    cooldowns,
                    recipe_book: g.recipe_book.clone(),
                    advancements: g.advancements.clone(),
                    stats,
                    seen_credits: g.seen_credits,
                    post_effects: g.post_effects.clone(),
                    attachments: g.attachments.clone(),
                    saved: g.saved.clone(),
                    hook,
                    motion: motion.cloned(),
                },
            );
        }
    }
    (guests, online)
}

/// 1.21.7 keys `Game::entity_attachments` by entity UUID, but the snapshot
/// (and the disk format) keys them by entity id, as 26.3 did. Translate with
/// the persist uuid table. An attachment whose entity has no uuid entry is
/// dropped: the game resolves such a key to nothing anyway, and the capture
/// worker's `hurt_by_player_from_game` drops unmapped connections the same way.
fn entity_attachments_by_id(game: &Game<'_>) -> FxHashMap<u32, Attachments> {
    let uuid_to_id: HashMap<[i32; 4], u32> = game
        .persist
        .uuids
        .iter()
        .map(|(&id, &uuid)| (uuid, id))
        .collect();
    let mut out = FxHashMap::default();
    for (uuid, att) in &game.entity_attachments {
        if let Some(&id) = uuid_to_id.get(uuid) {
            out.insert(id, att.clone());
        }
    }
    out
}

/// Reverse of [`entity_attachments_by_id`]: the snapshot's id-keyed map back
/// to the game's uuid-keyed form, against the live persist table. For
/// in-memory snapshots the ids are live ids, so every entry resolves; a disk
/// id with no live uuid entry is dropped rather than dangling.
fn entity_attachments_by_uuid(
    game: &Game<'_>,
    by_id: &FxHashMap<u32, Attachments>,
) -> HashMap<[i32; 4], Attachments> {
    let mut out = HashMap::with_capacity(by_id.len());
    for (&id, att) in by_id {
        if let Some(&uuid) = game.persist.uuids.get(&id) {
            out.insert(uuid, att.clone());
        }
    }
    out
}

pub fn capture_timeline_snapshot_in_memory(game: &Game<'_>) -> Arc<TimelineSnapshot> {
    let (guests, online) = capture_guests_snapshot(game);
    let mut levels = HashMap::new();
    levels.insert(game.dim, capture_level_snapshot_in_memory(game, game.dim));
    for (&dim, parked) in &game.levels.parked {
        levels.insert(dim, capture_parked_snapshot_in_memory(game, dim, parked));
    }
    let (anchor_set, policy) = with_state(|st| {
        let anchors: HashSet<u128> = resolve_anchors(&st.anchor, &online, game.world.game_time, None)
            .into_iter()
            .collect();
        (anchors, st.policy)
    });

    Arc::new(TimelineSnapshot {
        anchor_ids: anchor_set,
        policy,
        game_time: game.world.game_time,
        day_time: game.world.day_time,
        weather: game.world.weather,
        health_rules: game.world.health_rules,
        rules: game.ui.rules.clone(),
        border: game.border.clone(),
        bossbars: game.bosses.bars.pack(),
        sculk_tracker: game.sculk.tracker,
        sculk_darkness: game.sculk.darkness,
        dragon_fight_dat: None,
        fight_tag: Some(game.fight.rreturn_pack()),
        trader_dat: None,
        // 1.21.7: no Spawner::to_save; read the file the game writes on
        // autosave (same pattern the COW uses below). It can lag the live
        // state by up to one autosave; the live fields are private.
        trader_tag: read_dat(&trader_dat_path(&game.world_root)),
        rand_sequences: game.rand_sequences.clone(),
        region_files: HashSet::new(),
        difficulty: game.ui.difficulty,
        difficulty_locked: game.level.difficulty_locked,
        clock_rate: game.clock.rate(),
        clock_frozen: game.clock.frozen(),
        time_rate: game.ui.clock.rate,
        time_partial: game.ui.clock.partial,
        time_paused: game.ui.clock.paused,
        command_clocks: game.ui.command_clocks.clone(),
        world_spawn: game.level.world_spawn,
        world_spawn_angle: game.level.world_spawn_angle,
        next_entity: game.next_entity,
        ticked_entities_through: game.ticked_entities_through,
        ordered_announced: game.ordered.announced,
        cat_tick: game.creatures.cat_tick,
        phantom_tick: game.stats.rreturn_phantom_tick(),
        player_extra: game.level.player_extra.clone(),
        shoulder_time: game.creatures.shoulder_time.clone(),
        fangs: game.fangs.list.clone(),
        ominous_spawners: game
            .ominous_spawners
            .iter()
            .map(|s| {
                (
                    s.id,
                    horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                        &s.item,
                        Vec3::new(s.position[0], s.position[1], s.position[2]),
                        s.spawn_item_after,
                        s.uuid,
                        s.raw.as_deref(),
                    ),
                )
            })
            .collect(),
        portals_entities: game.portals.entities.clone(),
        end_gateway_cooldowns: game.end.rreturn_gateway_cooldowns(),
        lectern_pulses: game.lectern_pulses.clone(),
        player_beds: game.player_beds.clone(),
        sleep_seen: game.sleep_seen,
        lead_killers: game.lead_killers.clone(),
        lid_openers: game.lid_openers.clone(),
        entity_attachments: entity_attachments_by_id(game),
        player_attachments: game.player_attachments.clone(),
        guest_attachments: game.lan.as_ref().map(|host| {
            host.hub.guests.iter().map(|g| (g.uuid, g.attachments.clone())).collect()
        }).unwrap_or_default(),
        scheduled_events: game.fns.schedule.clone(),
        scoreboard: game.score.board.clone(),
        command_storage: Some(game.score.storage.clone()),
        stopwatches_elapsed: Some(snapshot_stopwatches_elapsed(&game.score.stopwatches)),
        sound_seed_state: None,
        cmd_post_effects: game.cmds.post_effects.clone(),
        guests,
        offline_player_data: HashMap::new(),
        levels,
        mob_players: game.lan.as_ref().map(|h| h.mob_players.clone()).unwrap_or_default(),
        disk_restored: true,
        client_using: game.using,
        client_use_duration: game.use_duration,
        client_use_ticks_set: false,
        client_crossbow_sounds: game.crossbow_sounds,
    })
}

pub fn create_slot_checkpoint_on_server(
    game: &mut Game<'_>,
    requester: Option<u128>,
    slot: &str,
) -> bool {
    if !is_valid_slot_name(slot.trim()) {
        return false;
    }
    let now = game.world.game_time;
    bench_begin(&format!("CHECKPOINT CAPTURE [{}]", slot), now);

    let t_raids = std::time::Instant::now();
    let open_cart_keys: Vec<(i32, i32, i32)> = game
        .world
        .block_entities
        .keys()
        .copied()
        .filter(|k| k.1 == crate::game::minecarts::CART_KEY_Y)
        .collect();
    for key in open_cart_keys {
        game.store_cart_items(key);
    }
    game.save_world_state();
    game.score.storage.save(&game.world_root);
    game.score.stopwatches.save(&game.world_root);
    game.save_scoreboard();
    game.save_bossbars();
    game.save_schedule();
    game.save_maps();
    game.save_portal_arrivals();
    game.raiding.raids.dirty = true;
    game.save_raids();
    game.save_fight();
    game.save_wandering_trader();
    if game.save_game_with(true).is_err()
        || game.save_entities(true).is_err()
        || game.save.flush().is_err()
    {
        let _ = bench_end_and_log();
        return false;
    }
    for parked in game.levels.parked.values() {
        if parked.save.flush().is_err() {
            let _ = bench_end_and_log();
            return false;
        }
    }
    bench_accum(Phase::CaptureRaids, t_raids);

    let t_players = std::time::Instant::now();
    let (guests, online) = capture_guests_snapshot(game);
    bench_add_players(online.len());
    bench_accum(Phase::CapturePlayers, t_players);

    let t_chunks = std::time::Instant::now();
    let mut levels = HashMap::new();
    levels.insert(game.dim, capture_level_snapshot(game, game.dim));
    for (&dim, parked) in &game.levels.parked {
        levels.insert(dim, capture_parked_snapshot(game, dim, parked));
    }
    let total_chunks: usize = levels.values().map(|l| l.chunks.len()).sum();
    let total_mobs: usize = levels.values().map(|l| l.mobs.len()).sum();
    bench_add_chunks(total_chunks);
    bench_add_mobs(total_mobs);
    bench_accum(Phase::CaptureChunks, t_chunks);

    let t_globals = std::time::Instant::now();
    let (anchor_set, policy) = with_state(|st| {
        let anchors: HashSet<u128> = resolve_anchors(&st.anchor, &online, now, requester)
            .into_iter()
            .collect();
        (anchors, st.policy)
    });

    let dragon_fight_dat = fs::read(fight_dat_path(&game.world_root)).ok();
    let trader_dat = fs::read(trader_dat_path(&game.world_root)).ok();
    let Ok(offline_player_data) = try_backup_offline_files(&game.world_root) else {
        let _ = bench_end_and_log();
        return false;
    };

    let mut region_files = HashSet::new();
    let subfolders = ["region", "entities", "poi"];
    let dims = [
        "dimensions/minecraft/overworld",
        "dimensions/minecraft/the_nether",
        "dimensions/minecraft/the_end",
    ];
    for dim_path in dims {
        for sub in subfolders {
            let rdir = game.world_root.join(dim_path).join(sub);
            if !rdir.exists() {
                continue;
            }
            let Ok(entries) = fs::read_dir(rdir) else {
                let _ = bench_end_and_log();
                return false;
            };
            for entry in entries {
                let Ok(e) = entry else {
                    let _ = bench_end_and_log();
                    return false;
                };
                let p = e.path();
                if p.is_file() {
                    region_files.insert(p);
                }
            }
        }
    }

    let timeline = Arc::new(TimelineSnapshot {
        anchor_ids: anchor_set.clone(),
        policy,
        game_time: game.world.game_time,
        day_time: game.world.day_time,
        weather: game.world.weather,
        health_rules: game.world.health_rules,
        rules: game.ui.rules.clone(),
        border: game.border.clone(),
        bossbars: game.bosses.bars.pack(),
        sculk_tracker: game.sculk.tracker,
        sculk_darkness: game.sculk.darkness,
        dragon_fight_dat,
        fight_tag: Some(game.fight.rreturn_pack()),
        trader_dat,
        // 1.21.7: no Spawner::to_save; read the file the game writes on
        // autosave (same pattern the COW uses below). It can lag the live
        // state by up to one autosave; the live fields are private.
        trader_tag: read_dat(&trader_dat_path(&game.world_root)),
        rand_sequences: game.rand_sequences.clone(),
        region_files,
        difficulty: game.ui.difficulty,
        difficulty_locked: game.level.difficulty_locked,
        clock_rate: game.clock.rate(),
        clock_frozen: game.clock.frozen(),
        time_rate: game.ui.clock.rate,
        time_partial: game.ui.clock.partial,
        time_paused: game.ui.clock.paused,
        command_clocks: game.ui.command_clocks.clone(),
        world_spawn: game.level.world_spawn,
        world_spawn_angle: game.level.world_spawn_angle,
        next_entity: game.next_entity,
        ticked_entities_through: game.ticked_entities_through,
        ordered_announced: game.ordered.announced,
        cat_tick: game.creatures.cat_tick,
        phantom_tick: game.stats.rreturn_phantom_tick(),
        player_extra: game.level.player_extra.clone(),
        shoulder_time: game.creatures.shoulder_time.clone(),
        fangs: game.fangs.list.clone(),
        ominous_spawners: game
            .ominous_spawners
            .iter()
            .map(|s| {
                (
                    s.id,
                    horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                        &s.item,
                        Vec3::new(s.position[0], s.position[1], s.position[2]),
                        s.spawn_item_after,
                        s.uuid,
                        s.raw.as_deref(),
                    ),
                )
            })
            .collect(),
        portals_entities: game.portals.entities.clone(),
        end_gateway_cooldowns: game.end.rreturn_gateway_cooldowns(),
        lectern_pulses: game.lectern_pulses.clone(),
        player_beds: game.player_beds.clone(),
        sleep_seen: game.sleep_seen,
        lead_killers: game.lead_killers.clone(),
        lid_openers: game.lid_openers.clone(),
        entity_attachments: entity_attachments_by_id(game),
        player_attachments: game.player_attachments.clone(),
        guest_attachments: game.lan.as_ref().map(|host| {
            host.hub.guests.iter().map(|g| (g.uuid, g.attachments.clone())).collect()
        }).unwrap_or_default(),
        scheduled_events: game.fns.schedule.clone(),
        scoreboard: game.score.board.clone(),
        command_storage: Some(game.score.storage.clone()),
        stopwatches_elapsed: Some(snapshot_stopwatches_elapsed(&game.score.stopwatches)),
        sound_seed_state: None,
        cmd_post_effects: game.cmds.post_effects.clone(),
        guests,
        offline_player_data,
        levels,
        mob_players: game.lan.as_ref().map(|h| h.mob_players.clone()).unwrap_or_default(),
        disk_restored: true,
        client_using: game.using,
        client_use_duration: game.use_duration,
        client_use_ticks_set: false,
        client_crossbow_sounds: game.crossbow_sounds,
    });

    bench_accum(Phase::CaptureGlobals, t_globals);

    let t_world_state = std::time::Instant::now();
    if !save_slot_to_disk(&game.world_root, slot, &timeline) {
        let _ = bench_end_and_log();
        return false;
    }

    with_state_mut(|st| {
        st.anchor_ids = anchor_set;
        st.has_checkpoint = true;
        st.last_save_tick = now;
        st.current_intensity = 0.0;
        st.peak_intensity = 0.0;
        st.relax_ticks = 0;
    });

    set_slot_snapshot(slot, timeline);

    let client_snap = ClientBlockSnapshot {
        dim: game.dim,
        chunks: (&*game.world.chunks).clone(),
    };
    set_client_slot_snapshot(slot, client_snap);

    if let Ok(mut tr) = loop_tracker().write() {
        tr.on_checkpoint(game.world.game_time);
    }
    record_scrub_checkpoint_marker(game.world.game_time);
    bench_accum(Phase::CaptureWorldState, t_world_state);

    let bench_report = bench_end_and_log();
    log::info!("{}", bench_report);
    append_to_rreturn_log(&game.world_root, &bench_report);
    true
}


pub fn slot_dir(world_root: &Path, slot: &str) -> PathBuf {
    let clean = slot.trim();
    if clean.is_empty() || clean == "default" || !is_valid_slot_name(clean) {
        world_root.join("rreturn").join("checkpoint")
    } else {
        world_root.join("rreturn").join("slots").join(clean)
    }
}

pub fn checkpoint_dir(world_root: &Path) -> PathBuf {
    slot_dir(world_root, "default")
}

pub fn has_disk_checkpoint(world_root: &Path) -> bool {
    has_disk_slot(world_root, "default")
}

pub fn has_disk_slot(world_root: &Path, slot: &str) -> bool {
    slot_dir(world_root, slot).join("meta.json").is_file()
}

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> usize {
    copy_dir_recursive_opts(src, dst, false)
}

pub fn copy_dir_recursive_opts(src: &Path, dst: &Path, force: bool) -> usize {
    if !src.is_dir() {
        return 0;
    }
    let mut copied = 0;
    let _ = fs::create_dir_all(dst);
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let p = entry.path();
            let target = dst.join(entry.file_name());
            if p.is_dir() {
                copied += copy_dir_recursive_opts(&p, &target, force);
            } else if p.is_file() {
                if !force {
                    if let (Ok(m_src), Ok(m_dst)) = (p.metadata(), target.metadata()) {
                        if m_src.len() == m_dst.len() {
                            if let (Ok(t_src), Ok(t_dst)) = (m_src.modified(), m_dst.modified()) {
                                if t_src == t_dst {
                                    continue;
                                }
                            }
                        }
                    }
                }
                if fs::copy(&p, &target).is_ok() {
                    copied += 1;
                    if let (Ok(m), Ok(f)) =
                        (p.metadata(), fs::File::options().write(true).open(&target))
                    {
                        if let Ok(mtime) = m.modified() {
                            let _ = f.set_times(std::fs::FileTimes::new().set_modified(mtime));
                        }
                    }
                }
            }
        }
    }
    copied
}

pub fn collect_files_recursive(
    dir: &Path,
    map: &mut HashMap<PathBuf, Vec<u8>>,
    target_base: &Path,
    rel_prefix: &Path,
) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let fname = entry.file_name();
            let next_rel = rel_prefix.join(fname);
            if p.is_dir() {
                collect_files_recursive(&p, map, target_base, &next_rel);
            } else if p.is_file() {
                if let Ok(bytes) = fs::read(&p) {
                    map.insert(target_base.join(&next_rel), bytes);
                }
            }
        }
    }
}

pub fn try_copy_file_preserve_mtime(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::copy(src, dst)?;
    if let (Ok(m), Ok(f)) = (src.metadata(), fs::File::options().write(true).open(dst)) {
        if let Ok(mtime) = m.modified() {
            let _ = f.set_times(std::fs::FileTimes::new().set_modified(mtime));
        }
    }
    Ok(())
}

pub fn try_copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<usize> {
    if !src.exists() {
        return Ok(0);
    }
    let mut copied = 0;
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copied += try_copy_dir_recursive(&p, &target)?;
        } else if p.is_file() {
            try_copy_file_preserve_mtime(&p, &target)?;
            copied += 1;
        }
    }
    Ok(copied)
}

pub fn prune_extra_dat_json_recursive(src: &Path, dst: &Path) -> usize {
    if !dst.is_dir() {
        return 0;
    }
    let mut removed = 0;
    if let Ok(entries) = fs::read_dir(dst) {
        for entry in entries.flatten() {
            let p = entry.path();
            let src_entry = src.join(entry.file_name());
            if p.is_dir() {
                removed += prune_extra_dat_json_recursive(&src_entry, &p);
            } else if p.is_file() {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                if (ext == "dat" || ext == "json")
                    && !src_entry.exists()
                    && fs::remove_file(&p).is_ok()
                {
                    removed += 1;
                }
            }
        }
    }
    removed
}

pub fn prune_extra_nbt_recursive(src: &Path, dst: &Path) -> usize {
    if !dst.is_dir() {
        return 0;
    }
    let mut removed = 0;
    if let Ok(entries) = fs::read_dir(dst) {
        for entry in entries.flatten() {
            let p = entry.path();
            let src_entry = src.join(entry.file_name());
            if p.is_dir() {
                removed += prune_extra_nbt_recursive(&src_entry, &p);
            } else if p.is_file() {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                if ext == "nbt" && !src_entry.exists() && fs::remove_file(&p).is_ok() {
                    removed += 1;
                }
            }
        }
    }
    removed
}

pub fn restore_disk_files_for_slot(world_root: &Path, slot: &str) -> usize {
    restore_disk_files_for_slot_opts(world_root, slot, false)
}

pub fn restore_disk_files_for_slot_opts(world_root: &Path, slot: &str, force: bool) -> usize {
    if !is_valid_slot_name(slot.trim()) {
        return 0;
    }
    let cp_dir = slot_dir(world_root, slot);
    if !cp_dir.join("meta.json").is_file() {
        return 0;
    }
    let mut changed = 0;
    let cp_level = cp_dir.join("level.dat");
    let target_level = world_root.join("level.dat");
    if cp_level.is_file() {
        let mut skip = false;
        if !force {
            if let (Ok(m_src), Ok(m_dst)) = (cp_level.metadata(), target_level.metadata()) {
                if m_src.len() == m_dst.len() {
                    if let (Ok(t_src), Ok(t_dst)) = (m_src.modified(), m_dst.modified()) {
                        if t_src == t_dst {
                            skip = true;
                        }
                    }
                }
            }
        }
        if !skip && fs::copy(&cp_level, &target_level).is_ok() {
            if let (Ok(m), Ok(f)) = (
                cp_level.metadata(),
                fs::File::options().write(true).open(&target_level),
            ) {
                if let Ok(mtime) = m.modified() {
                    let _ = f.set_times(std::fs::FileTimes::new().set_modified(mtime));
                }
            }
        }
    }
    let cp_players = cp_dir.join("players");
    let target_players = world_root.join("players");
    changed += prune_extra_dat_json_recursive(&cp_players, &target_players);
    if cp_players.is_dir() {
        changed += copy_dir_recursive_opts(&cp_players, &target_players, force);
    }
    let cp_data = cp_dir.join("data");
    let target_data = world_root.join("data");
    changed += prune_extra_dat_json_recursive(&cp_data, &target_data);
    if cp_data.is_dir() {
        changed += copy_dir_recursive_opts(&cp_data, &target_data, force);
    }
    let cp_dims = cp_dir.join("dimensions");
    let target_dims = world_root.join("dimensions");
    changed += prune_extra_dat_json_recursive(&cp_dims, &target_dims);
    if cp_dims.is_dir() {
        changed += copy_dir_recursive_opts(&cp_dims, &target_dims, force);
    }
    let cp_generated = cp_dir.join("generated");
    let target_generated = world_root.join("generated");
    changed += prune_extra_nbt_recursive(&cp_generated, &target_generated);
    if cp_generated.is_dir() {
        changed += copy_dir_recursive_opts(&cp_generated, &target_generated, force);
    }
    changed
}

pub fn restore_disk_files_on_rollback(world_root: &Path) {
    restore_disk_files_for_slot(world_root, "default");
}

pub fn list_disk_slots(world_root: &Path) -> Vec<serde_json::Value> {
    let mut list = Vec::new();
    let def_meta = checkpoint_dir(world_root).join("meta.json");
    if let Ok(s) = fs::read_to_string(&def_meta) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&s) {
            list.push(serde_json::json!({
                "slot": "default",
                "game_time": val.get("game_time"),
                "saved_at_unix": val.get("saved_at_unix"),
                "guests_count": val.get("guests").and_then(|g| g.as_array()).map(|a| a.len()).unwrap_or(0)
            }));
        }
    }

    let slots_base = world_root.join("rreturn").join("slots");
    if let Ok(entries) = fs::read_dir(slots_base) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !is_valid_slot_name(&name) {
                    continue;
                }
                let meta_f = p.join("meta.json");
                if let Ok(s) = fs::read_to_string(&meta_f) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&s) {
                        list.push(serde_json::json!({
                            "slot": name,
                            "game_time": val.get("game_time"),
                            "saved_at_unix": val.get("saved_at_unix"),
                            "guests_count": val.get("guests").and_then(|g| g.as_array()).map(|a| a.len()).unwrap_or(0)
                        }));
                    }
                }
            }
        }
    }

    list
}

pub fn delete_disk_slot(world_root: &Path, slot: &str) -> bool {
    let clean = slot.trim();
    if clean == "default" || !is_valid_slot_name(clean) {
        return false;
    }
    let dir = world_root.join("rreturn").join("slots").join(clean);
    if dir.exists() {
        fs::remove_dir_all(dir).is_ok()
    } else {
        false
    }
}

pub fn format_uuid_std(u: u128) -> String {
    let hex = format!("{:032x}", u);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}


pub fn save_slot_to_disk(world_root: &Path, slot: &str, snap: &TimelineSnapshot) -> bool {
    let clean = slot.trim();
    if !is_valid_slot_name(clean) {
        return false;
    }
    let cp_dir = slot_dir(world_root, clean);
    let Some(parent_dir) = cp_dir.parent() else {
        return false;
    };
    if fs::create_dir_all(parent_dir).is_err() {
        return false;
    }

    let tag_name = if clean == "default" {
        "checkpoint"
    } else {
        clean
    };
    let staging_dir = parent_dir.join(format!(".{tag_name}.staging"));
    let backup_dir = parent_dir.join(format!(".{tag_name}.bak"));

    if staging_dir.exists() && fs::remove_dir_all(&staging_dir).is_err() {
        return false;
    }

    let write_stage = (|| -> std::io::Result<()> {
        fs::create_dir_all(&staging_dir)?;

        let level_dat = world_root.join("level.dat");
        if !level_dat.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "level.dat missing",
            ));
        }
        try_copy_file_preserve_mtime(&level_dat, &staging_dir.join("level.dat"))?;

        try_copy_dir_recursive(&world_root.join("players"), &staging_dir.join("players"))?;
        try_copy_dir_recursive(&world_root.join("data"), &staging_dir.join("data"))?;
        try_copy_dir_recursive(
            &world_root.join("dimensions"),
            &staging_dir.join("dimensions"),
        )?;
        try_copy_dir_recursive(
            &world_root.join("generated"),
            &staging_dir.join("generated"),
        )?;

        let guest_att_list: Vec<Tag> = snap
            .guest_attachments
            .iter()
            .map(|(&u, att)| {
                Tag::compound([
                    ("uuid", Tag::String((&format!("{:032x}", u)[..]).into())),
                    ("data", Tag::Compound(att.to_nbt())),
                ])
            })
            .collect();
        let entity_att_list: Vec<Tag> = snap
            .entity_attachments
            .iter()
            .map(|(&id, att)| {
                Tag::compound([
                    ("id", Tag::Int(id as i32)),
                    ("data", Tag::Compound(att.to_nbt())),
                ])
            })
            .collect();
        let mut globals_entries = vec![
            ("border", snap.border.pack()),
            ("scoreboard", snap.scoreboard.pack()),
            ("bossbars", snap.bossbars.clone()),
            ("sculk_tracker", snap.sculk_tracker.to_nbt()),
            ("rand_sequences", snap.rand_sequences.to_nbt()),
            (
                "player_attachments",
                Tag::Compound(snap.player_attachments.to_nbt()),
            ),
            ("guest_attachments", Tag::List(guest_att_list)),
            ("entity_attachments", Tag::List(entity_att_list)),
        ];
        if let Some(ls) = snap.levels.get(&Dim::Overworld) {
            globals_entries.push(("border_overworld", ls.border.pack()));
        }
        if let Some(ls) = snap.levels.get(&Dim::Nether) {
            globals_entries.push(("border_nether", ls.border.pack()));
        }
        if let Some(ls) = snap.levels.get(&Dim::End) {
            globals_entries.push(("border_end", ls.border.pack()));
        }
        if let Some(ft) = &snap.fight_tag {
            globals_entries.push(("fight_state", ft.clone()));
        }
        if let Some(pe) = &snap.player_extra {
            globals_entries.push(("player_extra", pe.clone()));
        }
        write_dat(
            &staging_dir.join("rreturn_globals.dat"),
            Tag::compound(globals_entries),
        )
        .map_err(|e| std::io::Error::other(e.to_string()))?;

        fn encode_saved_effect(se: &SavedEffect) -> serde_json::Value {
            serde_json::json!({
                "id": se.id,
                "duration": se.duration,
                "amplifier": se.amplifier,
                "ambient": se.ambient,
                "particles": se.particles,
                "icon": se.icon,
                "hidden": se.hidden.as_deref().map(encode_saved_effect),
            })
        }

        fn encode_cooldowns(cooldowns: &Cooldowns) -> Vec<serde_json::Value> {
            extract_active_cooldowns(cooldowns)
                .into_iter()
                .map(|(group, ticks)| {
                    serde_json::json!({
                        "group": &*group,
                        "ticks": ticks,
                    })
                })
                .collect()
        }

        let mut guests_json = Vec::new();
        for g in snap.guests.values() {
            let fx_holder = PlayerEffects {
                list: g.effects.clone(),
                ..Default::default()
            };
            let fx_json: Vec<serde_json::Value> = fx_holder
                .saved()
                .iter()
                .map(encode_saved_effect)
                .collect();
            let cooldowns_json = encode_cooldowns(&g.cooldowns);
            let velocity = [g.velocity.x, g.velocity.y, g.velocity.z];
            let stuck = [g.stuck.0, g.stuck.1];
            let supporting = g.ground.supporting_block.map(|p| [p.x, p.y, p.z]);
            let mut g_obj = serde_json::Map::with_capacity(53);
            g_obj.insert("uuid".to_owned(), serde_json::json!(format!("{:032x}", g.uuid)));
            g_obj.insert("dimension".to_owned(), serde_json::json!(g.dimension));
            g_obj.insert("position".to_owned(), serde_json::json!(g.position));
            g_obj.insert("velocity".to_owned(), serde_json::json!(velocity));
            g_obj.insert("yaw".to_owned(), serde_json::json!(g.yaw));
            g_obj.insert("pitch".to_owned(), serde_json::json!(g.pitch));
            g_obj.insert("head_yaw".to_owned(), serde_json::json!(g.head_yaw));
            g_obj.insert("on_ground".to_owned(), serde_json::json!(g.on_ground));
            g_obj.insert(
                "ground_horizontal_collision".to_owned(),
                serde_json::json!(g.ground.horizontal_collision),
            );
            g_obj.insert(
                "ground_no_blocks".to_owned(),
                serde_json::json!(g.ground.on_ground_no_blocks),
            );
            g_obj.insert("supporting_block".to_owned(), serde_json::json!(supporting));
            g_obj.insert("game_mode".to_owned(), serde_json::json!(g.game_mode));
            g_obj.insert(
                "previous_game_mode".to_owned(),
                serde_json::json!(g.previous_game_mode),
            );
            g_obj.insert("flying".to_owned(), serde_json::json!(g.flying));
            g_obj.insert("flying_speed".to_owned(), serde_json::json!(g.flying_speed));
            g_obj.insert("allow_flight".to_owned(), serde_json::json!(g.allow_flight));
            g_obj.insert("sprinting".to_owned(), serde_json::json!(g.sprinting));
            g_obj.insert("sneaking".to_owned(), serde_json::json!(g.sneaking));
            g_obj.insert("fall_flying".to_owned(), serde_json::json!(g.fall_flying));
            g_obj.insert("sleeping".to_owned(), serde_json::json!(g.sleeping));
            g_obj.insert("shoulders".to_owned(), serde_json::json!(g.shoulders));
            g_obj.insert("living_flags".to_owned(), serde_json::json!(g.living_flags));
            g_obj.insert("stuck".to_owned(), serde_json::json!(stuck));
            g_obj.insert("bed".to_owned(), serde_json::json!(g.bed));
            g_obj.insert("sleep_timer".to_owned(), serde_json::json!(g.sleep_timer));
            g_obj.insert("vehicle".to_owned(), serde_json::json!(g.vehicle));
            g_obj.insert("vehicle_order".to_owned(), serde_json::json!(g.vehicle_order));
            g_obj.insert("vehicle_good".to_owned(), serde_json::json!(g.vehicle_good));
            g_obj.insert("health".to_owned(), serde_json::json!(g.health));
            g_obj.insert("absorption".to_owned(), serde_json::json!(g.absorption));
            g_obj.insert("food".to_owned(), serde_json::json!(g.food));
            g_obj.insert("saturation".to_owned(), serde_json::json!(g.saturation));
            g_obj.insert("exhaustion".to_owned(), serde_json::json!(g.exhaustion));
            g_obj.insert("food_timer".to_owned(), serde_json::json!(g.food_timer));
            g_obj.insert("fire_ticks".to_owned(), serde_json::json!(g.fire_ticks));
            g_obj.insert("air".to_owned(), serde_json::json!(g.air));
            g_obj.insert("ticks_frozen".to_owned(), serde_json::json!(g.ticks_frozen));
            g_obj.insert("fall_distance".to_owned(), serde_json::json!(g.fall_distance));
            g_obj.insert("xp_level".to_owned(), serde_json::json!(g.xp_level));
            g_obj.insert("xp_progress".to_owned(), serde_json::json!(g.xp_progress));
            g_obj.insert("xp_total".to_owned(), serde_json::json!(g.xp_total));
            g_obj.insert("xp_seed".to_owned(), serde_json::json!(g.xp_seed));
            g_obj.insert("selected".to_owned(), serde_json::json!(g.selected));
            g_obj.insert(
                "shield_cooldown".to_owned(),
                serde_json::json!(g.shield_cooldown),
            );
            g_obj.insert("cooldowns".to_owned(), serde_json::Value::Array(cooldowns_json));
            g_obj.insert("seen_credits".to_owned(), serde_json::json!(g.seen_credits));
            g_obj.insert("post_effects".to_owned(), serde_json::json!(g.post_effects));
            g_obj.insert("effects".to_owned(), serde_json::Value::Array(fx_json));
            g_obj.insert(
                "effects_tick_count".to_owned(),
                serde_json::json!(g.effects_tick_count),
            );
            g_obj.insert(
                "effects_changes".to_owned(),
                serde_json::json!(g.effects_changes),
            );
            g_obj.insert(
                "advancements".to_owned(),
                serde_json::json!(g.advancements.criteria),
            );
            g_obj.insert("stats".to_owned(), serde_json::json!(g.stats));
            let hook_val = match &g.hook {
                Some(h) => {
                    let mut hm = serde_json::Map::with_capacity(11);
                    hm.insert("id".to_owned(), serde_json::json!(h.id));
                    hm.insert("position".to_owned(), serde_json::json!(h.position));
                    hm.insert("previous".to_owned(), serde_json::json!(h.previous));
                    hm.insert("velocity".to_owned(), serde_json::json!(h.velocity));
                    hm.insert("rng_state".to_owned(), serde_json::json!(h.rng_state));
                    hm.insert("nibble".to_owned(), serde_json::json!(h.nibble));
                    hm.insert(
                        "time_until_lured".to_owned(),
                        serde_json::json!(h.time_until_lured),
                    );
                    hm.insert(
                        "time_until_hooked".to_owned(),
                        serde_json::json!(h.time_until_hooked),
                    );
                    hm.insert("fish_angle".to_owned(), serde_json::json!(h.fish_angle));
                    hm.insert("open_water".to_owned(), serde_json::json!(h.open_water));
                    hm.insert(
                        "state_bobbing".to_owned(),
                        serde_json::json!(h.state_bobbing),
                    );
                    serde_json::Value::Object(hm)
                }
                None => serde_json::Value::Null,
            };
            g_obj.insert("hook".to_owned(), hook_val);
            guests_json.push(serde_json::Value::Object(g_obj));
        }

        let regions_list: Vec<String> = snap
            .region_files
            .iter()
            .filter_map(|p| {
                p.strip_prefix(world_root)
                    .ok()
                    .map(|rel| rel.to_string_lossy().to_string())
            })
            .collect();

        let anchors_list: Vec<String> = snap
            .anchor_ids
            .iter()
            .map(|u| format!("{:032x}", u))
            .collect();

        let dir_to_u8 = |d: Direction| match d {
            Direction::Down => 0u8,
            Direction::Up => 1,
            Direction::North => 2,
            Direction::South => 3,
            Direction::West => 4,
            Direction::East => 5,
        };
        let encode_piston = |p: &MovingPiston| {
            serde_json::json!({
                "moved_state": p.moved_state.0,
                "direction": dir_to_u8(p.direction),
                "extending": p.extending,
                "source": p.source,
                "progress": p.progress,
                "progress_o": p.progress_o,
                "last_ticked": p.last_ticked,
                "death_ticks": p.death_ticks,
                "id": p.id,
            })
        };

        let mut loaded_chunks_json = serde_json::Map::new();
        let mut level_rng_json = serde_json::Map::new();
        let mut random_tick_values_json = serde_json::Map::new();
        let mut end_clocks_json = serde_json::Map::new();
        let mut level_redstone_json = serde_json::Map::new();
        for (&dim, lsnap) in &snap.levels {
            let mut coords: Vec<[i32; 2]> =
                lsnap.chunks.keys().map(|&(cx, cz)| [cx, cz]).collect();
            coords.sort_unstable();
            loaded_chunks_json.insert(dim.id().to_owned(), serde_json::json!(coords));
            level_rng_json.insert(dim.id().to_owned(), serde_json::json!(lsnap.random.state()));
            random_tick_values_json.insert(
                dim.id().to_owned(),
                serde_json::json!(lsnap.random_tick_value),
            );
            end_clocks_json.insert(dim.id().to_owned(), serde_json::json!(lsnap.end_clock));
            let comps: Vec<serde_json::Value> = lsnap
                .comparator_outputs
                .iter()
                .map(|(pos, out)| serde_json::json!([pos.x, pos.y, pos.z, out]))
                .collect();
            let torches: Vec<serde_json::Value> = lsnap
                .torch_toggles
                .iter()
                .map(|(pos, time)| serde_json::json!([pos.x, pos.y, pos.z, time]))
                .collect();
            let moving: Vec<serde_json::Value> = lsnap
                .moving_pistons
                .iter()
                .map(|(pos, p)| serde_json::json!([pos.x, pos.y, pos.z, encode_piston(p)]))
                .collect();
            let pushes: Vec<serde_json::Value> = lsnap
                .piston_pushes
                .iter()
                .map(|(pos, p, next_p)| {
                    serde_json::json!([pos.x, pos.y, pos.z, encode_piston(p), next_p])
                })
                .collect();
            let events: Vec<serde_json::Value> = lsnap
                .block_events
                .iter()
                .map(|e| {
                    serde_json::json!([
                        e.pos.x, e.pos.y, e.pos.z, e.block.0, e.param_a, e.param_b
                    ])
                })
                .collect();
            let hurt_by: Vec<serde_json::Value> = lsnap
                .last_hurt_by_player
                .iter()
                .map(|(k, v)| serde_json::json!([k, v.0.to_string()]))
                .collect();
            let love: Vec<serde_json::Value> = lsnap
                .love_cause
                .iter()
                .map(|(k, v)| serde_json::json!([k, v]))
                .collect();
            let uuids_list: Vec<serde_json::Value> = lsnap
                .persist_uuids
                .iter()
                .map(|(&id, u)| serde_json::json!([id, u[0], u[1], u[2], u[3]]))
                .collect();
            let mob_rt: Vec<serde_json::Value> = lsnap
                .mobs
                .iter()
                .map(|m| {
                    let vec_arr = [
                        m.extra.vector[0].to_bits(),
                        m.extra.vector[1].to_bits(),
                        m.extra.vector[2].to_bits(),
                    ];
                    let stamp = m.extra.anger_stamp.map(|(a, b)| [i64::from(a), i64::from(b)]);
                    serde_json::Value::Array(vec![
                        serde_json::json!(m.id),
                        serde_json::json!(m.age),
                        serde_json::json!(m.invulnerable),
                        serde_json::json!(m.last_hurt.to_bits()),
                        serde_json::json!(m.swell),
                        serde_json::json!(m.previous_swell),
                        serde_json::json!(m.ambient_timer),
                        serde_json::json!(m.random.state()),
                        serde_json::json!(m.extra.anger),
                        serde_json::json!(m.extra.anger_end),
                        serde_json::json!(stamp),
                        serde_json::json!(m.extra.counter),
                        serde_json::json!(m.extra.counter2),
                        serde_json::json!(m.extra.anim_ticks),
                        serde_json::json!(m.extra.egg_time),
                        serde_json::json!(m.extra.flag),
                        serde_json::json!(m.extra.flag2),
                        serde_json::json!(vec_arr),
                        serde_json::json!(m.extra.ints),
                        serde_json::json!(m.extra.adopted_body.is_some()),
                    ])
                })
                .collect();
            let item_rt: Vec<serde_json::Value> = lsnap
                .dropped
                .iter()
                .map(|d| {
                    serde_json::json!([
                        d.id,
                        d.ticks,
                        d.bob_offset.to_bits(),
                        d.random.state()
                    ])
                })
                .collect();
            let orb_rt: Vec<serde_json::Value> = lsnap
                .orbs
                .iter()
                .map(|o| serde_json::json!([o.id, o.ticks]))
                .collect();
            let openers_rt: Vec<serde_json::Value> = lsnap
                .chest_openers
                .iter()
                .map(|&((x, y, z), (count, range))| {
                    serde_json::json!([x, y, z, count, range.to_bits()])
                })
                .collect();
            let lid_rt: Vec<serde_json::Value> = lsnap
                .lid_openers
                .iter()
                .map(|(&(x, y, z), &c)| serde_json::json!([x, y, z, c]))
                .collect();
            let lectern_rt: Vec<serde_json::Value> = lsnap
                .lectern_pulses
                .iter()
                .map(|&((x, y, z), t)| serde_json::json!([x, y, z, t]))
                .collect();
            let portals_rt: Vec<serde_json::Value> = lsnap
                .portals_entities
                .iter()
                .map(|(&id, st)| serde_json::json!([id, st.cooldown]))
                .collect();
            let gateways_rt: Vec<serde_json::Value> = lsnap
                .gateway_anims
                .iter()
                .map(|&([x, y, z], gw)| {
                    serde_json::json!([x, y, z, gw.age, gw.teleport_cooldown])
                })
                .collect();
            let hoppers_rt: Vec<serde_json::Value> = lsnap
                .hoppers
                .iter()
                .map(|(&(x, y, z), h)| serde_json::json!([x, y, z, h.cooldown]))
                .collect();
            let tnts_rt: Vec<serde_json::Value> = lsnap
                .tnts
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "id": t.id,
                        "pos": [t.position.x, t.position.y, t.position.z],
                        "vel": [t.velocity.x, t.velocity.y, t.velocity.z],
                        "fuse": t.fuse,
                        "power": t.power,
                        "no_gravity": t.no_gravity,
                        "on_ground": t.on_ground,
                        "fall_distance": t.fall_distance,
                        "rot": [t.rotation[0], t.rotation[1]],
                    })
                })
                .collect();
            let falling_rt: Vec<serde_json::Value> = lsnap
                .falling
                .iter()
                .map(|f| {
                    serde_json::json!({
                        "id": f.id,
                        "state": f.state.0,
                        "pos": [f.position.x, f.position.y, f.position.z],
                        "vel": [f.velocity.x, f.velocity.y, f.velocity.z],
                        "age": f.age,
                        "no_gravity": f.no_gravity,
                        "drop_item": f.drop_item,
                        "on_ground": f.on_ground,
                        "fall_distance": f.fall_distance,
                        "rot": [f.rotation[0], f.rotation[1]],
                    })
                })
                .collect();
            let boat_vels: Vec<serde_json::Value> = lsnap
                .boats
                .iter()
                .map(|b| serde_json::json!([b.id, b.velocity.x, b.velocity.y, b.velocity.z]))
                .collect();
            let cart_vels: Vec<serde_json::Value> = lsnap
                .carts
                .iter()
                .map(|c| serde_json::json!([c.id, c.velocity.x, c.velocity.y, c.velocity.z]))
                .collect();
            let projectiles_rt: Vec<serde_json::Value> = lsnap
                .projectiles
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "id": p.id,
                        "kind": p.kind.id(),
                        "pos": [p.position.x, p.position.y, p.position.z],
                        "vel": [p.velocity.x, p.velocity.y, p.velocity.z],
                        "yaw": p.yaw,
                        "pitch": p.pitch,
                        "age": p.age,
                        "stuck": p.stuck,
                    })
                })
                .collect();
            let mut rs_obj = serde_json::Map::with_capacity(22);
            rs_obj.insert("comparator_outputs".to_owned(), serde_json::Value::Array(comps));
            rs_obj.insert("torch_toggles".to_owned(), serde_json::Value::Array(torches));
            rs_obj.insert("moving_pistons".to_owned(), serde_json::Value::Array(moving));
            rs_obj.insert("piston_pushes".to_owned(), serde_json::Value::Array(pushes));
            rs_obj.insert("block_events".to_owned(), serde_json::Value::Array(events));
            rs_obj.insert("last_hurt_by_player".to_owned(), serde_json::Value::Array(hurt_by));
            rs_obj.insert("love_cause".to_owned(), serde_json::Value::Array(love));
            rs_obj.insert("persist_uuids".to_owned(), serde_json::Value::Array(uuids_list));
            rs_obj.insert("mob_runtime".to_owned(), serde_json::Value::Array(mob_rt));
            rs_obj.insert("item_runtime".to_owned(), serde_json::Value::Array(item_rt));
            rs_obj.insert("orb_runtime".to_owned(), serde_json::Value::Array(orb_rt));
            rs_obj.insert("chest_openers".to_owned(), serde_json::Value::Array(openers_rt));
            rs_obj.insert("lid_openers".to_owned(), serde_json::Value::Array(lid_rt));
            rs_obj.insert("lectern_pulses".to_owned(), serde_json::Value::Array(lectern_rt));
            rs_obj.insert("portals_entities".to_owned(), serde_json::Value::Array(portals_rt));
            rs_obj.insert("gateway_anims".to_owned(), serde_json::Value::Array(gateways_rt));
            rs_obj.insert("hoppers".to_owned(), serde_json::Value::Array(hoppers_rt));
            rs_obj.insert("tnts".to_owned(), serde_json::Value::Array(tnts_rt));
            rs_obj.insert("falling".to_owned(), serde_json::Value::Array(falling_rt));
            rs_obj.insert("boat_velocities".to_owned(), serde_json::Value::Array(boat_vels));
            rs_obj.insert("cart_velocities".to_owned(), serde_json::Value::Array(cart_vels));
            rs_obj.insert("projectiles".to_owned(), serde_json::Value::Array(projectiles_rt));
            level_redstone_json.insert(dim.id().to_owned(), serde_json::Value::Object(rs_obj));
        }

        let mob_players_json: Vec<serde_json::Value> = snap
            .mob_players
            .iter()
            .map(|(k, v)| serde_json::json!([k, v]))
            .collect();
        let lectern_pulses_json: Vec<serde_json::Value> = snap
            .lectern_pulses
            .iter()
            .map(|&((x, y, z), t)| serde_json::json!([x, y, z, t]))
            .collect();
        let player_beds_json: Vec<serde_json::Value> = snap
            .player_beds
            .iter()
            .map(|&(dim, [x, y, z])| serde_json::json!([dim.id(), x, y, z]))
            .collect();
        let lid_openers_json: Vec<serde_json::Value> = snap
            .lid_openers
            .iter()
            .map(|(&(x, y, z), &c)| serde_json::json!([x, y, z, c]))
            .collect();
        let portals_entities_json: Vec<serde_json::Value> = snap
            .portals_entities
            .iter()
            .map(|(&id, st)| serde_json::json!([id, st.cooldown]))
            .collect();
        let end_gateways_json: Vec<serde_json::Value> = snap
            .end_gateway_cooldowns
            .iter()
            .map(|(&id, &cd)| serde_json::json!([id, cd]))
            .collect();
        let shoulder_time_json: Vec<serde_json::Value> = snap
            .shoulder_time
            .iter()
            .map(|(&[u0, u1, u2, u3], &t)| serde_json::json!([u0, u1, u2, u3, t]))
            .collect();
        let scheduled_json: Vec<serde_json::Value> = snap
            .scheduled_events
            .iter()
            .map(|s| serde_json::json!([s.id, s.time, s.seq]))
            .collect();
        let command_clocks_json: Vec<serde_json::Value> = snap
            .command_clocks
            .iter()
            .map(|(k, (ticks, c))| serde_json::json!([k, ticks, c.partial, c.rate, c.paused]))
            .collect();
        let lead_killers_json: Vec<serde_json::Value> = snap
            .lead_killers
            .iter()
            .map(|(&id, &(u, dim))| serde_json::json!([id, format!("{:032x}", u), dim.id()]))
            .collect();

        let saved_at_unix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let sleep_seen_arr = [snap.sleep_seen.0, snap.sleep_seen.1];
        let sculk_darkness_arr = [snap.sculk_darkness.0, snap.sculk_darkness.1];
        let mut hr_map = serde_json::Map::with_capacity(5);
        hr_map.insert(
            "natural_regeneration".to_owned(),
            serde_json::json!(snap.health_rules.natural_regeneration),
        );
        hr_map.insert(
            "drowning_damage".to_owned(),
            serde_json::json!(snap.health_rules.drowning_damage),
        );
        hr_map.insert(
            "fall_damage".to_owned(),
            serde_json::json!(snap.health_rules.fall_damage),
        );
        hr_map.insert(
            "fire_damage".to_owned(),
            serde_json::json!(snap.health_rules.fire_damage),
        );
        hr_map.insert(
            "freeze_damage".to_owned(),
            serde_json::json!(snap.health_rules.freeze_damage),
        );

        let mut meta_map = serde_json::Map::with_capacity(41);
        meta_map.insert("slot".to_owned(), serde_json::json!(clean));
        meta_map.insert("saved_at_unix".to_owned(), serde_json::json!(saved_at_unix));
        meta_map.insert("game_time".to_owned(), serde_json::json!(snap.game_time));
        meta_map.insert("day_time".to_owned(), serde_json::json!(snap.day_time));
        meta_map.insert("difficulty".to_owned(), serde_json::json!(snap.difficulty));
        meta_map.insert(
            "difficulty_locked".to_owned(),
            serde_json::json!(snap.difficulty_locked),
        );
        meta_map.insert("clock_rate".to_owned(), serde_json::json!(snap.clock_rate));
        meta_map.insert("clock_frozen".to_owned(), serde_json::json!(snap.clock_frozen));
        meta_map.insert("time_rate".to_owned(), serde_json::json!(snap.time_rate));
        meta_map.insert("time_partial".to_owned(), serde_json::json!(snap.time_partial));
        meta_map.insert("time_paused".to_owned(), serde_json::json!(snap.time_paused));
        meta_map.insert(
            "command_clocks".to_owned(),
            serde_json::Value::Array(command_clocks_json),
        );
        meta_map.insert("world_spawn".to_owned(), serde_json::json!(snap.world_spawn));
        meta_map.insert(
            "world_spawn_angle".to_owned(),
            serde_json::json!(snap.world_spawn_angle),
        );
        meta_map.insert("next_entity".to_owned(), serde_json::json!(snap.next_entity));
        meta_map.insert(
            "ticked_entities_through".to_owned(),
            serde_json::json!(snap.ticked_entities_through),
        );
        meta_map.insert("cat_tick".to_owned(), serde_json::json!(snap.cat_tick));
        meta_map.insert("phantom_tick".to_owned(), serde_json::json!(snap.phantom_tick));
        meta_map.insert(
            "shoulder_time".to_owned(),
            serde_json::Value::Array(shoulder_time_json),
        );
        meta_map.insert(
            "portals_entities".to_owned(),
            serde_json::Value::Array(portals_entities_json),
        );
        meta_map.insert(
            "end_gateways".to_owned(),
            serde_json::Value::Array(end_gateways_json),
        );
        meta_map.insert(
            "lectern_pulses".to_owned(),
            serde_json::Value::Array(lectern_pulses_json),
        );
        meta_map.insert(
            "player_beds".to_owned(),
            serde_json::Value::Array(player_beds_json),
        );
        meta_map.insert(
            "lid_openers".to_owned(),
            serde_json::Value::Array(lid_openers_json),
        );
        meta_map.insert(
            "scheduled_events".to_owned(),
            serde_json::Value::Array(scheduled_json),
        );
        meta_map.insert("sleep_seen".to_owned(), serde_json::json!(sleep_seen_arr));
        meta_map.insert(
            "sound_seed_state".to_owned(),
            serde_json::json!(snap.sound_seed_state),
        );
        meta_map.insert(
            "cmd_post_effects".to_owned(),
            serde_json::json!(snap.cmd_post_effects),
        );
        meta_map.insert(
            "sculk_darkness".to_owned(),
            serde_json::json!(sculk_darkness_arr),
        );
        meta_map.insert("health_rules".to_owned(), serde_json::Value::Object(hr_map));
        meta_map.insert("policy".to_owned(), snap.policy.to_json());
        meta_map.insert("anchor_ids".to_owned(), serde_json::json!(anchors_list));
        meta_map.insert("region_files".to_owned(), serde_json::json!(regions_list));
        meta_map.insert(
            "loaded_chunks".to_owned(),
            serde_json::Value::Object(loaded_chunks_json),
        );
        meta_map.insert("level_rng".to_owned(), serde_json::Value::Object(level_rng_json));
        meta_map.insert(
            "random_tick_values".to_owned(),
            serde_json::Value::Object(random_tick_values_json),
        );
        meta_map.insert("end_clocks".to_owned(), serde_json::Value::Object(end_clocks_json));
        meta_map.insert(
            "level_redstone".to_owned(),
            serde_json::Value::Object(level_redstone_json),
        );
        meta_map.insert(
            "lead_killers".to_owned(),
            serde_json::Value::Array(lead_killers_json),
        );
        meta_map.insert(
            "mob_players".to_owned(),
            serde_json::Value::Array(mob_players_json),
        );
        meta_map.insert("guests".to_owned(), serde_json::Value::Array(guests_json));
        let meta = serde_json::Value::Object(meta_map);

        let json_str = serde_json::to_string_pretty(&meta).map_err(std::io::Error::other)?;
        let mut meta_file = fs::File::create(staging_dir.join("meta.json"))?;
        meta_file.write_all(json_str.as_bytes())?;
        meta_file.sync_all()?;
        Ok(())
    })();

    if write_stage.is_err() {
        let _ = fs::remove_dir_all(&staging_dir);
        return false;
    }

    if backup_dir.exists() && fs::remove_dir_all(&backup_dir).is_err() {
        let _ = fs::remove_dir_all(&staging_dir);
        return false;
    }

    let had_existing = cp_dir.exists();
    if had_existing && fs::rename(&cp_dir, &backup_dir).is_err() {
        let _ = fs::remove_dir_all(&staging_dir);
        return false;
    }

    if fs::rename(&staging_dir, &cp_dir).is_err() {
        if had_existing {
            let _ = fs::rename(&backup_dir, &cp_dir);
        }
        let _ = fs::remove_dir_all(&staging_dir);
        return false;
    }

    if had_existing {
        let _ = fs::remove_dir_all(&backup_dir);
    }

    true
}

pub fn save_checkpoint_to_disk(world_root: &Path, snap: &TimelineSnapshot) -> bool {
    save_slot_to_disk(world_root, "default", snap)
}


pub fn load_slot_from_disk(world_root: &Path, slot: &str) -> Option<TimelineSnapshot> {
    if !is_valid_slot_name(slot.trim()) {
        return None;
    }
    let cp_dir = slot_dir(world_root, slot);
    let meta_file = cp_dir.join("meta.json");
    let meta_str = fs::read_to_string(meta_file).ok()?;
    let meta: serde_json::Value = serde_json::from_str(&meta_str).ok()?;

    let game_time = meta["game_time"].as_i64()?;
    let day_time = meta["day_time"].as_i64().unwrap_or(game_time);
    let difficulty = meta["difficulty"].as_u64().unwrap_or(2) as u8;
    let difficulty_locked = meta["difficulty_locked"].as_bool().unwrap_or(false);
    let next_entity = meta["next_entity"].as_u64().unwrap_or(100) as u32;

    let world_spawn = meta["world_spawn"].as_array().and_then(|arr| {
        if arr.len() == 3 {
            Some([
                arr[0].as_i64()? as i32,
                arr[1].as_i64()? as i32,
                arr[2].as_i64()? as i32,
            ])
        } else {
            None
        }
    });

    let world_spawn_angle = meta["world_spawn_angle"].as_array().map_or([0.0, 0.0], |arr| {
        if arr.len() == 2 {
            [
                arr[0].as_f64().unwrap_or(0.0) as f32,
                arr[1].as_f64().unwrap_or(0.0) as f32,
            ]
        } else {
            [0.0, 0.0]
        }
    });

    let mut anchor_ids = HashSet::new();
    if let Some(arr) = meta["anchor_ids"].as_array() {
        for v in arr {
            if let Some(s) = v.as_str() {
                if let Ok(u) = u128::from_str_radix(s, 16) {
                    anchor_ids.insert(u);
                }
            }
        }
    }

    let mut region_files = HashSet::new();
    if let Some(arr) = meta["region_files"].as_array() {
        for v in arr {
            if let Some(s) = v.as_str() {
                region_files.insert(world_root.join(s));
            }
        }
    }

    let mut offline_player_data = HashMap::new();
    let cp_players = cp_dir.join("players");
    collect_files_recursive(
        &cp_players,
        &mut offline_player_data,
        &world_root.join("players"),
        Path::new(""),
    );

    let mut guests = HashMap::new();
    if let Some(g_arr) = meta["guests"].as_array() {
        for g_val in g_arr {
            let uuid_str = g_val["uuid"].as_str().unwrap_or("");
            let uuid_clean = uuid_str.replace('-', "");
            let uuid = u128::from_str_radix(&uuid_clean, 16).unwrap_or(0);
            if uuid == 0 {
                continue;
            }

            let pos = g_val["position"].as_array().map_or([0.0, 65.0, 0.0], |arr| {
                [
                    arr.first().and_then(|v| v.as_f64()).unwrap_or(0.0),
                    arr.get(1).and_then(|v| v.as_f64()).unwrap_or(65.0),
                    arr.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0),
                ]
            });

            let vel = g_val["velocity"].as_array().map_or(Vec3::ZERO, |arr| {
                Vec3::new(
                    arr.first().and_then(|v| v.as_f64()).unwrap_or(0.0),
                    arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0),
                    arr.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0),
                )
            });

            let player_dat_hex = cp_players.join("data").join(format!("{:032x}.dat", uuid));
            let player_dat_std = cp_players
                .join("data")
                .join(format!("{}.dat", format_uuid_std(uuid)));
            let player_dat = if player_dat_hex.is_file() {
                player_dat_hex
            } else {
                player_dat_std
            };
            let player_tag = read_dat(&player_dat);

            fn decode_saved_effect(v: &serde_json::Value) -> Option<SavedEffect> {
                Some(SavedEffect {
                    id: v.get("id")?.as_str()?.to_owned(),
                    duration: v.get("duration")?.as_i64()? as i32,
                    amplifier: v.get("amplifier")?.as_i64().unwrap_or(0) as i32,
                    ambient: v.get("ambient").and_then(|b| b.as_bool()).unwrap_or(false),
                    particles: v.get("particles").and_then(|b| b.as_bool()).unwrap_or(true),
                    icon: v.get("icon").and_then(|b| b.as_bool()).unwrap_or(true),
                    hidden: v
                        .get("hidden")
                        .filter(|h| !h.is_null())
                        .and_then(decode_saved_effect)
                        .map(Box::new),
                })
            }

            let saved_fx: Vec<SavedEffect> = g_val["effects"]
                .as_array()
                .map(|arr| arr.iter().filter_map(decode_saved_effect).collect())
                .unwrap_or_default();
            let decoded_effects = PlayerEffects::from_saved(&saved_fx).list;

            let decoded_adv = if let Some(criteria) =
                serde_json::from_value::<BTreeMap<String, BTreeMap<String, String>>>(
                    g_val["advancements"].clone(),
                )
                .ok()
                .filter(|m| !m.is_empty())
            {
                Progress { criteria }
            } else {
                let adv_path = cp_players
                    .join("advancements")
                    .join(format!("{}.json", format_uuid_std(uuid)));
                fs::read_to_string(adv_path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                    .map(|v| Progress::from_json(&v))
                    .unwrap_or_default()
            };

            let decoded_stats: BTreeMap<String, BTreeMap<String, i32>> =
                serde_json::from_value(g_val["stats"].clone()).unwrap_or_default();

            let mut decoded_cooldowns = Cooldowns::default();
            if let Some(cd_arr) = g_val["cooldowns"].as_array() {
                for entry in cd_arr {
                    if let (Some(group), Some(ticks)) = (
                        entry.get("group").and_then(|v| v.as_str()),
                        entry.get("ticks").and_then(|v| v.as_i64()),
                    ) && ticks > 0
                    {
                        decoded_cooldowns.add(Arc::from(group), ticks as i32);
                    }
                }
            }

            let bed = g_val["bed"].as_array().and_then(|arr| {
                if arr.len() == 3 {
                    Some([
                        arr[0].as_i64()? as i32,
                        arr[1].as_i64()? as i32,
                        arr[2].as_i64()? as i32,
                    ])
                } else {
                    None
                }
            });

            let vehicle_good = g_val["vehicle_good"].as_array().and_then(|arr| {
                if arr.len() == 3 {
                    Some([
                        arr[0].as_f64()?,
                        arr[1].as_f64()?,
                        arr[2].as_f64()?,
                    ])
                } else {
                    None
                }
            });

            let supporting_block = g_val["supporting_block"].as_array().and_then(|arr| {
                if arr.len() == 3 {
                    Some(BlockPos::new(
                        arr[0].as_i64()? as i32,
                        arr[1].as_i64()? as i32,
                        arr[2].as_i64()? as i32,
                    ))
                } else {
                    None
                }
            });
            let on_ground_val = g_val["on_ground"].as_bool().unwrap_or(true);
            let ground = GroundState {
                on_ground: on_ground_val,
                horizontal_collision: g_val["ground_horizontal_collision"]
                    .as_bool()
                    .unwrap_or(false),
                on_ground_no_blocks: g_val["ground_no_blocks"].as_bool().unwrap_or(false),
                supporting_block,
            };

            let food_timer = g_val["food_timer"]
                .as_i64()
                .or_else(|| {
                    player_tag
                        .as_ref()
                        .and_then(|t| t.get("foodTickTimer"))
                        .and_then(|v| match v {
                            Tag::Int(i) => Some(i64::from(*i)),
                            Tag::Short(s) => Some(i64::from(*s)),
                            Tag::Byte(b) => Some(i64::from(*b)),
                            _ => None,
                        })
                })
                .unwrap_or(0) as i32;

            let shoulders = g_val["shoulders"]
                .as_array()
                .map(|arr| {
                    [
                        arr.first().and_then(|v| v.as_i64()).map(|v| v as i32),
                        arr.get(1).and_then(|v| v.as_i64()).map(|v| v as i32),
                    ]
                })
                .unwrap_or([None, None]);

            let stuck = g_val["stuck"]
                .as_array()
                .and_then(|arr| {
                    if arr.len() == 2 {
                        Some((arr[0].as_i64()? as i32, arr[1].as_i64()? as i32))
                    } else {
                        None
                    }
                })
                .unwrap_or((0, 0));

            let post_effects: Vec<String> = g_val["post_effects"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();

            let guest_attachments = match horizon_world::attachments::attachment_compound(
                player_tag
                    .as_ref()
                    .and_then(|tag| tag.get(horizon_world::attachments::ATTACHMENTS_KEY)),
            ) {
                Ok(Some(data)) => {
                    let a = horizon_world::attachments::Attachments::from_nbt(data.clone());
                    a
                }
                _ => horizon_world::attachments::Attachments::default(),
            };

            let mut guest_snap = GuestSnapshot {
                uuid,
                dimension: g_val["dimension"]
                    .as_str()
                    .unwrap_or("minecraft:overworld")
                    .to_owned(),
                position: pos,
                velocity: vel,
                yaw: g_val["yaw"].as_f64().unwrap_or(0.0) as f32,
                pitch: g_val["pitch"].as_f64().unwrap_or(0.0) as f32,
                head_yaw: g_val["head_yaw"].as_f64().unwrap_or(0.0) as f32,
                on_ground: on_ground_val,
                ground,
                game_mode: g_val["game_mode"].as_i64().unwrap_or(0) as i32,
                previous_game_mode: g_val["previous_game_mode"].as_i64().map(|v| v as i32),
                flying: g_val["flying"].as_bool().unwrap_or(false),
                flying_speed: g_val["flying_speed"]
                    .as_f64()
                    .map(|v| v as f32)
                    .filter(|s| s.is_finite())
                    .unwrap_or(0.05),
                allow_flight: g_val["allow_flight"].as_bool().unwrap_or(false),
                sprinting: g_val["sprinting"].as_bool().unwrap_or(false),
                sneaking: g_val["sneaking"].as_bool().unwrap_or(false),
                fall_flying: g_val["fall_flying"].as_bool().unwrap_or(false),
                sleeping: g_val["sleeping"].as_bool().unwrap_or(false),
                shoulders,
                living_flags: g_val["living_flags"].as_i64().unwrap_or(0) as i8,
                stuck,
                bed,
                sleep_timer: g_val["sleep_timer"].as_u64().unwrap_or(0) as u32,
                vehicle: g_val["vehicle"].as_u64().map(|v| v as u32),
                vehicle_order: g_val["vehicle_order"].as_u64().unwrap_or(0),
                vehicle_good,
                spawn: None,
                respawn_elsewhere: None,
                last_death: None,
                health: g_val["health"].as_f64().unwrap_or(20.0) as f32,
                absorption: g_val["absorption"].as_f64().unwrap_or(0.0) as f32,
                food: g_val["food"].as_i64().unwrap_or(20) as i32,
                saturation: g_val["saturation"].as_f64().unwrap_or(5.0) as f32,
                exhaustion: g_val["exhaustion"].as_f64().unwrap_or(0.0) as f32,
                food_timer,
                fire_ticks: g_val["fire_ticks"].as_i64().unwrap_or(-20) as i32,
                air: g_val["air"].as_i64().unwrap_or(300) as i32,
                ticks_frozen: g_val["ticks_frozen"].as_i64().unwrap_or(0) as i32,
                fall_distance: g_val["fall_distance"].as_f64().unwrap_or(0.0),
                xp_level: g_val["xp_level"].as_i64().unwrap_or(0) as i32,
                xp_progress: g_val["xp_progress"].as_f64().unwrap_or(0.0) as f32,
                xp_total: g_val["xp_total"].as_i64().unwrap_or(0) as i32,
                xp_seed: g_val["xp_seed"].as_i64().unwrap_or(0) as i32,
                inventory: vec![None; 36],
                armor: [None, None, None, None],
                offhand: None,
                carried: None,
                ender_items: vec![None; 27],
                selected: g_val["selected"].as_u64().unwrap_or(0) as usize,
                craft_grid: [None, None, None, None],
                craft_result: None,
                effects: decoded_effects,
                effects_tick_count: g_val["effects_tick_count"].as_i64().unwrap_or(0) as i32,
                effects_changes: g_val["effects_changes"].as_u64().unwrap_or(0) as u32,
                shield_cooldown: g_val["shield_cooldown"].as_u64().unwrap_or(0) as u32,
                cooldowns: decoded_cooldowns,
                recipe_book: RecipeBookSettings::default(),
                advancements: decoded_adv,
                stats: decoded_stats,
                seen_credits: g_val["seen_credits"].as_bool().unwrap_or(false),
                post_effects,
                attachments: guest_attachments,
                saved: player_tag.clone(),
                hook: g_val
                    .get("hook")
                    .filter(|v| !v.is_null())
                    .and_then(|v| {
                        let id = v.get("id")?.as_u64()? as u32;
                        let p = v.get("position")?.as_array()?;
                        let prev = v.get("previous")?.as_array()?;
                        let vel_arr = v.get("velocity").and_then(|vel| vel.as_array());
                        let vel = if let Some(va) = vel_arr
                            && va.len() == 3
                        {
                            [
                                va[0].as_f64().unwrap_or(0.0),
                                va[1].as_f64().unwrap_or(0.0),
                                va[2].as_f64().unwrap_or(0.0),
                            ]
                        } else {
                            [0.0, 0.0, 0.0]
                        };
                        let nibble = v.get("nibble").and_then(|n| n.as_i64()).unwrap_or(0) as i32;
                        let time_until_lured = v
                            .get("time_until_lured")
                            .and_then(|t| t.as_i64())
                            .unwrap_or(0) as i32;
                        let time_until_hooked = v
                            .get("time_until_hooked")
                            .and_then(|t| t.as_i64())
                            .unwrap_or(0) as i32;
                        let fish_angle = v
                            .get("fish_angle")
                            .and_then(|a| a.as_f64())
                            .unwrap_or(0.0) as f32;
                        let open_water = v
                            .get("open_water")
                            .and_then(|o| o.as_bool())
                            .unwrap_or(true);
                        let state_bobbing = v
                            .get("state_bobbing")
                            .and_then(|b| b.as_bool())
                            .unwrap_or(false);
                        if p.len() == 3 && prev.len() == 3 {
                            Some(HookSnapshot {
                                id,
                                position: [p[0].as_f64()?, p[1].as_f64()?, p[2].as_f64()?],
                                previous: [
                                    prev[0].as_f64()?,
                                    prev[1].as_f64()?,
                                    prev[2].as_f64()?,
                                ],
                                velocity: vel,
                                rng_state: v
                                    .get("rng_state")
                                    .and_then(|r| r.as_u64())
                                    .unwrap_or(0),
                                nibble,
                                time_until_lured,
                                time_until_hooked,
                                fish_angle,
                                open_water,
                                state_bobbing,
                            })
                        } else {
                            None
                        }
                    }),
                motion: None,
            };

            if let Some(tag) = &player_tag {
                let mut p_level = Level::default();
                p_level.read_player(tag);
                guest_snap.spawn = p_level.spawn;
                guest_snap.respawn_elsewhere = p_level.respawn_elsewhere;
                guest_snap.last_death = p_level.last_death;
                guest_snap.recipe_book = p_level.recipe_book;

                if let Some(Tag::List(items)) = tag.get("Inventory") {
                    for it in items {
                        let slot = it
                            .get("Slot")
                            .and_then(|v| match v {
                                Tag::Byte(b) => Some(*b as i16),
                                Tag::Short(s) => Some(*s),
                                Tag::Int(i) => Some(*i as i16),
                                _ => None,
                            })
                            .unwrap_or(0);
                        if let Some(stack) = item_from_nbt(it) {
                            match slot {
                                0..=35 => guest_snap.inventory[slot as usize] = Some(stack),
                                100 => guest_snap.armor[3] = Some(stack),
                                101 => guest_snap.armor[2] = Some(stack),
                                102 => guest_snap.armor[1] = Some(stack),
                                103 => guest_snap.armor[0] = Some(stack),
                                -106 | 150 => guest_snap.offhand = Some(stack),
                                _ => {}
                            }
                        }
                    }
                }
                if let Some(eq) = tag.get("equipment") {
                    if let Some(s) = eq.get("head").and_then(item_from_nbt) {
                        guest_snap.armor[0] = Some(s);
                    }
                    if let Some(s) = eq.get("chest").and_then(item_from_nbt) {
                        guest_snap.armor[1] = Some(s);
                    }
                    if let Some(s) = eq.get("legs").and_then(item_from_nbt) {
                        guest_snap.armor[2] = Some(s);
                    }
                    if let Some(s) = eq.get("feet").and_then(item_from_nbt) {
                        guest_snap.armor[3] = Some(s);
                    }
                    if let Some(s) = eq.get("offhand").and_then(item_from_nbt) {
                        guest_snap.offhand = Some(s);
                    }
                }
                if let Some(Tag::List(ender)) = tag.get("EnderItems") {
                    for it in ender {
                        let slot = it
                            .get("Slot")
                            .and_then(|v| match v {
                                Tag::Byte(b) => Some(*b as usize),
                                Tag::Short(s) => Some(*s as usize),
                                Tag::Int(i) => Some(*i as usize),
                                _ => None,
                            })
                            .unwrap_or(0);
                        if slot < guest_snap.ender_items.len() {
                            if let Some(stack) = item_from_nbt(it) {
                                guest_snap.ender_items[slot] = Some(stack);
                            }
                        }
                    }
                }
            }

            guests.insert(uuid, guest_snap);
        }
    }

    let mut policy = RollbackPolicy::default();
    if let Some(pol_obj) = meta["policy"].as_object() {
        for (k, v) in pol_obj {
            if let Some(b) = v.as_bool() {
                policy.set_field(k, b);
            }
        }
    }

    let disk_level = Level::read(&cp_dir);
    let weather = disk_level.as_ref().map(|l| l.weather).unwrap_or_default();
    let enabled_features = disk_level
        .as_ref()
        .map(|l| &l.enabled_features[..])
        .unwrap_or(&[]);
    let rules = horizon_client::gamerules::GameRules::load_with_features(&cp_dir, enabled_features);
    let dragon_fight_dat = fs::read(fight_dat_path(&cp_dir)).ok();
    let trader_dat = fs::read(trader_dat_path(&cp_dir)).ok();

    let globals_tag = read_dat(&cp_dir.join("rreturn_globals.dat"));
    let rand_sequences = globals_tag
        .as_ref()
        .and_then(|t| t.get("rand_sequences"))
        .map(horizon_client::random_sequences::RandomSequences::from_nbt)
        .or_else(|| {
            read_dat(&cp_dir.join("data/minecraft/random_sequences.dat"))
                .and_then(|t| t.get("data").cloned())
                .map(|d| horizon_client::random_sequences::RandomSequences::from_nbt(&d))
        })
        .unwrap_or_default();
    let border = globals_tag
        .as_ref()
        .and_then(|t| t.get("border"))
        .map(WorldBorder::unpack)
        .or_else(|| {
            read_dat(&cp_dir.join("dimensions/minecraft/overworld/data/minecraft/world_border.dat"))
                .or_else(|| read_dat(&cp_dir.join("data/minecraft/world_border.dat")))
                .and_then(|t| t.get("data").map(WorldBorder::unpack))
        })
        .unwrap_or_default();

    let scoreboard = globals_tag
        .as_ref()
        .and_then(|t| t.get("scoreboard"))
        .map(Scoreboard::unpack)
        .or_else(|| {
            read_dat(&cp_dir.join("data/minecraft/scoreboard.dat"))
                .and_then(|t| t.get("data").map(Scoreboard::unpack))
        })
        .unwrap_or_default();

    let bossbars = globals_tag
        .as_ref()
        .and_then(|t| t.get("bossbars").cloned())
        .unwrap_or_else(|| Tag::Compound(Default::default()));

    let sculk_tracker = globals_tag
        .as_ref()
        .and_then(|t| t.get("sculk_tracker"))
        .map(WardenSpawnTracker::from_nbt)
        .unwrap_or_default();

    let fight_tag = globals_tag
        .as_ref()
        .and_then(|t| t.get("fight_state").cloned());

    let player_extra = globals_tag
        .as_ref()
        .and_then(|t| t.get("player_extra").cloned())
        .or_else(|| disk_level.as_ref().and_then(|l| l.player_extra.clone()));

    let player_attachments = globals_tag
        .as_ref()
        .and_then(|t| match t.get("player_attachments") {
            Some(Tag::Compound(c)) => {
                let a = horizon_world::attachments::Attachments::from_nbt(c.clone());
                Some(a)
            }
            _ => None,
        })
        .unwrap_or_default();

    let mut guest_attachments = HashMap::new();
    if let Some(Tag::List(list)) = globals_tag.as_ref().and_then(|t| t.get("guest_attachments")) {
        for item in list {
            if let (Some(Tag::String(u_str)), Some(Tag::Compound(c))) =
                (item.get("uuid"), item.get("data"))
                && let Ok(s) = u_str.to_string()
                && let Ok(u) = u128::from_str_radix(&s, 16)
            {
                guest_attachments.insert(
                    u,
                    horizon_world::attachments::Attachments::from_nbt(c.clone()),
                );
            }
        }
    }

    let mut entity_attachments = FxHashMap::default();
    if let Some(Tag::List(list)) = globals_tag
        .as_ref()
        .and_then(|t| t.get("entity_attachments"))
    {
        for item in list {
            if let (Some(Tag::Int(id)), Some(Tag::Compound(c))) =
                (item.get("id"), item.get("data"))
            {
                entity_attachments.insert(
                    *id as u32,
                    horizon_world::attachments::Attachments::from_nbt(c.clone()),
                );
            }
        }
    }

    let sculk_darkness = meta["sculk_darkness"]
        .as_array()
        .and_then(|arr| {
            if arr.len() == 2 {
                Some((arr[0].as_f64()? as f32, arr[1].as_f64()? as f32))
            } else {
                None
            }
        })
        .unwrap_or((0.0, 0.0));

    let mut mob_players = horizon_client::fast_hash::FxHashMap::default();
    if let Some(arr) = meta["mob_players"].as_array() {
        for item in arr {
            if let Some(pair) = item.as_array()
                && pair.len() == 2
                && let (Some(k), Some(v)) = (pair[0].as_u64(), pair[1].as_u64())
            {
                mob_players.insert(k as u32, v as u32);
            }
        }
    }

    let ticked_entities_through = meta["ticked_entities_through"]
        .as_u64()
        .map(|v| v as u32)
        .unwrap_or(next_entity);
    let cat_tick = meta["cat_tick"].as_i64().map(|v| v as i32).unwrap_or(1200);
    let phantom_tick = meta["phantom_tick"]
        .as_i64()
        .map(|v| v as i32)
        .unwrap_or(1200);

    let mut shoulder_time = HashMap::new();
    if let Some(arr) = meta["shoulder_time"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 5
                && let (Some(u0), Some(u1), Some(u2), Some(u3), Some(t)) = (
                    a[0].as_i64(),
                    a[1].as_i64(),
                    a[2].as_i64(),
                    a[3].as_i64(),
                    a[4].as_i64(),
                )
            {
                shoulder_time.insert([u0 as i32, u1 as i32, u2 as i32, u3 as i32], t);
            }
        }
    }

    let mut portals_entities = HashMap::new();
    if let Some(arr) = meta["portals_entities"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 2
                && let (Some(id), Some(cd)) = (a[0].as_u64(), a[1].as_i64())
            {
                let mut st = horizon_client::nether_portal::PortalState::default();
                st.cooldown = cd as i32;
                portals_entities.insert(id as u32, st);
            }
        }
    }

    let mut end_gateway_cooldowns = HashMap::new();
    if let Some(arr) = meta["end_gateways"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 2
                && let (Some(id), Some(cd)) = (a[0].as_u64(), a[1].as_i64())
            {
                end_gateway_cooldowns.insert(id as u32, cd as i32);
            }
        }
    }

    let mut lectern_pulses = Vec::new();
    if let Some(arr) = meta["lectern_pulses"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 4
                && let (Some(x), Some(y), Some(z), Some(t)) =
                    (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
            {
                lectern_pulses.push(((x as i32, y as i32, z as i32), t as i32));
            }
        }
    }

    let mut player_beds = Vec::new();
    if let Some(arr) = meta["player_beds"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 4
                && let (Some(dim_str), Some(x), Some(y), Some(z)) =
                    (a[0].as_str(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
            {
                player_beds.push((Dim::from_id(dim_str), [x as i32, y as i32, z as i32]));
            }
        }
    }

    let mut lid_openers = HashMap::new();
    if let Some(arr) = meta["lid_openers"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 4
                && let (Some(x), Some(y), Some(z), Some(c)) =
                    (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
            {
                lid_openers.insert((x as i32, y as i32, z as i32), c as i32);
            }
        }
    }

    let mut scheduled_events = Vec::new();
    if let Some(arr) = meta["scheduled_events"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 3
                && let (Some(id), Some(time), Some(seq)) =
                    (a[0].as_str(), a[1].as_i64(), a[2].as_u64())
            {
                scheduled_events.push(super::super::functions::Scheduled {
                    id: id.to_owned(),
                    time,
                    seq,
                });
            }
        }
    }

    let mut command_clocks = BTreeMap::new();
    if let Some(arr) = meta["command_clocks"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 5
                && let (Some(k), Some(ticks), Some(partial), Some(rate), Some(paused)) = (
                    a[0].as_str(),
                    a[1].as_i64(),
                    a[2].as_f64(),
                    a[3].as_f64(),
                    a[4].as_bool(),
                )
            {
                command_clocks.insert(
                    k.to_owned(),
                    (
                        ticks,
                        super::super::chat::WorldClock {
                            partial: partial as f32,
                            rate: rate as f32,
                            paused,
                        },
                    ),
                );
            }
        }
    }

    let cmd_post_effects: Vec<String> = meta["cmd_post_effects"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();

    let mut lead_killers = HashMap::new();
    if let Some(arr) = meta["lead_killers"].as_array() {
        for row in arr {
            if let Some(a) = row.as_array()
                && a.len() == 3
                && let (Some(id), Some(u_str), Some(dim_str)) =
                    (a[0].as_u64(), a[1].as_str(), a[2].as_str())
                && let Ok(u) = u128::from_str_radix(u_str, 16)
            {
                lead_killers.insert(id as u32, (u, Dim::from_id(dim_str)));
            }
        }
    }

    let sleep_seen = meta["sleep_seen"]
        .as_array()
        .and_then(|a| {
            if a.len() == 2 {
                Some((a[0].as_i64()?, a[1].as_i64()?))
            } else {
                None
            }
        })
        .unwrap_or((0, 0));

    let hr_json = &meta["health_rules"];
    let diff_enum = match difficulty {
        0 => Difficulty::Peaceful,
        1 => Difficulty::Easy,
        3 => Difficulty::Hard,
        _ => Difficulty::Normal,
    };
    let rule_bool = |name: &str, def: bool| -> bool {
        match rules.get(name) {
            Some(horizon_client::gamerules::Value::Bool(b)) => b,
            _ => def,
        }
    };
    let health_rules = HealthRules {
        difficulty: diff_enum,
        natural_regeneration: hr_json["natural_regeneration"]
            .as_bool()
            .unwrap_or_else(|| rule_bool("natural_health_regeneration", true)),
        drowning_damage: hr_json["drowning_damage"]
            .as_bool()
            .unwrap_or_else(|| rule_bool("drowning_damage", true)),
        fall_damage: hr_json["fall_damage"]
            .as_bool()
            .unwrap_or_else(|| rule_bool("fall_damage", true)),
        fire_damage: hr_json["fire_damage"]
            .as_bool()
            .unwrap_or_else(|| rule_bool("fire_damage", true)),
        freeze_damage: hr_json["freeze_damage"]
            .as_bool()
            .unwrap_or_else(|| rule_bool("freeze_damage", true)),
    };

    Some(TimelineSnapshot {
        anchor_ids,
        policy,
        game_time,
        day_time,
        weather,
        health_rules,
        rules,
        border,
        bossbars,
        sculk_tracker,
        sculk_darkness,
        dragon_fight_dat,
        fight_tag,
        trader_dat,
        trader_tag: None,
        rand_sequences,
        region_files,
        difficulty,
        difficulty_locked,
        clock_rate: meta["clock_rate"].as_f64().map(|v| v as f32).unwrap_or(20.0),
        clock_frozen: meta["clock_frozen"].as_bool().unwrap_or(false),
        time_rate: meta["time_rate"].as_f64().map(|v| v as f32).unwrap_or(1.0),
        time_partial: meta["time_partial"].as_f64().map(|v| v as f32).unwrap_or(0.0),
        time_paused: meta["time_paused"].as_bool().unwrap_or(false),
        command_clocks,
        world_spawn,
        world_spawn_angle,
        next_entity,
        ticked_entities_through,
        ordered_announced: horizon_client::join_seq::JoinSeq::upcoming(),
        cat_tick,
        phantom_tick,
        player_extra,
        shoulder_time,
        fangs: Default::default(),
        ominous_spawners: Vec::new(),
        portals_entities,
        end_gateway_cooldowns,
        lectern_pulses,
        player_beds,
        sleep_seen,
        lead_killers,
        lid_openers,
        entity_attachments,
        player_attachments,
        guest_attachments,
        scheduled_events,
        scoreboard,
        command_storage: None,
        stopwatches_elapsed: None,
        sound_seed_state: meta["sound_seed_state"].as_u64(),
        cmd_post_effects,
        guests,
        offline_player_data,
        levels: HashMap::new(),
        mob_players,
        disk_restored: false,
        client_using: None,
        client_use_duration: 0,
        client_use_ticks_set: false,
        client_crossbow_sounds: [false; 2],
    })
}

pub fn load_checkpoint_from_disk(world_root: &Path) -> Option<TimelineSnapshot> {
    load_slot_from_disk(world_root, "default")
}


fn u8_to_dir(v: u64) -> Direction {
    match v {
        0 => Direction::Down,
        1 => Direction::Up,
        2 => Direction::North,
        3 => Direction::South,
        4 => Direction::West,
        _ => Direction::East,
    }
}

fn decode_piston(v: &serde_json::Value) -> Option<MovingPiston> {
    Some(MovingPiston {
        moved_state: BlockStateId(v.get("moved_state")?.as_u64()? as u32),
        direction: u8_to_dir(v.get("direction")?.as_u64()?),
        extending: v.get("extending")?.as_bool()?,
        source: v.get("source")?.as_bool()?,
        progress: v.get("progress")?.as_f64()? as f32,
        progress_o: v.get("progress_o")?.as_f64()? as f32,
        last_ticked: v.get("last_ticked")?.as_i64()?,
        death_ticks: v.get("death_ticks")?.as_i64()? as i32,
        id: v.get("id")?.as_u64()?,
    })
}

pub struct HydratedChunksResult {
    pub chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
    pub block_entities: HashMap<(i32, i32, i32), BlockEntity>,
    pub block_names: FxHashMap<(i32, i32, i32), Tag>,
    pub be_attachments: Vec<((i32, i32, i32), Attachments)>,
    pub world_attachments: Attachments,
    pub forced_chunks: HashSet<(i32, i32)>,
    pub inhabited: FxHashMap<(i32, i32), i64>,
    pub chunk_ticks: HashMap<(i32, i32), (ChunkTicks, ChunkTicks)>,
    pub chest_openers: Vec<((i32, i32, i32), (i32, f64))>,
    pub lid_openers: HashMap<(i32, i32, i32), i32>,
    pub lectern_pulses: Vec<((i32, i32, i32), i32)>,
    pub gateway_anims: Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)>,
    pub comparator_outputs: HashMap<BlockPos, i32>,
    pub torch_toggles: Vec<(BlockPos, i64)>,
    pub moving_pistons: Vec<(BlockPos, MovingPiston)>,
    pub piston_pushes: Vec<(BlockPos, MovingPiston, f32)>,
    pub block_events: Vec<BlockEventData>,
    pub hoppers: HashMap<(i32, i32, i32), super::super::machines::HopperState>,
    pub end_clock: i64,
    pub level_rng: Option<u64>,
    pub random_tick_value: Option<i32>,
}

pub fn hydrate_chunks_from_disk(
    game: &mut Game<'_>,
    _cp_dir: &Path,
    cp_save: &horizon_client::save::SaveDir,
    dim: Dim,
    snap: &TimelineSnapshot,
    meta: Option<&serde_json::Value>,
) -> Option<HydratedChunksResult> {
    let mut candidate_set: HashSet<(i32, i32)> = HashSet::new();
    let mut disk_level_rng: Option<u64> = None;
    let mut disk_random_tick_value: Option<i32> = None;
    let mut disk_end_clock: i64 = 0;
    let mut disk_comparator_outputs = HashMap::new();
    let mut disk_torch_toggles = Vec::new();
    let mut disk_moving_pistons = Vec::new();
    let mut disk_piston_pushes = Vec::new();
    let mut disk_block_events = Vec::new();
    let mut disk_chest_openers: Vec<((i32, i32, i32), (i32, f64))> = Vec::new();
    let mut disk_lid_openers: HashMap<(i32, i32, i32), i32> = HashMap::new();
    let mut disk_lectern_pulses: Vec<((i32, i32, i32), i32)> = Vec::new();
    let mut disk_gateway_anims: Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)> =
        Vec::new();
    let mut disk_hoppers: HashMap<(i32, i32, i32), super::super::machines::HopperState> =
        HashMap::new();

    if let Some(meta) = meta {
        if let Some(arr) = meta["loaded_chunks"][dim.id()].as_array() {
            for item in arr {
                if let Some(pair) = item.as_array() {
                    if pair.len() == 2 {
                        if let (Some(cx), Some(cz)) = (pair[0].as_i64(), pair[1].as_i64()) {
                            candidate_set.insert((cx as i32, cz as i32));
                        }
                    }
                }
            }
        }
        disk_level_rng = meta["level_rng"][dim.id()].as_u64();
        disk_random_tick_value = meta["random_tick_values"][dim.id()]
            .as_i64()
            .map(|v| v as i32);
        disk_end_clock = meta["end_clocks"][dim.id()].as_i64().unwrap_or(0);
        let rs = &meta["level_redstone"][dim.id()];
        if let Some(arr) = rs["comparator_outputs"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(out)) =
                        (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
                {
                    disk_comparator_outputs.insert(
                        BlockPos::new(x as i32, y as i32, z as i32),
                        out as i32,
                    );
                }
            }
        }
        if let Some(arr) = rs["torch_toggles"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(time)) =
                        (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
                {
                    disk_torch_toggles.push((
                        BlockPos::new(x as i32, y as i32, z as i32),
                        time,
                    ));
                }
            }
        }
        if let Some(arr) = rs["moving_pistons"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(piston)) = (
                        a[0].as_i64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        decode_piston(&a[3]),
                    )
                {
                    disk_moving_pistons.push((
                        BlockPos::new(x as i32, y as i32, z as i32),
                        piston,
                    ));
                }
            }
        }
        if let Some(arr) = rs["piston_pushes"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 5
                    && let (Some(x), Some(y), Some(z), Some(piston), Some(next_p)) = (
                        a[0].as_i64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        decode_piston(&a[3]),
                        a[4].as_f64(),
                    )
                {
                    disk_piston_pushes.push((
                        BlockPos::new(x as i32, y as i32, z as i32),
                        piston,
                        next_p as f32,
                    ));
                }
            }
        }
        if let Some(arr) = rs["block_events"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 6
                    && let (Some(x), Some(y), Some(z), Some(blk), Some(pa), Some(pb)) = (
                        a[0].as_i64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        a[3].as_u64(),
                        a[4].as_i64(),
                        a[5].as_i64(),
                    )
                {
                    disk_block_events.push(BlockEventData {
                        pos: BlockPos::new(x as i32, y as i32, z as i32),
                        block: BlockId(blk as u16),
                        param_a: pa as i32,
                        param_b: pb as i32,
                    });
                }
            }
        }
        if let Some(arr) = rs["chest_openers"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 5
                    && let (Some(x), Some(y), Some(z), Some(count), Some(range_bits)) = (
                        a[0].as_i64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        a[3].as_i64(),
                        a[4].as_u64(),
                    )
                {
                    disk_chest_openers.push((
                        (x as i32, y as i32, z as i32),
                        (count as i32, f64::from_bits(range_bits)),
                    ));
                }
            }
        }
        if let Some(arr) = rs["lid_openers"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(c)) =
                        (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
                {
                    disk_lid_openers.insert((x as i32, y as i32, z as i32), c as i32);
                }
            }
        } else if dim == Dim::Overworld {
            disk_lid_openers = snap.lid_openers.clone();
        }
        if let Some(arr) = rs["lectern_pulses"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(t)) =
                        (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
                {
                    disk_lectern_pulses.push(((x as i32, y as i32, z as i32), t as i32));
                }
            }
        } else if dim == Dim::Overworld {
            disk_lectern_pulses = snap.lectern_pulses.clone();
        }
        if let Some(arr) = rs["gateway_anims"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 5
                    && let (Some(x), Some(y), Some(z), Some(age), Some(cd)) = (
                        a[0].as_i64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        a[3].as_i64(),
                        a[4].as_i64(),
                    )
                {
                    disk_gateway_anims.push((
                        [x as i32, y as i32, z as i32],
                        horizon_client::block_entity_anim::EndGateway {
                            age,
                            teleport_cooldown: cd as i32,
                        },
                    ));
                }
            }
        }
        if let Some(arr) = rs["hoppers"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(x), Some(y), Some(z), Some(cd)) =
                        (a[0].as_i64(), a[1].as_i64(), a[2].as_i64(), a[3].as_i64())
                {
                    let tag = Tag::compound([("TransferCooldown", Tag::Int(cd as i32))]);
                    disk_hoppers.insert(
                        (x as i32, y as i32, z as i32),
                        super::super::machines::HopperState::load(&tag),
                    );
                }
            }
        }
    }

    if game.dim == dim {
        candidate_set.extend(game.world.chunks.keys().copied());
    } else if let Some(parked) = game.levels.parked.get(&dim) {
        candidate_set.extend(parked.world.chunks.keys().copied());
    }

    for g in snap.guests.values() {
        if Dim::from_id(&g.dimension) == dim {
            let gx = (g.position[0].floor() as i32) >> 4;
            let gz = (g.position[2].floor() as i32) >> 4;
            for dz in -3..=3 {
                for dx in -3..=3 {
                    candidate_set.insert((gx + dx, gz + dz));
                }
            }
        }
    }

    let mut candidate_chunks: Vec<(i32, i32)> = candidate_set.into_iter().collect();
    candidate_chunks.sort_unstable();

    let mut chunks = FxHashMap::default();
    let mut block_entities = HashMap::new();
    let mut block_names: FxHashMap<(i32, i32, i32), Tag> = FxHashMap::default();
    let mut be_attachments = Vec::new();
    let mut inhabited = FxHashMap::default();
    let mut chunk_ticks = HashMap::new();

    for &(cx, cz) in &candidate_chunks {
        let Some(mut disk_chunk) =
            cp_save.load(cx, cz, game.pack.assets.registry, game.res.biomes())
        else {
            continue;
        };
        for &(pos, ref be) in &disk_chunk.block_entities {
            block_entities.insert(pos, be.clone());
        }
        for &(pos, ref name) in &disk_chunk.block_names {
            block_names.insert(pos, name.clone());
        }
        if let Some(saved) = disk_chunk.saved.as_deref() {
            if let Some(Tag::Long(t)) = saved.root.get(&"InhabitedTime".into()) {
                inhabited.insert((cx, cz), *t);
            }
            be_attachments.extend(saved.block_entity_attachments.iter().cloned());
            let mut b_ticks = ChunkTicks::from_saved(saved.block_ticks.clone());
            let mut f_ticks = ChunkTicks::from_saved(saved.fluid_ticks.clone());
            b_ticks.unpack(snap.game_time);
            f_ticks.unpack(snap.game_time);
            chunk_ticks.insert((cx, cz), (b_ticks, f_ticks));
        } else {
            chunk_ticks.insert((cx, cz), (ChunkTicks::default(), ChunkTicks::default()));
        }

        let live_chunk_opt = if game.dim == dim {
            game.world.chunks.get(&(cx, cz))
        } else {
            game.levels
                .parked
                .get(&dim)
                .and_then(|p| p.world.chunks.get(&(cx, cz)))
        };

        if let Some(live_chunk) = live_chunk_opt {
            for (s_idx, disk_sec) in disk_chunk.sections.iter_mut().enumerate() {
                if let Some(live_sec) = live_chunk.sections.get(s_idx)
                    && live_sec.blocks == disk_sec.blocks
                    && live_sec.biomes == disk_sec.biomes
                {
                    *disk_sec = Arc::clone(live_sec);
                }
            }
        }
        chunks.insert((cx, cz), Arc::new(disk_chunk));
    }

    if chunks.is_empty() {
        return None;
    }

    let forced_chunks = cp_save.load_forced_chunks();
    let world_attachments = cp_save.load_attachments();

    Some(HydratedChunksResult {
        chunks,
        block_entities,
        block_names,
        be_attachments,
        world_attachments,
        forced_chunks,
        inhabited,
        chunk_ticks,
        chest_openers: disk_chest_openers,
        lid_openers: disk_lid_openers,
        lectern_pulses: disk_lectern_pulses,
        gateway_anims: disk_gateway_anims,
        comparator_outputs: disk_comparator_outputs,
        torch_toggles: disk_torch_toggles,
        moving_pistons: disk_moving_pistons,
        piston_pushes: disk_piston_pushes,
        block_events: disk_block_events,
        hoppers: disk_hoppers,
        end_clock: disk_end_clock,
        level_rng: disk_level_rng,
        random_tick_value: disk_random_tick_value,
    })
}


#[derive(Debug, Clone)]
pub struct DiskTnt {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub fuse: i32,
    pub power: f32,
    pub no_gravity: bool,
    pub on_ground: bool,
    pub fall_distance: f64,
    pub rot: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct DiskFalling {
    pub id: u32,
    pub state: BlockStateId,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: i32,
    pub no_gravity: bool,
    pub drop_item: bool,
    pub on_ground: bool,
    pub fall_distance: f64,
    pub rot: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct DiskProjectile {
    pub id: u32,
    pub kind: String,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub age: u32,
    pub stuck: bool,
}

pub struct HydratedEntitiesResult {
    pub mobs: horizon_client::join_seq::JoinList<Mob>,
    pub dropped: horizon_client::join_seq::JoinList<ItemEntity>,
    pub orbs: horizon_client::join_seq::JoinList<ExperienceOrb>,
    pub projectiles: horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>,
    pub boats: horizon_client::join_seq::JoinList<Boat>,
    pub carts: horizon_client::join_seq::JoinList<Minecart>,
    pub tnts: horizon_client::join_seq::JoinList<PrimedTnt>,
    pub falling: horizon_client::join_seq::JoinList<FallingBlock>,
    pub paintings: Vec<Painting>,
    pub item_frames: Vec<ItemFrame>,
    pub armor_stands: horizon_client::join_seq::JoinList<ArmorStand>,
    pub cushions: Vec<Cushion>,
    pub others: Vec<OtherEntity>,
    pub crystals: Vec<Crystal>,
    pub dragon: Option<DragonSnapshot>,
    pub tridents: Vec<TridentSnapshot>,
    pub rockets: Vec<RocketSnapshot>,
    pub breath_clouds: Vec<BreathSnapshot>,
    pub fangs: Vec<super::super::fangs::Fangs>,
    pub ominous_spawners: Vec<(u32, Tag)>,
    pub knot_ids: HashMap<[i32; 3], u32>,
    pub persist_uuids: HashMap<u32, [i32; 4]>,
    pub persist_raw: HashMap<u32, Tag>,
    pub persist_passenger_slots: HashMap<u32, Vec<super::super::persist::PassengerSlot>>,
    pub portals_entities: HashMap<u32, horizon_client::nether_portal::PortalState>,
    pub last_hurt_by_player: HashMap<u32, snapshots::PlayerCredit>,
    pub love_cause: HashMap<u32, Option<u32>>,
}

pub fn hydrate_entities_from_disk(
    game: &mut Game<'_>,
    cp_save: &horizon_client::save::SaveDir,
    dim: Dim,
    snap: &TimelineSnapshot,
    chunk_keys: &[(i32, i32)],
    meta: Option<&serde_json::Value>,
) -> HydratedEntitiesResult {
    let mut disk_last_hurt_by_player = HashMap::new();
    let mut disk_love_cause = HashMap::new();
    let mut disk_uuid_to_id: HashMap<[i32; 4], u32> = HashMap::new();
    let mut disk_mob_rt: HashMap<u32, DiskMobRuntime> = HashMap::new();
    let mut disk_item_rt: HashMap<u32, DiskItemRuntime> = HashMap::new();
    let mut disk_orb_rt: HashMap<u32, u32> = HashMap::new();
    let mut disk_portals_entities: HashMap<u32, horizon_client::nether_portal::PortalState> =
        HashMap::new();
    let mut disk_tnts: Vec<DiskTnt> = Vec::new();
    let mut disk_falling: Vec<DiskFalling> = Vec::new();
    let mut disk_boat_velocities: HashMap<u32, Vec3> = HashMap::new();
    let mut disk_cart_velocities: HashMap<u32, Vec3> = HashMap::new();
    let mut disk_projectiles: Vec<DiskProjectile> = Vec::new();

    if let Some(meta) = meta {
        let rs = &meta["level_redstone"][dim.id()];
        if let Some(arr) = rs["last_hurt_by_player"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 2
                    && let Some(k) = a[0].as_u64()
                {
                    let cred = a[1]
                        .as_str()
                        .and_then(|s| s.parse::<u128>().ok())
                        .unwrap_or_else(|| a[1].as_u64().unwrap_or(0) as u128);
                    disk_last_hurt_by_player.insert(
                        k as u32,
                        snapshots::PlayerCredit(cred),
                    );
                }
            }
        }
        if let Some(arr) = rs["love_cause"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 2
                    && let Some(k) = a[0].as_u64()
                {
                    disk_love_cause.insert(k as u32, a[1].as_u64().map(|v| v as u32));
                }
            }
        }
        if let Some(arr) = rs["persist_uuids"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 5
                    && let (Some(id), Some(u0), Some(u1), Some(u2), Some(u3)) = (
                        a[0].as_u64(),
                        a[1].as_i64(),
                        a[2].as_i64(),
                        a[3].as_i64(),
                        a[4].as_i64(),
                    )
                {
                    disk_uuid_to_id
                        .insert([u0 as i32, u1 as i32, u2 as i32, u3 as i32], id as u32);
                }
            }
        }
        if let Some(arr) = rs["mob_runtime"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() >= 7
                    && let (
                        Some(id),
                        Some(age),
                        Some(inv),
                        Some(lh),
                        Some(sw),
                        Some(psw),
                        Some(amb),
                    ) = (
                        a[0].as_u64(),
                        a[1].as_u64(),
                        a[2].as_i64(),
                        a[3].as_u64(),
                        a[4].as_i64(),
                        a[5].as_i64(),
                        a[6].as_i64(),
                    )
                {
                    let rng_state = a.get(7).and_then(|v| v.as_u64()).unwrap_or(0);
                    let anger = a.get(8).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let anger_end = a.get(9).and_then(|v| v.as_i64()).unwrap_or(0);
                    let anger_stamp = a
                        .get(10)
                        .and_then(|v| v.as_array())
                        .and_then(|pair| {
                            if pair.len() == 2 {
                                Some((pair[0].as_i64()? as i32, pair[1].as_u64()? as u32))
                            } else {
                                None
                            }
                        });
                    let counter = a.get(11).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let counter2 = a.get(12).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let anim_ticks = a.get(13).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let egg_time = a.get(14).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let flag = a.get(15).and_then(|v| v.as_bool()).unwrap_or(false);
                    let flag2 = a.get(16).and_then(|v| v.as_bool()).unwrap_or(false);
                    let vector = a
                        .get(17)
                        .and_then(|v| v.as_array())
                        .and_then(|va| {
                            if va.len() == 3 {
                                Some([
                                    f64::from_bits(va[0].as_u64()?),
                                    f64::from_bits(va[1].as_u64()?),
                                    f64::from_bits(va[2].as_u64()?),
                                ])
                            } else {
                                None
                            }
                        })
                        .unwrap_or([0.0; 3]);
                    let ints = a
                        .get(18)
                        .and_then(|v| v.as_array())
                        .and_then(|ia| {
                            if ia.len() == 6 {
                                Some([
                                    ia[0].as_i64()? as i32,
                                    ia[1].as_i64()? as i32,
                                    ia[2].as_i64()? as i32,
                                    ia[3].as_i64()? as i32,
                                    ia[4].as_i64()? as i32,
                                    ia[5].as_i64()? as i32,
                                ])
                            } else {
                                None
                            }
                        })
                        .unwrap_or([0; 6]);
                    let body_adopted = a
                        .get(19)
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    disk_mob_rt.insert(
                        id as u32,
                        DiskMobRuntime {
                            age: age as u32,
                            invulnerable: inv as i32,
                            last_hurt: f32::from_bits(lh as u32),
                            swell: sw as i32,
                            previous_swell: psw as i32,
                            ambient_timer: amb as i32,
                            rng_state,
                            anger,
                            anger_end,
                            anger_stamp,
                            counter,
                            counter2,
                            anim_ticks,
                            egg_time,
                            flag,
                            flag2,
                            vector,
                            ints,
                            body_adopted,
                        },
                    );
                }
            }
        }
        if let Some(arr) = rs["item_runtime"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() >= 3
                    && let (Some(id), Some(ticks), Some(bob)) =
                        (a[0].as_u64(), a[1].as_u64(), a[2].as_u64())
                {
                    let rng_state = a.get(3).and_then(|v| v.as_u64()).unwrap_or(0);
                    disk_item_rt.insert(
                        id as u32,
                        DiskItemRuntime {
                            ticks: ticks as u32,
                            bob_offset: f32::from_bits(bob as u32),
                            rng_state,
                        },
                    );
                }
            }
        }
        if let Some(arr) = rs["orb_runtime"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 2
                    && let (Some(id), Some(ticks)) = (a[0].as_u64(), a[1].as_u64())
                {
                    disk_orb_rt.insert(id as u32, ticks as u32);
                }
            }
        }
        if let Some(arr) = rs["portals_entities"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 2
                    && let (Some(id), Some(cd)) = (a[0].as_u64(), a[1].as_i64())
                {
                    let mut st = horizon_client::nether_portal::PortalState::default();
                    st.cooldown = cd as i32;
                    disk_portals_entities.insert(id as u32, st);
                }
            }
        } else if dim == Dim::Overworld {
            disk_portals_entities = snap.portals_entities.clone();
        }
        if let Some(arr) = rs["tnts"].as_array() {
            for item in arr {
                if let (Some(id), Some(pos), Some(vel), Some(fuse)) = (
                    item["id"].as_u64(),
                    item["pos"].as_array(),
                    item["vel"].as_array(),
                    item["fuse"].as_i64(),
                ) && pos.len() == 3
                    && vel.len() == 3
                {
                    let rot_arr = item["rot"].as_array();
                    let rot = if let Some(ra) = rot_arr
                        && ra.len() == 2
                    {
                        [
                            ra[0].as_f64().unwrap_or(0.0) as f32,
                            ra[1].as_f64().unwrap_or(0.0) as f32,
                        ]
                    } else {
                        [0.0, 0.0]
                    };
                    disk_tnts.push(DiskTnt {
                        id: id as u32,
                        pos: Vec3::new(
                            pos[0].as_f64().unwrap_or(0.0),
                            pos[1].as_f64().unwrap_or(0.0),
                            pos[2].as_f64().unwrap_or(0.0),
                        ),
                        vel: Vec3::new(
                            vel[0].as_f64().unwrap_or(0.0),
                            vel[1].as_f64().unwrap_or(0.0),
                            vel[2].as_f64().unwrap_or(0.0),
                        ),
                        fuse: fuse as i32,
                        power: item["power"].as_f64().unwrap_or(4.0) as f32,
                        no_gravity: item["no_gravity"].as_bool().unwrap_or(false),
                        on_ground: item["on_ground"].as_bool().unwrap_or(false),
                        fall_distance: item["fall_distance"].as_f64().unwrap_or(0.0),
                        rot,
                    });
                }
            }
        }
        if let Some(arr) = rs["falling"].as_array() {
            for item in arr {
                if let (Some(id), Some(st), Some(pos), Some(vel), Some(age)) = (
                    item["id"].as_u64(),
                    item["state"].as_u64(),
                    item["pos"].as_array(),
                    item["vel"].as_array(),
                    item["age"].as_i64(),
                ) && pos.len() == 3
                    && vel.len() == 3
                {
                    let rot_arr = item["rot"].as_array();
                    let rot = if let Some(ra) = rot_arr
                        && ra.len() == 2
                    {
                        [
                            ra[0].as_f64().unwrap_or(0.0) as f32,
                            ra[1].as_f64().unwrap_or(0.0) as f32,
                        ]
                    } else {
                        [0.0, 0.0]
                    };
                    disk_falling.push(DiskFalling {
                        id: id as u32,
                        state: BlockStateId(st as u32),
                        pos: Vec3::new(
                            pos[0].as_f64().unwrap_or(0.0),
                            pos[1].as_f64().unwrap_or(0.0),
                            pos[2].as_f64().unwrap_or(0.0),
                        ),
                        vel: Vec3::new(
                            vel[0].as_f64().unwrap_or(0.0),
                            vel[1].as_f64().unwrap_or(0.0),
                            vel[2].as_f64().unwrap_or(0.0),
                        ),
                        age: age as i32,
                        no_gravity: item["no_gravity"].as_bool().unwrap_or(false),
                        drop_item: item["drop_item"].as_bool().unwrap_or(true),
                        on_ground: item["on_ground"].as_bool().unwrap_or(false),
                        fall_distance: item["fall_distance"].as_f64().unwrap_or(0.0),
                        rot,
                    });
                }
            }
        }
        if let Some(arr) = rs["boat_velocities"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(id), Some(vx), Some(vy), Some(vz)) = (
                        a[0].as_u64(),
                        a[1].as_f64(),
                        a[2].as_f64(),
                        a[3].as_f64(),
                    )
                {
                    disk_boat_velocities.insert(id as u32, Vec3::new(vx, vy, vz));
                }
            }
        }
        if let Some(arr) = rs["cart_velocities"].as_array() {
            for row in arr {
                if let Some(a) = row.as_array()
                    && a.len() == 4
                    && let (Some(id), Some(vx), Some(vy), Some(vz)) = (
                        a[0].as_u64(),
                        a[1].as_f64(),
                        a[2].as_f64(),
                        a[3].as_f64(),
                    )
                {
                    disk_cart_velocities.insert(id as u32, Vec3::new(vx, vy, vz));
                }
            }
        }
        if let Some(arr) = rs["projectiles"].as_array() {
            for item in arr {
                if let (Some(id), Some(kind), Some(pos), Some(vel)) = (
                    item["id"].as_u64(),
                    item["kind"].as_str(),
                    item["pos"].as_array(),
                    item["vel"].as_array(),
                ) && pos.len() == 3
                    && vel.len() == 3
                {
                    disk_projectiles.push(DiskProjectile {
                        id: id as u32,
                        kind: kind.to_owned(),
                        pos: Vec3::new(
                            pos[0].as_f64().unwrap_or(0.0),
                            pos[1].as_f64().unwrap_or(0.0),
                            pos[2].as_f64().unwrap_or(0.0),
                        ),
                        vel: Vec3::new(
                            vel[0].as_f64().unwrap_or(0.0),
                            vel[1].as_f64().unwrap_or(0.0),
                            vel[2].as_f64().unwrap_or(0.0),
                        ),
                        yaw: item["yaw"].as_f64().unwrap_or(0.0) as f32,
                        pitch: item["pitch"].as_f64().unwrap_or(0.0) as f32,
                        age: item["age"].as_u64().unwrap_or(0) as u32,
                        stuck: item["stuck"].as_bool().unwrap_or(false),
                    });
                }
            }
        }
    }

    let saved_game_time = game.world.game_time;
    let saved_random = game.world.random.clone();
    let saved_next_entity = game.next_entity;
    let saved_loaded_entities = std::mem::take(&mut game.world.loaded_entities);
    let saved_mobs = std::mem::take(&mut game.mobs);
    let saved_dropped = std::mem::take(&mut game.dropped);
    let saved_orbs = std::mem::take(&mut game.orbs);
    let saved_projectiles = std::mem::take(&mut game.creatures.projectiles);
    let saved_boats = std::mem::take(&mut game.boats);
    let saved_carts = std::mem::take(&mut game.carts);
    let saved_tnts = std::mem::take(&mut game.tnts);
    let saved_falling = std::mem::take(&mut game.falling);
    let saved_paintings = std::mem::take(&mut game.paintings);
    let saved_item_frames = std::mem::take(&mut game.item_frames);
    let saved_armor_stands = std::mem::take(&mut game.armor_stands);
    let saved_cushions = std::mem::take(&mut game.cushions);
    let saved_others = std::mem::take(&mut game.others);
    let saved_crystals = std::mem::take(&mut game.crystals);
    let saved_dragon = game.dragon.take();
    let saved_knot_ids = std::mem::take(&mut game.knot_ids);
    let saved_persist = std::mem::take(&mut game.persist);
    let saved_tridents = std::mem::take(&mut game.tridents);
    let saved_rockets = std::mem::take(&mut game.rockets);
    let saved_breath = std::mem::take(&mut game.breath_clouds);
    let saved_fangs = std::mem::take(&mut game.fangs.list);
    let saved_ominous = std::mem::take(&mut game.ominous_spawners);

    game.world.game_time = snap.game_time;
    game.next_entity = saved_next_entity.max(snap.next_entity);

    for &(cx, cz) in chunk_keys {
        let tags = cp_save.load_entities(cx, cz);
        if !tags.is_empty() {
            game.world.loaded_entities.push(((cx, cz), tags));
        }
    }
    game.spawn_loaded_entities();

    if !disk_uuid_to_id.is_empty() {
        let mut id_remap: HashMap<u32, u32> = HashMap::new();
        for (&spawned_id, uuid) in game.persist.uuids.iter() {
            if let Some(&orig_id) = disk_uuid_to_id.get(uuid) {
                id_remap.insert(spawned_id, orig_id);
            }
        }
        let map_id = |id: &mut u32| {
            if let Some(&orig) = id_remap.get(id) {
                *id = orig;
            }
        };
        let map_opt_id = |opt: &mut Option<u32>| {
            if let Some(id) = opt
                && let Some(&orig) = id_remap.get(id)
            {
                *id = orig;
            }
        };
        let map_who = |who: &mut horizon_client::mobs::Who| {
            if let horizon_client::mobs::Who::Mob(id) = who
                && let Some(&orig) = id_remap.get(id)
            {
                *id = orig;
            }
        };
        for m in game.mobs.iter_mut() {
            map_id(&mut m.id);
            m.random = horizon_client::mobs::entity_random(m.id, m.position);
            map_opt_id(&mut m.extra.mount);
            map_opt_id(&mut m.extra.rider);
            map_opt_id(&mut m.extra.leader);
            if let Some(target) = m.ai.target.as_mut() {
                map_who(target);
            }
            if let Some(hurt_by) = m.ai.last_hurt_by.as_mut() {
                map_who(hurt_by);
            }
            if let Some(angry_at) = m.extra.angry_at.as_mut() {
                map_who(angry_at);
            }
            if let Some(
                horizon_client::mobs::leash::Holder::Mob(id)
                | horizon_client::mobs::leash::Holder::Boat(id),
            ) = m.extra.leash.as_mut()
            {
                map_id(id);
            }
            if let Some(bee) = m.extra.bee.as_mut()
                && let Some(angry_at) = bee.angry_at.as_mut()
            {
                map_who(angry_at);
            }
            map_opt_id(&mut m.extra.frog.tongue_target);
            if let Some(rt) = disk_mob_rt.get(&m.id) {
                m.age = rt.age;
                m.invulnerable = rt.invulnerable;
                m.last_hurt = rt.last_hurt;
                m.swell = rt.swell;
                m.previous_swell = rt.previous_swell;
                m.ambient_timer = rt.ambient_timer;
                if rt.rng_state != 0 {
                    m.random = LegacyRandom::from_state(
                        rt.rng_state,
                    );
                }
                m.extra.anger = rt.anger;
                m.extra.anger_end = rt.anger_end;
                m.extra.anger_stamp = rt.anger_stamp;
                m.extra.counter = rt.counter;
                m.extra.counter2 = rt.counter2;
                m.extra.anim_ticks = rt.anim_ticks;
                m.extra.egg_time = rt.egg_time;
                m.extra.flag = rt.flag;
                m.extra.flag2 = rt.flag2;
                m.extra.vector = rt.vector;
                m.extra.ints = rt.ints;
                if rt.body_adopted {
                    horizon_client::mobs::sulfur_cube::adopt_body(m);
                }
            }
        }
        for d in game.dropped.iter_mut() {
            map_id(&mut d.id);
            if let Some(rt) = disk_item_rt.get(&d.id) {
                d.ticks = rt.ticks;
                d.bob_offset = rt.bob_offset;
                if rt.rng_state != 0 {
                    d.random = LegacyRandom::from_state(rt.rng_state);
                }
            }
        }
        for o in game.orbs.iter_mut() {
            map_id(&mut o.id);
            if let Some(&ticks) = disk_orb_rt.get(&o.id) {
                o.ticks = ticks;
            }
        }
        game.creatures.projectiles.iter_mut().for_each(|p| {
            map_id(&mut p.id);
            if let Some(owner) = p.owner.as_mut() {
                map_who(owner);
            }
        });
        game.boats.iter_mut().for_each(|b| {
            map_id(&mut b.id);
            if let Some(&vel) = disk_boat_velocities.get(&b.id) {
                b.velocity = vel;
            }
        });
        game.carts.iter_mut().for_each(|c| {
            map_id(&mut c.id);
            if let Some(&vel) = disk_cart_velocities.get(&c.id) {
                c.velocity = vel;
            }
        });
        for t in game.tnts.iter_mut() {
            map_id(&mut t.id);
        }
        game.falling.iter_mut().for_each(|f| {
            map_id(&mut f.id);
        });
        for tnt_val in disk_tnts {
            if game.tnts.iter().all(|t| t.id != tnt_val.id) {
                game.tnts.push(crate::game::tnt::PrimedTnt {
                    id: tnt_val.id,
                    position: tnt_val.pos,
                    previous: tnt_val.pos,
                    velocity: tnt_val.vel,
                    fuse: tnt_val.fuse,
                    power: tnt_val.power,
                    no_gravity: tnt_val.no_gravity,
                    on_ground: tnt_val.on_ground,
                    fall_distance: tnt_val.fall_distance,
                    rotation: tnt_val.rot,
                    join: Default::default(),
                    stuck: Vec3::ZERO,
                    in_water: false,
                    owner: None,
                    guest: None,
                    block_state: None,
                });
            }
        }
        for fb in disk_falling {
            if game.falling.iter().all(|f| f.id != fb.id) {
                let block_name = game
                    .pack
                    .assets
                    .registry
                    .state(fb.state)
                    .map(|s| s.name.as_str())
                    .unwrap_or("minecraft:sand");
                let tag = Tag::compound([
                    ("id", Tag::String("minecraft:falling_block".into())),
                    (
                        "Pos",
                        Tag::List(vec![
                            Tag::Double(fb.pos.x.to_bits()),
                            Tag::Double(fb.pos.y.to_bits()),
                            Tag::Double(fb.pos.z.to_bits()),
                        ]),
                    ),
                    (
                        "Motion",
                        Tag::List(vec![
                            Tag::Double(fb.vel.x.to_bits()),
                            Tag::Double(fb.vel.y.to_bits()),
                            Tag::Double(fb.vel.z.to_bits()),
                        ]),
                    ),
                    ("Time", Tag::Int(fb.age)),
                    (
                        "BlockState",
                        Tag::compound([("Name", Tag::String(block_name.into()))]),
                    ),
                    ("DropItem", Tag::Byte(if fb.drop_item { 1 } else { 0 })),
                    ("NoGravity", Tag::Byte(if fb.no_gravity { 1 } else { 0 })),
                    ("FallDistance", Tag::Float((fb.fall_distance as f32).to_bits())),
                    ("OnGround", Tag::Byte(if fb.on_ground { 1 } else { 0 })),
                ]);
                game.load_falling(tag, None);
                if !game.falling.is_empty() {
                    let last_idx = game.falling.len() - 1;
                    {
                        let last = &mut game.falling[last_idx];
                        last.id = fb.id;
                        last.rotation = fb.rot;
                    }
                }
            }
        }
        for pr in disk_projectiles {
            if game.creatures.projectiles.iter().all(|p| p.id != pr.id) {
                let tag = Tag::compound([
                    ("id", Tag::String((&pr.kind[..]).into())),
                    (
                        "Pos",
                        Tag::List(vec![
                            Tag::Double(pr.pos.x.to_bits()),
                            Tag::Double(pr.pos.y.to_bits()),
                            Tag::Double(pr.pos.z.to_bits()),
                        ]),
                    ),
                    (
                        "Motion",
                        Tag::List(vec![
                            Tag::Double(pr.vel.x.to_bits()),
                            Tag::Double(pr.vel.y.to_bits()),
                            Tag::Double(pr.vel.z.to_bits()),
                        ]),
                    ),
                    (
                        "Rotation",
                        Tag::List(vec![
                            Tag::Float(pr.yaw.to_bits()),
                            Tag::Float(pr.pitch.to_bits()),
                        ]),
                    ),
                    ("Age", Tag::Int(pr.age as i32)),
                    ("inGround", Tag::Byte(if pr.stuck { 1 } else { 0 })),
                ]);
                let _ = game.load_listed(&pr.kind, None, None, tag);
                if !game.creatures.projectiles.is_empty() {
                    let last_idx = game.creatures.projectiles.len() - 1;
                    {
                        let last = &mut game.creatures.projectiles[last_idx];
                        last.id = pr.id;
                    }
                }
            }
        }
        for p in &mut game.paintings {
            map_id(&mut p.id);
        }
        for f in &mut game.item_frames {
            map_id(&mut f.id);
        }
        for a in game.armor_stands.iter_mut() {
            map_id(&mut a.id);
            map_opt_id(&mut a.vehicle);
        }
        for c in &mut game.cushions {
            map_id(&mut c.id);
        }
        game.others.iter_mut().for_each(|o| map_id(&mut o.id));
        for c in &mut game.crystals {
            map_id(&mut c.id);
        }
        if let Some(d) = game.dragon.as_mut() {
            map_id(&mut d.id);
        }
        for t in &mut game.tridents {
            map_id(&mut t.id);
            map_id(&mut t.owner);
        }
        for r in &mut game.rockets {
            map_id(&mut r.id);
            if let Some(owner) = r.owner.as_mut() {
                map_who(owner);
            }
            map_opt_id(&mut r.attached_to);
        }
        game.breath_clouds.iter_mut().for_each(|c| map_id(&mut c.id));
        game.fangs.list.iter_mut().for_each(|f| map_id(&mut f.id));
        game.ominous_spawners.iter_mut().for_each(|o| map_id(&mut o.id));
        for id in game.knot_ids.values_mut() {
            map_id(id);
        }
        let old_uuids: HashMap<u32, [i32; 4]> = std::mem::take(&mut game.persist.uuids);
        for (mut k, v) in old_uuids {
            map_id(&mut k);
            game.persist.uuids.insert(k, v);
        }
        let old_raw = std::mem::take(&mut game.persist.raw);
        for (mut k, v) in old_raw {
            map_id(&mut k);
            game.persist.raw.insert(k, v);
        }
        let old_pslots = std::mem::take(&mut game.persist.passenger_slots);
        for (mut vid, mut slots) in old_pslots {
            map_id(&mut vid);
            for slot in &mut slots {
                if let super::super::persist::PassengerSlot::Live(rider_id) = slot {
                    map_id(rider_id);
                }
            }
            game.persist.passenger_slots.insert(vid, slots);
        }
    }

    let registry = game.pack.assets.registry;
    let tridents = game
        .tridents
        .iter()
        .map(|t| {
            let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&t.id);
            TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            }
        })
        .collect();
    let rockets = game
        .rockets
        .iter()
        .map(|r| {
            let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&r.id);
            RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            }
        })
        .collect();
    let breath_clouds = game
        .breath_clouds
        .iter()
        .map(|c| {
            let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&c.id);
            BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            }
        })
        .collect();
    let ominous_spawners = game
        .ominous_spawners
        .iter()
        .map(|s| {
            (
                s.id,
                horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                    &s.item,
                    Vec3::new(s.position[0], s.position[1], s.position[2]),
                    s.spawn_item_after,
                    s.uuid,
                    s.raw.as_deref(),
                ),
            )
        })
        .collect();
    let fangs = std::mem::replace(&mut game.fangs.list, saved_fangs);

    let mobs = std::mem::replace(&mut game.mobs, saved_mobs);
    let dropped = std::mem::replace(&mut game.dropped, saved_dropped);
    let orbs = std::mem::replace(&mut game.orbs, saved_orbs);
    let projectiles = std::mem::replace(&mut game.creatures.projectiles, saved_projectiles);
    let boats = std::mem::replace(&mut game.boats, saved_boats);
    let carts = std::mem::replace(&mut game.carts, saved_carts);
    let tnts = std::mem::replace(&mut game.tnts, saved_tnts);
    let falling = std::mem::replace(&mut game.falling, saved_falling);
    let paintings = std::mem::replace(&mut game.paintings, saved_paintings);
    let item_frames = std::mem::replace(&mut game.item_frames, saved_item_frames);
    let armor_stands = std::mem::replace(&mut game.armor_stands, saved_armor_stands);
    let cushions = std::mem::replace(&mut game.cushions, saved_cushions);
    let others = std::mem::replace(&mut game.others, saved_others);
    let crystals = std::mem::replace(&mut game.crystals, saved_crystals);
    let dragon = game.dragon.take().as_ref().map(DragonSnapshot::from_live);
    if let Some(d) = saved_dragon {
        game.dragon.replace(d);
    } else {
        game.dragon = None;
    }
    let knot_ids = std::mem::replace(&mut game.knot_ids, saved_knot_ids);
    let persist_mem = std::mem::replace(&mut game.persist, saved_persist);
    game.tridents = saved_tridents;
    game.rockets = saved_rockets;
    game.breath_clouds = saved_breath;
    game.ominous_spawners = saved_ominous;
    game.world.loaded_entities = saved_loaded_entities;
    game.world.game_time = saved_game_time;
    game.world.random = saved_random;
    game.next_entity = saved_next_entity;

    HydratedEntitiesResult {
        mobs,
        dropped,
        orbs,
        projectiles,
        boats,
        carts,
        tnts,
        falling,
        paintings,
        item_frames,
        armor_stands,
        cushions,
        others,
        crystals,
        dragon,
        tridents,
        rockets,
        breath_clouds,
        fangs,
        ominous_spawners,
        knot_ids,
        persist_uuids: persist_mem.uuids.clone(),
        persist_raw: persist_mem.raw,
        persist_passenger_slots: persist_mem.passenger_slots,
        portals_entities: disk_portals_entities,
        last_hurt_by_player: disk_last_hurt_by_player,
        love_cause: disk_love_cause,
    }
}


pub fn hydrate_level_from_disk(
    game: &mut Game<'_>,
    slot: &str,
    dim: Dim,
    snap: &TimelineSnapshot,
) -> Option<LevelSnapshot> {
    let cp_dir = slot_dir(&game.world_root, slot);
    let cp_dim_dir = horizon_client::save::dimension_dir(&cp_dir, dim.id());
    if !cp_dim_dir.is_dir() {
        return None;
    }

    let shape = game.level_shapes.get(dim.id());
    let cp_save = horizon_client::save::SaveDir::new(cp_dim_dir.clone(), shape);
    if let Some(tables) = game.save.tables.get() {
        let _ = cp_save.tables.set(Arc::clone(tables));
    } else {
        let tables = Arc::new(horizon_client::save::SaveTables::new(&game.pack.assets));
        let _ = cp_save.tables.set(tables);
    }

    let meta_val: Option<serde_json::Value> = fs::read_to_string(cp_dir.join("meta.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let chunks_res = hydrate_chunks_from_disk(
        game,
        &cp_dir,
        &cp_save,
        dim,
        snap,
        meta_val.as_ref(),
    )?;

    let mut chunk_keys: Vec<(i32, i32)> = chunks_res.chunks.keys().copied().collect();
    chunk_keys.sort_unstable();

    let entities_res = hydrate_entities_from_disk(
        game,
        &cp_save,
        dim,
        snap,
        &chunk_keys,
        meta_val.as_ref(),
    );

    let raids_dat = fs::read(raids_dat_path(&cp_dir, dim)).ok();

    let hydrated_random = chunks_res
        .level_rng
        .map(|st| LegacyRandom::from_state(st))
        .unwrap_or_else(|| game.world.random.clone());
    let hydrated_rtv = chunks_res
        .random_tick_value
        .unwrap_or(game.block_ticks.random_tick_value);

    let globals_tag = read_dat(&cp_dir.join("rreturn_globals.dat"));
    let border_key = match dim {
        Dim::Overworld => "border_overworld",
        Dim::Nether => "border_nether",
        Dim::End => "border_end",
    };
    let hydrated_border = globals_tag
        .as_ref()
        .and_then(|t| t.get(border_key))
        .map(WorldBorder::unpack)
        .or_else(|| {
            read_dat(&cp_dim_dir.join("data/minecraft/world_border.dat"))
                .and_then(|t| t.get("data").map(WorldBorder::unpack))
        })
        .unwrap_or_else(|| {
            if dim == Dim::Overworld {
                snap.border.clone()
            } else {
                WorldBorder::default()
            }
        });

    Some(LevelSnapshot {
        chunks: chunks_res.chunks,
        block_entities: chunks_res.block_entities,
        block_names: chunks_res.block_names,
        be_attachments: chunks_res.be_attachments,
        world_attachments: chunks_res.world_attachments,
        chest_openers: chunks_res.chest_openers,
        border: hydrated_border,
        shulker_anims: Vec::new(),
        gateway_anims: chunks_res.gateway_anims,
        fangs: entities_res.fangs,
        ominous_spawners: entities_res.ominous_spawners,
        portals_entities: entities_res.portals_entities,
        lectern_pulses: chunks_res.lectern_pulses,
        lid_openers: chunks_res.lid_openers,
        inhabited: chunks_res.inhabited,
        end_clock: chunks_res.end_clock,
        random: hydrated_random,
        forced_chunks: chunks_res.forced_chunks,
        chunk_ticks: chunks_res.chunk_ticks,
        random_tick_value: hydrated_rtv,
        comparator_outputs: chunks_res.comparator_outputs,
        torch_toggles: chunks_res.torch_toggles,
        moving_pistons: chunks_res.moving_pistons,
        piston_pushes: chunks_res.piston_pushes,
        block_events: chunks_res.block_events,
        hoppers: chunks_res.hoppers,
        mobs: entities_res.mobs,
        dropped: entities_res.dropped,
        orbs: entities_res.orbs,
        projectiles: entities_res.projectiles,
        boats: entities_res.boats,
        carts: entities_res.carts,
        tnts: entities_res.tnts,
        falling: entities_res.falling,
        paintings: entities_res.paintings,
        item_frames: entities_res.item_frames,
        armor_stands: entities_res.armor_stands,
        cushions: entities_res.cushions,
        others: entities_res.others,
        crystals: entities_res.crystals,
        dragon: entities_res.dragon,
        tridents: entities_res.tridents,
        rockets: entities_res.rockets,
        breath_clouds: entities_res.breath_clouds,
        thrown_potions: ThrownPotionsSnapshot::default(),
        knot_ids: entities_res.knot_ids,
        persist_uuids: entities_res.persist_uuids,
        persist_raw: entities_res.persist_raw,
        persist_passenger_slots: entities_res.persist_passenger_slots,
        raids_dat,
        raids_mem: None,
        last_hurt_by_player: entities_res.last_hurt_by_player,
        love_cause: entities_res.love_cause,
    })
}

pub fn hydrate_slot_from_disk_on_server(
    game: &mut Game<'_>,
    slot: &str,
) -> Option<Arc<TimelineSnapshot>> {
    let mut snap = match get_slot_snapshot_clone(slot) {
        Some(existing) => (*existing).clone(),
        None => load_slot_from_disk(&game.world_root, slot)?,
    };

    for dim in [Dim::Overworld, Dim::Nether, Dim::End] {
        if !snap.levels.contains_key(&dim) {
            if let Some(lsnap) = hydrate_level_from_disk(game, slot, dim, &snap) {
                if dim == game.dim {
                    set_client_slot_snapshot(
                        slot,
                        ClientBlockSnapshot {
                            dim,
                            chunks: lsnap.chunks.clone(),
                        },
                    );
                }
                snap.levels.insert(dim, lsnap);
            }
        }
    }

    let arc = Arc::new(snap);
    set_slot_snapshot(slot, Arc::clone(&arc));
    Some(arc)
}


pub fn apply_level_snapshot_in_place(
    game: &mut Game<'_>,
    dim: Dim,
    snap: &LevelSnapshot,
    policy: &RollbackPolicy,
    snap_game_time: i64,
) -> (f64, f64, f64) {
    let old_chunks: FxHashMap<(i32, i32), Arc<Chunk>> = (&*game.world.chunks).clone();

    let t_blocks = std::time::Instant::now();
    if policy.blocks || policy.biomes {
        let mut changed_coords = Vec::new();
        let mut biome_changed_chunks = Vec::new();

        for (&(cx, cz), snap_chunk) in snap.chunks.iter() {
            if let Some(live_chunk) = old_chunks.get(&(cx, cz)) {
                if Arc::ptr_eq(live_chunk, snap_chunk) {
                    continue;
                }
                let mut chunk_biome_changed = false;
                let min_y = snap_chunk.min_y();
                for (s_idx, snap_sec) in snap_chunk.sections.iter().enumerate() {
                    let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                        continue;
                    };
                    if Arc::ptr_eq(live_sec, snap_sec) {
                        continue;
                    }
                    if policy.biomes && snap_sec.biomes != live_sec.biomes {
                        chunk_biome_changed = true;
                    }
                    if !policy.blocks {
                        continue;
                    }
                    if let (Some(u1), Some(u2)) =
                        (snap_sec.blocks.uniform(), live_sec.blocks.uniform())
                    {
                        if u1 == u2 {
                            continue;
                        }
                    }
                    if snap_sec.blocks == live_sec.blocks {
                        continue;
                    }

                    let y_base = min_y + (s_idx as i32) * 16;
                    let x_base = cx * 16;
                    let z_base = cz * 16;
                    for sy in 0..16 {
                        for sz in 0..16 {
                            for sx in 0..16 {
                                let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                                let want = snap_sec.get(idx);
                                if live_sec.get(idx) != want {
                                    changed_coords.push((
                                        x_base + sx,
                                        y_base + sy,
                                        z_base + sz,
                                        want,
                                    ));
                                }
                            }
                        }
                    }
                }
                if chunk_biome_changed {
                    biome_changed_chunks.push((cx, cz));
                }
            }
        }
        for (&(cx, cz), live_chunk) in old_chunks.iter() {
            if !snap.chunks.contains_key(&(cx, cz)) {
                if let Some(disk_chunk) =
                    game.save.load(cx, cz, game.pack.assets.registry, game.res.biomes())
                {
                    let mut chunk_biome_changed = false;
                    let min_y = disk_chunk.min_y();
                    for (s_idx, disk_sec) in disk_chunk.sections.iter().enumerate() {
                        let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                            continue;
                        };
                        if policy.biomes && disk_sec.biomes != live_sec.biomes {
                            chunk_biome_changed = true;
                        }
                        if !policy.blocks {
                            continue;
                        }
                        if disk_sec.blocks == live_sec.blocks {
                            continue;
                        }
                        let y_base = min_y + (s_idx as i32) * 16;
                        let x_base = cx * 16;
                        let z_base = cz * 16;
                        for sy in 0..16 {
                            for sz in 0..16 {
                                for sx in 0..16 {
                                    let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                                    let want = disk_sec.get(idx);
                                    if live_sec.get(idx) != want {
                                        changed_coords.push((
                                            x_base + sx,
                                            y_base + sy,
                                            z_base + sz,
                                            want,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    if chunk_biome_changed {
                        biome_changed_chunks.push((cx, cz));
                    }
                }
            }
        }

        bench_add_chunks(snap.chunks.len());
        bench_add_blocks_changed(changed_coords.len());

        if policy.blocks {
            game.world.block_log_held.clear();
            for (wx, wy, wz, want) in changed_coords {
                let _ = game.world.set(wx, wy, wz, BlockStateId(want));
            }
        }
        bench_accum(Phase::ChunkBlocks, t_blocks);

        if policy.blocks && policy.biomes {
            game.world.chunks = Default::default();
            for (&k, v) in &snap.chunks {
                game.world.chunks.insert(k, v.clone());
            }
            game.world.inhabited = snap.inhabited.clone();
        } else {
            game.world.chunks = Default::default();
            for (&(cx, cz), snap_chunk) in &snap.chunks {
                if let Some(live_chunk) = old_chunks.get(&(cx, cz)) {
                    let mut c = (**live_chunk).clone();
                    for (s_idx, snap_sec) in snap_chunk.sections.iter().enumerate() {
                        if let Some(sec_arc) = c.sections.get_mut(s_idx) {
                            let sec = Arc::make_mut(sec_arc);
                            if policy.blocks {
                                sec.blocks = snap_sec.blocks.clone();
                            }
                            if policy.biomes {
                                sec.biomes = snap_sec.biomes.clone();
                            }
                        }
                    }
                    game.world.chunks.insert((cx, cz), Arc::new(c));
                } else {
                    game.world.chunks.insert((cx, cz), snap_chunk.clone());
                }
            }
        }
        if policy.biomes
            && !biome_changed_chunks.is_empty()
            && let Some(host) = game.lan.as_mut()
        {
            host.hub.resend_biomes(&game.world, &biome_changed_chunks);
        }
    }

    let blocks_ms = (std::time::Instant::now() - t_blocks).as_secs_f64() * 1000.0;
    let t_containers = std::time::Instant::now();
    if policy.block_entities {
        let mut be_positions: HashSet<(i32, i32, i32)> =
            game.world.block_entities.keys().copied().collect();
        be_positions.extend(snap.block_entities.keys().copied());
        game.world.block_entities.clear();
        let mut by_chunk: BTreeMap<(i32, i32), Vec<((i32, i32, i32), BlockEntity)>> =
            BTreeMap::new();
        for (&pos, be) in &snap.block_entities {
            if pos.1 == crate::game::minecarts::CART_KEY_Y {
                continue;
            }
            by_chunk
                .entry((pos.0 >> 4, pos.2 >> 4))
                .or_default()
                .push((pos, be.clone()));
        }
        for (_, mut chunk_bes) in by_chunk {
            chunk_bes.sort_unstable_by_key(|(pos, _)| *pos);
            game.world.block_entities.load_chunk(chunk_bes);
        }
        for (pos, att) in &snap.be_attachments {
            game.world
                .block_entities
                .restore_attachments(*pos, att.clone());
        }
        game.world.block_names = snap.block_names.clone();
        game.hoppers = snap.hoppers.clone();
        if let Some(log) = game.world.block_log.as_mut() {
            for pos in be_positions {
                log.push(pos);
            }
        }
        bench_accum(Phase::ChunkBeLoad, t_containers);
    }
    let containers_ms = (std::time::Instant::now() - t_containers).as_secs_f64() * 1000.0;
    let t_entities = std::time::Instant::now();

    for &key in old_chunks.keys().chain(game.world.chunks.keys()) {
        game.random_tick_sections.remove(&key);
        game.portals.sections.remove(&key);
    }
    if game.tick_chunks.synchronize(&game.world.chunks) {
        let added = game.tick_chunks.take_added();
        game.tick_chunks.recycle_added(added);
    }
    game.update_chunk_tickets();
    game.start_ticking_chunks();

    if policy.block_ticks || policy.fluid_ticks {
        let mut old_ticks = FxHashMap::default();
        if !policy.block_ticks || !policy.fluid_ticks {
            for &(cx, cz) in old_chunks.keys() {
                let (old_b, old_f) = game.block_ticks.remove_chunk(ChunkPos::new(cx, cz));
                old_ticks.insert(
                    (cx, cz),
                    (old_b.unwrap_or_default(), old_f.unwrap_or_default()),
                );
            }
        }
        game.block_ticks.blocks = Default::default();
        game.block_ticks.fluids = Default::default();

        let mut snap_chunk_keys: Vec<(i32, i32)> = game.world.chunks.keys().copied().collect();
        snap_chunk_keys.sort_unstable();
        for (cx, cz) in snap_chunk_keys {
            let cpos = ChunkPos::new(cx, cz);
            let (old_b, old_f) = old_ticks.remove(&(cx, cz)).unwrap_or_default();
            let (snap_b, snap_f) = snap
                .chunk_ticks
                .get(&(cx, cz))
                .cloned()
                .unwrap_or_default();
            let b_to_add = if policy.block_ticks {
                let mut b = snap_b;
                b.unpack(snap_game_time);
                b
            } else {
                old_b
            };
            let f_to_add = if policy.fluid_ticks {
                let mut f = snap_f;
                f.unpack(snap_game_time);
                f
            } else {
                old_f
            };
            let _ = game.block_ticks.add_chunk(cpos, b_to_add, f_to_add);
        }
        game.block_ticks.random_tick_value = snap.random_tick_value;
        game.block_ticks.comparator_outputs = snap.comparator_outputs.clone();
        game.block_ticks.torch_toggles = snap.torch_toggles.clone();
    }

    if policy.block_events {
        game.block_ticks.moving_pistons.clear();
        for &(pos, piston) in &snap.moving_pistons {
            game.block_ticks.load_moving_piston(pos, piston);
        }
        game.world.moving_pistons = snap
            .moving_pistons
            .iter()
            .map(|&(pos, piston)| ([pos.x, pos.y, pos.z], piston.shape_state()))
            .collect();
        game.block_ticks.piston_pushes = snap.piston_pushes.clone();
        game.block_ticks.block_events.retain(|_| false);
        for &ev in &snap.block_events {
            game.block_ticks.block_events.push(ev);
        }
    }

    if policy.world_time {
        game.world.end_clock = snap.end_clock;
    }

    if policy.world_level_rng {
        game.world.random = snap.random.clone();
    }

    if policy.server_world_border {
        game.border = snap.border.clone();
    }

    if policy.server_forced_chunks {
        game.streaming.forced = snap.forced_chunks.clone();
    }

    if policy.entities_presence {
        game.fangs.list = snap.fangs.clone();
        game.ominous_spawners.clear();
        let saved_next = game.next_entity;
        for (oid, onbt) in &snap.ominous_spawners {
            game.load_ominous_item_spawner(onbt.clone());
            let last_idx = game.ominous_spawners.len().saturating_sub(1);
            if !game.ominous_spawners.is_empty() {
                {
                    let last = &mut game.ominous_spawners[last_idx];
                    last.id = *oid;
                }
            }
        }
        game.next_entity = saved_next;
        game.portals.entities = snap.portals_entities.clone();
        bench_add_mobs(snap.mobs.len());
        game.mobs.clone_from(&snap.mobs);
        for m in game.mobs.iter_mut() {
            m.previous = m.position;
            m.previous_yaw = m.yaw;
            m.previous_head_pitch = m.head_pitch;
            m.previous_body_yaw = m.body_yaw;
            m.previous_head_yaw = m.head_yaw;
            m.velocity = Default::default();
            m.extra.previous_velocity = Default::default();
            m.needs_sync = true;
            m.sync_position = true;
        }
        if policy.dropped_items {
            game.dropped.clone_from(&snap.dropped);
        }
        if policy.experience_orbs {
            game.orbs.clone_from(&snap.orbs);
        }
        game.creatures.projectiles.clone_from(&snap.projectiles);
        game.boats.clone_from(&snap.boats);
        game.carts.clone_from(&snap.carts);
        game.tnts.clone_from(&snap.tnts);
        game.falling.clone_from(&snap.falling);
        game.paintings.clone_from(&snap.paintings);
        game.item_frames.clone_from(&snap.item_frames);
        game.armor_stands.clone_from(&snap.armor_stands);
        game.cushions.clone_from(&snap.cushions);
        game.others.clone_from(&snap.others);
        game.crystals.clone_from(&snap.crystals);
        if let Some(d) = snap.dragon.as_ref().and_then(|d| d.to_live(game.level.seed)) {
            game.dragon.replace(d);
        } else {
            game.dragon = None;
        }
        game.knot_ids.clone_from(&snap.knot_ids);
        game.persist = Default::default();
        for (&id, &uuid) in &snap.persist_uuids {
            game.persist.uuids.insert(id, uuid);
        }
        game.persist.raw.clone_from(&snap.persist_raw);
        game.persist
            .passenger_slots
            .clone_from(&snap.persist_passenger_slots);
        game.tridents.clear();
        let registry = game.pack.assets.registry;
        for ts in &snap.tridents {
            if let Some(n) = horizon_client::entity_nbt::trident_from_nbt(&ts.nbt) {
                let mut t = crate::game::trident::ThrownTrident::from_nbt(n, &ts.nbt, registry);
                t.id = ts.id;
                t.previous = ts.previous;
                t.in_ground_time = ts.in_ground_time;
                t.no_physics = ts.no_physics;
                t.owner = ts.owner;
                t.guest = ts.guest;
                game.tridents.push(t);
                if ts.join.is_joined()
                    && let Some(last) = game.tridents.last_mut()
                {
                    last.join = ts.join;
                }
            }
        }
        game.rockets.clear();
        for rs in &snap.rockets {
            if let Some(rn) = horizon_client::entity_nbt::firework_rocket_from_nbt(&rs.nbt, None) {
                let mut r = crate::game::fireworks::Rocket::from_nbt(rn);
                r.id = rs.id;
                r.attached = rs.attached;
                r.guest = rs.guest;
                r.owner = rs.owner;
                r.attached_to = rs.attached_to;
                game.rockets.push(r);
            }
        }
        game.bolts.clear();
        game.breath_clouds.clear();
        for bs in &snap.breath_clouds {
            if let Some((_, mut cloud)) = super::super::potions::potion_cloud_from_nbt(&bs.nbt) {
                cloud.id = bs.id;
                cloud.from_dragon = bs.from_dragon;
                cloud.victims = bs.victims.clone();
                game.breath_clouds.push(cloud);
            } else if bs.from_dragon || bs.potion_none {
                game.breath_clouds.push(super::super::dragon::Breath {
                    id: bs.id,
                    at: bs.at,
                    radius: bs.radius,
                    age: bs.age,
                    duration: bs.duration,
                    from_dragon: bs.from_dragon,
                    victims: bs.victims.clone(),
                    potion: None,
                });
            }
        }
        game.potions.rreturn_restore_thrown(&snap.thrown_potions);
        game.potions.clouds.clear();
    }

    if policy.world_raids {
        if let Some(raids) = &snap.raids_mem {
            game.raiding.raids = raids.clone();
            if let Some(bytes) = &snap.raids_dat {
                let path = raids_dat_path(&game.world_root, dim);
                if let Some(parent) = path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::write(&path, bytes);
            }
        } else {
            let path = raids_dat_path(&game.world_root, dim);
            match &snap.raids_dat {
                Some(bytes) => {
                    if let Some(parent) = path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(&path, bytes);
                }
                None => {
                    let _ = fs::remove_file(&path);
                }
            }
            game.raiding.loaded = None;
            game.load_raids();
        }
    }

    game.spawn_scratch = Default::default();
    game.mob_index = Default::default();
    let saved_tracker = game.sculk.tracker;
    let saved_tracker_loaded = game.sculk.tracker_loaded;
    let saved_darkness = game.sculk.darkness;
    game.sculk = Default::default();
    game.sculk.tracker = saved_tracker;
    game.sculk.tracker_loaded = saved_tracker_loaded;
    game.sculk.darkness = saved_darkness;
    game.sculk_prepare();
    game.sculk_sync_index();
    game.world.loaded_entities.clear();
    game.world.entities_pending.clear();
    game.world.loaded_chunks.clear();
    game.world.modified.clear();
    if policy.blocks {
        game.world.watched_writes.clear();
        if let Some(writes) = game.world.path_writes.as_mut() {
            writes.clear();
        }
        if policy.biomes {
            game.world.light_edits.clear();
            game.world.dirty_light.clear();
        }
    }
    if policy.blocks || policy.biomes || policy.block_entities {
        game.creaking = Default::default();
        game.structure_templates.clear();
        game.test_highlights.clear();
    }
    if policy.block_entities {
        game.world.chest_openers.clear();
        for &(k, v) in &snap.chest_openers {
            game.world.chest_openers.insert(k, v);
        }
        game.world.shulkers.clear();
    }
    if policy.block_events {
        game.world.moving_piston_fallback.clear();
    }
    game.world.attachments = snap.world_attachments.clone();
    game.world.attachment_syncs.clear();

    // Reverse of snapshots::hurt_by_player_from_game: the snapshot keeps the
    // killer's UUID; the game keeps the guest connection (None: the player in
    // place). A killer whose guest has left has no connection any more and is
    // dropped.
    game.last_hurt_by_player = {
        let local = game
            .level
            .player_uuid
            .map(horizon_client::lan::playerdata::ints_uuid)
            .unwrap_or(0);
        let mut out = HashMap::with_capacity(snap.last_hurt_by_player.len());
        for (&id, credit) in &snap.last_hurt_by_player {
            if credit.0 == local {
                out.insert(id, None);
            } else if let Some(conn) = game
                .lan
                .as_ref()
                .and_then(|h| h.hub.guests.iter().find(|g| g.uuid == credit.0))
                .map(|g| g.conn)
            {
                out.insert(id, Some(conn));
            }
        }
        out
    };
    game.love_cause = snap.love_cause.clone();
    game.died.clear();
    game.combat = Default::default();
    game.guest_combat.clear();
    game.stabbed.clear();
    game.player_stabs.clear();
    game.kinetic_feedback.clear();
    game.brushing = Default::default();
    if policy.block_ticks || policy.block_entities {
        game.lectern_pulses = snap.lectern_pulses.clone();
    }
    let be_anim_kinds = std::mem::take(&mut game.be_anims.kinds);
    game.be_anims = Default::default();
    game.be_anims.kinds = be_anim_kinds;
    if game.be_anims.kinds.is_empty() {
        game.be_anims.classify(game.pack.assets.registry);
    }
    if policy.block_entities {
        game.lid_openers = snap.lid_openers.clone();
        for (pos, shulker) in &snap.shulker_anims {
            game.be_anims.shulkers.insert(*pos, shulker.clone());
        }
        for (pos, gw) in &snap.gateway_anims {
            game.be_anims.gateway_servers.insert(*pos, *gw);
        }
        game.sync_shulkers();
    }
    for (_, sound_id) in std::mem::take(&mut game.jukebox_sounds) {
        game.audio.stop_and_release(sound_id);
    }
    game.lan_songs.clear();
    for be in game.world.block_entities.values_mut() {
        if let BlockEntity::Jukebox(j) = be {
            if j.playing {
                j.song_clock_present = false;
                j.ticks = 0;
            }
        }
    }
    game.lan_cushion_breaks.clear();
    game.lan_global_events.clear();
    if let Some(host) = game.lan.as_mut() {
        host.states.clear();
        host.idle_states = Default::default();
    }

    game.creatures.wind_source = None;
    game.creatures.late_wind_pushes.clear();
    game.creatures.wind_bursts.clear();
    game.creatures.smash_pushes.clear();
    game.creatures.sweeps.clear();
    game.creatures.ticked.clear();
    game.creatures.hook_targets.clear();
    game.creatures.hook_pulls.clear();
    game.creatures.tick_buffer.clear();
    game.creatures.lan_explosions.clear();
    game.creatures.lan_sounds.clear();
    game.creatures.lan_particles.clear();
    game.leash_boats.clear();
    game.spawner_tick_positions.clear();
    game.trial_spawner_tick_positions.clear();
    game.pass_mobs = None;
    game.item_columns = None;
    game.pickup_columns = None;
    game.tnt_refused = None;
    game.mount = Default::default();
    game.posed_rider = game.riding;
    game.use_delay = 0;
    game.forced_hit = None;
    game.tick_hit = None;
    game.tick_mob = None;
    game.use_failed = false;

    game.spill = Default::default();
    game.pending = Default::default();
    game.particles.clear();
    game.particles.sounds.clear();
    game.pickups.clear();
    game.transient_blocks.clear();
    game.destroying.clear();
    game.mining = None;
    game.lan_events.clear();
    game.lan_block_events.clear();
    game.lan_entity_events.clear();
    game.lan_critical_hits.clear();
    game.lan_kinetic_hits.clear();
    game.guest_equipment_breaks.clear();
    game.started_riding.clear();
    game.admin_feedback.clear();
    game.cmds.waypoint_dirty.clear();
    game.set_camera(None);
    game.cmds.guest_cameras.clear();
    game.cmds.camera_requests.clear();
    game.cmds.profile_fetches.clear();
    game.cmds.pregen = None;
    game.streaming.set_band(None);
    game.cmds.waypoints = None;
    game.cmds.waypoint_icons.clear();
    game.mount_menu_reset();
    game.ender_open = None;
    game.close_sign_editor();
    game.close_dialogs();
    game.close_book();
    game.close_mod_screen();
    game.mod_container_viewers.clear();
    game.kept_block_entities.get_mut().clear();
    game.close_container();
    game.station = None;
    game.container = None;
    game.craft_table = None;
    game.sign_edit = None;
    game.book = None;
    game.command_block_screen = None;

    bench_accum(Phase::SpawnNbt, t_entities);
    let entities_ms = (std::time::Instant::now() - t_entities).as_secs_f64() * 1000.0;
    (blocks_ms, containers_ms, entities_ms)
}


pub fn restore_player_motion(
    m: &mut horizon_client::motion::PlayerMotion,
    gs: &GuestSnapshot,
    policy: &RollbackPolicy,
    snap_game_time: i64,
) {
    let keep_pos = (
        m.position,
        m.old_position,
        m.yaw,
        m.head_yaw,
        m.pitch,
        m.ground,
        m.pose,
        m.dimensions,
        m.scale,
    );
    let keep_mot = (
        m.velocity,
        m.fall_distance,
        m.sprinting,
        m.sprint_input,
        m.shift_key_down,
        m.local_crouching,
        m.fall_flying,
        m.fall_fly_ticks,
        m.glide_ending,
        m.swimming,
        m.stuck_multiplier,
        m.piston,
        m.impulse,
    );
    let keep_hp = (
        m.health.health(),
        m.health.absorption(),
        m.fire_ticks,
        m.air,
        m.ticks_frozen,
    );
    let keep_food = m.health.food;
    let keep_abil = (
        m.invulnerable,
        m.may_fly,
        m.spectator,
        m.flying,
        m.flying_speed,
    );

    if let Some(saved_m) = &gs.motion {
        *m = saved_m.clone();
        if !policy.player_position {
            m.position = keep_pos.0;
            m.old_position = keep_pos.1;
            m.yaw = keep_pos.2;
            m.head_yaw = keep_pos.3;
            m.pitch = keep_pos.4;
            m.ground = keep_pos.5;
            m.pose = keep_pos.6;
            m.dimensions = keep_pos.7;
            m.scale = keep_pos.8;
        }
        if !policy.player_motion {
            m.velocity = keep_mot.0;
            m.fall_distance = keep_mot.1;
            m.sprinting = keep_mot.2;
            m.sprint_input = keep_mot.3;
            m.shift_key_down = keep_mot.4;
            m.local_crouching = keep_mot.5;
            m.fall_flying = keep_mot.6;
            m.fall_fly_ticks = keep_mot.7;
            m.glide_ending = keep_mot.8;
            m.swimming = keep_mot.9;
            m.stuck_multiplier = keep_mot.10;
            m.piston = keep_mot.11;
            m.impulse = keep_mot.12;
        }
        if !policy.player_health {
            let _ = m.set_health(keep_hp.0.max(1.0), false);
            let _ = m.internal_set_absorption(keep_hp.1);
            m.fire_ticks = keep_hp.2;
            m.air = keep_hp.3;
            m.ticks_frozen = keep_hp.4;
        } else {
            let _ = m.set_health(gs.health.max(1.0), false);
            let _ = m.internal_set_absorption(gs.absorption);
        }
        if !policy.player_hunger {
            m.health.food = keep_food;
        }
        if !policy.player_abilities {
            m.invulnerable = keep_abil.0;
            m.may_fly = keep_abil.1;
            m.spectator = keep_abil.2;
            m.flying = keep_abil.3;
            m.flying_speed = keep_abil.4;
        }
    } else {
        let is_invuln = gs.game_mode == 1 || gs.game_mode == 3;
        let is_spectator = gs.game_mode == 3;
        if let Some(tag) = &gs.saved {
            let _ = m.apply_saved_attributes(tag.get("attributes"));
        }
        if policy.player_abilities {
            m.invulnerable = is_invuln;
            m.may_fly = is_invuln || gs.allow_flight;
            m.spectator = is_spectator;
            m.flying = gs.flying;
            m.flying_speed = gs.flying_speed;
        }
        if policy.player_position {
            let pos = Vec3::new(gs.position[0], gs.position[1], gs.position[2]);
            m.position = pos;
            m.old_position = pos;
            m.yaw = gs.yaw;
            m.head_yaw = gs.head_yaw;
            m.pitch = gs.pitch;
            m.ground = gs.ground;
            m.sleeping = gs.sleeping;
        }
        if policy.player_motion {
            m.velocity = gs.velocity;
            m.fall_distance = gs.fall_distance;
            let _ = m.set_sprinting(gs.sprinting);
            m.shift_key_down = gs.sneaking;
            m.local_crouching = gs.sneaking;
            m.fall_flying = gs.fall_flying;
            if !gs.fall_flying {
                m.fall_fly_ticks = 0;
            }
            m.glide_ending = false;
            m.swimming = false;
            m.stuck_multiplier = Vec3::ZERO;
            m.piston = Default::default();
            m.impulse = Default::default();
            m.spawn_extra_particles_on_fall = false;
            m.auto_spin_attack_ticks = 0;
            m.auto_spin_attack_dmg = 0.0;
            m.fluids = Default::default();
            m.in_powder_snow = false;
            m.was_in_powder_snow = false;
        }
        if policy.player_health {
            m.fire_ticks = gs.fire_ticks;
            m.air = gs.air;
            m.ticks_frozen = gs.ticks_frozen;
            let _ = m.set_health(gs.health.max(1.0), false);
            let _ = m.internal_set_absorption(gs.absorption);
        }
        if policy.player_hunger {
            m.health.food.food = gs.food;
            m.health.food.saturation = gs.saturation;
            m.health.food.exhaustion = gs.exhaustion;
            m.health.food.timer = gs.food_timer;
        }
    }

    m.events.clear();
    m.health.dead = false;
    m.health.game_time = snap_game_time;
    m.health.hurt.no_action_time = 0;
    m.health.hurt.cooldown = 0;
    m.health.hurt.last_hurt = 0.0;
    m.health.hurt.hurt_duration = 0;
    m.health.hurt.hurt_time = 0;
    m.health.hurt.last_source = None;
    m.health.hurt.last_stamp = 0;
    m.health.hurt_animation_time = 0;
    m.health.hurt_dir = 0.0;
    m.health.indicated_dir = None;
}

pub fn restore_offline_files(saved: &HashMap<PathBuf, Vec<u8>>, restore_stats: bool) {
    for (path, bytes) in saved {
        let is_stat = path.to_string_lossy().contains("stats");
        if is_stat && !restore_stats {
            continue;
        }
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, bytes);
    }
}

pub fn restore_players_on_rollback(
    game: &mut Game<'_>,
    snap: &TimelineSnapshot,
    prev_dim: Dim,
    target_dim: Dim,
) {
    let policy = &snap.policy;
    let net_clock_rate = game.network_clock_rate();
    if let Some(mut host) = game.lan.take() {
        if policy.server_world_border && prev_dim != target_dim {
            host.border_sent = None;
        }
        if policy.entities_presence {
            host.mob_players = snap.mob_players.clone();
        }
        host.states.clear();
        host.states_next_entity = None;
        host.broken.clear();
        host.commands.clear();
        host.poses.clear();
        host.quiet.clear();
        host.waypoints.clear();
        host.waypoint_dead.clear();
        host.idle_states = Default::default();
        host.hub.native_advancement_grants.clear();
        for gi in 0..host.hub.guests.len() {
            if !host.hub.guests[gi].placed {
                continue;
            }
            let uuid = host.hub.guests[gi].uuid;
            let conn = host.hub.guests[gi].conn;
            let tracked = host.hub.guests[gi].tracker.ids();
            if !tracked.is_empty() {
                host.hub.guests[gi]
                    .send(&C::RemoveEntities(play::RemoveEntities { ids: tracked }));
                host.hub.guests[gi].tracker.clear();
            }

            let mut close_windows = vec![0i32];
            if let Some(m) = &host.hub.guests[gi].menu {
                close_windows.push(m.window);
            }
            if policy.player_inventory {
                if let Some(play_state) = host.play.get_mut(&conn) {
                    if let Some(lec) = play_state.lectern.take() {
                        close_windows.push(lec.window);
                    }
                    if let Some(merch) = play_state.merchant.take() {
                        close_windows.push(merch.window);
                    }
                    if let Some(mw) = play_state.mount_window.take() {
                        close_windows.push(mw.window);
                    }
                }
                host.hub.close_container(conn);
            } else {
                host.hub.close_container(conn);
            }
            close_windows.sort_unstable();
            close_windows.dedup();
            for w in close_windows {
                host.hub.guests[gi]
                    .send(&C::ContainerClose(play::ContainerClose { container: w }));
            }
            if prev_dim != target_dim {
                host.hub.guests[gi].send(&C::StopSound(play::StopSound {
                    source: None,
                    sound: None,
                }));
            }
            host.hub.guests[gi].landing = false;

            let is_singleplayer = host.hub.guests.len() == 1
                || host.owner.as_ref().is_some_and(|o| o.uuid == uuid);
            let guest_snap = snap.guests.get(&uuid).or_else(|| {
                if is_singleplayer {
                    snap.guests.values().next()
                } else {
                    None
                }
            });

            if let Some(gs) = guest_snap {
                let ent_id = host.hub.guests[gi].entity_id as i32;
                let dim_changed =
                    policy.player_position && host.hub.guests[gi].dimension != gs.dimension;
                let old_effects: Vec<&'static str> = if policy.player_potion_effects {
                    let mut ids = std::collections::HashSet::new();
                    for e in &host.hub.guests[gi].effects.list {
                        ids.insert(e.id);
                    }
                    for s in &host.hub.guests[gi].sent_effects {
                        ids.insert(s.id);
                    }
                    if is_singleplayer {
                        for e in &game.potions.effects.list {
                            ids.insert(e.id);
                        }
                    }
                    ids.into_iter().collect()
                } else {
                    Vec::new()
                };
                {
                    let g = &mut host.hub.guests[gi];
                    if policy.player_position {
                        g.dimension = gs.dimension.clone();
                        g.position = gs.position;
                        g.previous_position = gs.position;
                        g.first_good = gs.position;
                        g.yaw = gs.yaw;
                        g.pitch = gs.pitch;
                        g.head_yaw = gs.head_yaw;
                        g.on_ground = gs.on_ground;
                    }
                    if policy.player_abilities {
                        g.game_mode = gs.game_mode;
                        g.previous_game_mode = gs.previous_game_mode;
                        g.flying = gs.flying;
                        g.flying_speed = gs.flying_speed;
                        g.allow_flight = gs.allow_flight;
                    }
                    if policy.player_motion {
                        g.sprinting = gs.sprinting;
                        g.sneaking = gs.sneaking;
                        g.fall_flying = gs.fall_flying;
                        g.client_is_floating = false;
                        g.above_ground_ticks = 0;
                        g.rests_on_ground = gs.on_ground;
                        g.moves.clear();
                        g.moves_from_ground = gs.on_ground;
                        g.known_movement = [0.0; 3];
                    }
                    g.sleeping = gs.sleeping;
                    g.shoulders = gs.shoulders;
                    g.living_flags = gs.living_flags;
                    g.stuck = gs.stuck;
                    g.bed = gs.bed;
                    g.woke_from = None;
                    g.sent_bed = None;
                    g.sleep_timer = gs.sleep_timer;

                    let prev_vehicle = g.vehicle;
                    g.vehicle = gs.vehicle;
                    g.vehicle_order = gs.vehicle_order;
                    g.vehicle_good = gs.vehicle_good;
                    g.vehicle_rests = false;
                    g.vehicle_floating = false;
                    g.above_ground_vehicle_ticks = 0;
                    if prev_vehicle != gs.vehicle {
                        if let Some(old_v) = prev_vehicle {
                            g.send(&C::SetPassengers(play::SetPassengers {
                                vehicle: old_v as i32,
                                passengers: Vec::new(),
                            }));
                        }
                        if let Some(new_v) = gs.vehicle {
                            g.send(&C::SetPassengers(play::SetPassengers {
                                vehicle: new_v as i32,
                                passengers: vec![g.entity_id],
                            }));
                        }
                    }

                    if policy.player_spawn_point {
                        g.spawn = gs.spawn;
                        g.respawn_elsewhere = gs.respawn_elsewhere.clone();
                    }
                    g.last_death = gs.last_death.clone();
                    if policy.player_health {
                        g.health = gs.health.max(1.0);
                        g.saved_absorption = Some(gs.absorption);
                    }
                    if policy.player_hunger {
                        g.food = gs.food;
                        g.saturation = gs.saturation;
                    }
                    if policy.player_experience {
                        g.xp_level = gs.xp_level;
                        g.xp_progress = gs.xp_progress;
                        g.xp_total = gs.xp_total;
                        g.xp_seed = gs.xp_seed;
                    }
                    if policy.player_inventory {
                        g.inventory = gs.inventory.clone();
                        g.armor = gs.armor.clone();
                        g.offhand = gs.offhand.clone();
                        g.selected = gs.selected;
                        g.craft_grid = gs.craft_grid.clone();
                        g.craft_result = gs.craft_result.clone();
                        g.carried = gs.carried.clone();
                    }
                    if policy.player_ender_chest {
                        g.ender_items = gs.ender_items.clone();
                    }
                    if policy.player_potion_effects {
                        g.effects.list = gs.effects.clone();
                        g.effects.tick_count = gs.effects_tick_count;
                        g.effects.changes = gs.effects_changes;
                    }
                    if policy.player_recipe_book {
                        g.recipe_book = gs.recipe_book.clone();
                        g.send(&C::RecipeBookSettings(recipes::RecipeBookSettings {
                            books: std::array::from_fn(|idx| {
                                (g.recipe_book.open[idx], g.recipe_book.filtering[idx])
                            }),
                        }));
                    }
                    g.advancements = gs.advancements.clone();
                    g.advancements_visible.clear();
                    g.advancements_changed.clear();
                    g.dead = false;
                    g.death_time = 0;
                    g.loading = false;
                    g.load_timeout = 0;
                    g.sent_health = None;
                    g.sent_xp = None;
                    g.awaiting_teleport = None;
                    g.send(&C::SetHealth(play::SetHealth {
                        health: g.health,
                        food: g.food,
                        saturation: g.saturation,
                    }));
                    g.send(&C::GameEvent(play::GameEvent {
                        event: 3,
                        param: gs.game_mode as f32,
                    }));
                    g.send(&g.abilities());
                    g.seen_credits = gs.seen_credits;
                    g.post_effects = gs.post_effects.clone();
                    g.post_effects_dirty = true;
                    g.attachments = gs.attachments.clone();
                    g.saved = gs.saved.clone();
                    g.anticheat = Default::default();
                    g.replay = None;
                    if let Ok(mut ch) = g.changes.lock() {
                        ch.clear();
                    }
                    g.sent_air = (-1, -1.0);
                    g.sent_frozen = -1;
                    if snap.policy.world_weather {
                        let rain_level = if snap.weather.raining { 1.0 } else { 0.0 };
                        let thunder_level = if snap.weather.thundering { 1.0 } else { 0.0 };
                        g.send(&C::GameEvent(play::GameEvent {
                            event: if snap.weather.raining { 2 } else { 1 },
                            param: 0.0,
                        }));
                        g.send(&C::GameEvent(play::GameEvent {
                            event: 7,
                            param: rain_level,
                        }));
                        g.send(&C::GameEvent(play::GameEvent {
                            event: 8,
                            param: thunder_level,
                        }));
                    }
                    g.sent_shared ^= -128;
                    g.sent_shoulders = [Some(-999), Some(-999)];
                    g.loaded_body = Some(SavedBody {
                        fire_ticks: gs.fire_ticks,
                        air: gs.air,
                        fall_distance: gs.fall_distance,
                        velocity: [gs.velocity.x, gs.velocity.y, gs.velocity.z],
                        food_exhaustion: gs.exhaustion,
                        food_tick_timer: gs.food_timer,
                        ticks_frozen: gs.ticks_frozen,
                    });
                    let synced_attrs = g.motion.as_mut().map(|m| {
                        restore_player_motion(m, gs, policy, snap.game_time);
                        horizon_client::lan::attributes::syncable(&m.attributes)
                    });
                    if let Some(values) = synced_attrs
                        && !values.is_empty()
                    {
                        g.send(&C::UpdateAttributes(play::UpdateAttributes {
                            id: g.entity_id,
                            values,
                        }));
                    }
                    let pose_now = g.pose();
                    g.sent_pose = pose_now;
                    let mut shared_flags: i8 = 0;
                    if gs.fire_ticks > 0 {
                        shared_flags |= 0x01;
                    }
                    if gs.sneaking {
                        shared_flags |= 0x02;
                    }
                    if gs.sprinting {
                        shared_flags |= 0x08;
                    }
                    if gs.fall_flying {
                        shared_flags |= 0x80u8 as i8;
                    }

                    g.send(&C::SetEntityData(play::SetEntityData {
                        id: g.entity_id,
                        values: vec![
                            (
                                0,
                                horizon_protocol::entity_data::serializer::BYTE,
                                horizon_protocol::entity_data::Value::Byte(shared_flags),
                            ),
                            (
                                6,
                                horizon_protocol::entity_data::serializer::POSE,
                                horizon_protocol::entity_data::Value::Id(pose_now.id()),
                            ),
                            (
                                7,
                                horizon_protocol::entity_data::serializer::INT,
                                horizon_protocol::entity_data::Value::Int(gs.ticks_frozen),
                            ),
                            (
                                8,
                                horizon_protocol::entity_data::serializer::BYTE,
                                horizon_protocol::entity_data::Value::Byte(g.living_flags),
                            ),
                            (
                                12,
                                horizon_protocol::entity_data::serializer::INT,
                                horizon_protocol::entity_data::Value::Int(g.stuck.0),
                            ),
                            (
                                13,
                                horizon_protocol::entity_data::serializer::INT,
                                horizon_protocol::entity_data::Value::Int(g.stuck.1),
                            ),
                        ],
                    }));
                    if policy.player_inventory {
                        g.send(&C::SetHeldSlot(play::SetHeldSlot {
                            slot: gs.selected as i32,
                        }));
                    }

                    if let Some(active_snap_chunks) = snap.levels.get(&game.dim).map(|l| &l.chunks)
                    {
                        let forget: Vec<_> = g.sent_chunks.iter().copied().collect();
                        for (x, z) in forget {
                            let in_snap = active_snap_chunks.contains_key(&(x, z));
                            if !in_snap {
                                g.sent_chunks.remove(&(x, z));
                                g.send(&C::ForgetLevelChunk(play::ForgetLevelChunk {
                                    pos: [x, z],
                                }));
                            }
                        }
                    }

                    if policy.server_game_rules {
                        g.send(&C::TickingState(play::TickingState {
                            rate: snap.clock_rate,
                            frozen: snap.clock_frozen,
                        }));
                    }
                    if policy.world_difficulty {
                        g.send(&C::ChangeDifficulty(play::ChangeDifficulty {
                            difficulty: i32::from(snap.difficulty),
                            locked: snap.difficulty_locked,
                        }));
                    }
                    if policy.world_spawn
                        && let Some(pos) = snap.world_spawn
                    {
                        g.send(&C::SetDefaultSpawnPosition(play::SetDefaultSpawnPosition {
                            pos,
                            yaw: snap.world_spawn_angle[0],
                        }));
                    }

                    if policy.server_bossbars
                        && dim_changed
                        && Dim::from_id(&gs.dimension) != Dim::End
                    {
                        let dragon_bar_id =
                            horizon_client::bossbar::stable_uuid("minecraft:ender_dragon");
                        g.send(&C::BossEvent(play::BossEvent {
                            id: dragon_bar_id,
                            action: play::BossAction::Remove,
                        }));
                    }
                }

                let mut cd_packets: Vec<(String, i32)> = Vec::new();
                if let Some(play_state) = host.play.get_mut(&conn) {
                    let prev_shield_cd = play_state.shield_cooldown;
                    let prev_cooldowns = std::mem::take(&mut play_state.cooldowns);
                    let prev_stats = std::mem::take(&mut play_state.stats);
                    let prev_hook = play_state.hook.take();
                    let prev_left_game = play_state.left_game;
                    let prev_menus = if !policy.player_inventory {
                        Some((
                            play_state.lectern.take(),
                            play_state.merchant.take(),
                            play_state.mount_window.take(),
                        ))
                    } else {
                        None
                    };

                    *play_state = Default::default();
                    play_state.left_game = prev_left_game;

                    if let Some((lec, merch, mw)) = prev_menus {
                        play_state.lectern = lec;
                        play_state.merchant = merch;
                        play_state.mount_window = mw;
                    }

                    if policy.player_cooldowns {
                        let old_cds = extract_active_cooldowns(&prev_cooldowns);
                        let new_cds = extract_active_cooldowns(&gs.cooldowns);
                        for (old_grp, _) in &old_cds {
                            if !new_cds.iter().any(|(new_grp, _)| new_grp == old_grp) {
                                cd_packets.push((old_grp.to_string(), 0));
                            }
                        }
                        for (new_grp, ticks) in new_cds {
                            cd_packets.push((new_grp.to_string(), ticks));
                        }
                        play_state.shield_cooldown = gs.shield_cooldown;
                        play_state.cooldowns = gs.cooldowns.clone();
                    } else {
                        play_state.shield_cooldown = prev_shield_cd;
                        play_state.cooldowns = prev_cooldowns;
                    }

                    if policy.player_stats {
                        play_state.stats.values = gs.stats.clone();
                        play_state.stats.mark_all_dirty();
                        play_state.stats.events.clear();
                    } else {
                        play_state.stats = prev_stats;
                    }

                    if policy.entities_presence {
                        if let Some(hs) = &gs.hook {
                            let mut h = prev_hook.unwrap_or_else(|| {
                                fishing::Hook::rreturn_create_full(
                                    hs.id,
                                    hs.position,
                                    hs.previous,
                                    hs.velocity,
                                    hs.rng_state,
                                    hs.nibble,
                                    hs.time_until_lured,
                                    hs.time_until_hooked,
                                    hs.fish_angle,
                                    hs.open_water,
                                    hs.state_bobbing,
                                )
                            });
                            h.position = Vec3::new(hs.position[0], hs.position[1], hs.position[2]);
                            h.previous = Vec3::new(hs.previous[0], hs.previous[1], hs.previous[2]);
                            h.velocity = Vec3::new(hs.velocity[0], hs.velocity[1], hs.velocity[2]);
                            h.nibble = hs.nibble;
                            h.time_until_lured = hs.time_until_lured;
                            h.time_until_hooked = hs.time_until_hooked;
                            h.fish_angle = hs.fish_angle;
                            h.open_water = hs.open_water;
                            if hs.state_bobbing {
                                h.state = fishing::State::Bobbing;
                            }
                            if hs.rng_state != 0 {
                                h.random = LegacyRandom::from_state(hs.rng_state);
                            }
                            play_state.hook.replace(h);
                        }
                    } else if let Some(h) = prev_hook {
                        play_state.hook.replace(h);
                    } else {
                        play_state.hook = None;
                    }
                }
                for (group, duration) in cd_packets {
                    host.hub.guests[gi].send(&C::Cooldown(play::Cooldown { group, duration }));
                }

                if policy.player_abilities {
                    host.hub
                        .set_game_mode(conn, gs.game_mode, &game.world, Some(game.collision));
                }
                if policy.player_position {
                    if dim_changed {
                        let target_dim = Dim::from_id(&gs.dimension);
                        game.level_teleports
                            .push(super::super::server_travel::LevelTeleport {
                                conn,
                                dim: target_dim,
                                at: gs.position,
                                rotation: Some([gs.yaw, gs.pitch]),
                                vehicle: None,
                                cause: None,
                            });
                    } else {
                        host.hub.teleport(gi, Some(gs.position));
                    }
                }
                if policy.player_inventory {
                    host.hub.send_inventory(gi);
                }
                if policy.player_potion_effects {
                    for old_id in old_effects {
                        if !gs.effects.iter().any(|new_e| new_e.id == old_id) {
                            let full_id = if old_id.contains(':') {
                                old_id.to_string()
                            } else {
                                format!("minecraft:{}", old_id)
                            };
                            if let Some(effect_id) = host.hub.registry_id("minecraft:mob_effect", &full_id) {
                                let target_id = host.hub.guests[gi].entity_id;
                                host.hub.guests[gi].send(&C::RemoveMobEffect(play::RemoveMobEffect {
                                    id: target_id,
                                    effect: effect_id,
                                }));
                            }
                        }
                    }
                    host.hub.send_active_effects(gi);
                }
                if policy.entities_presence {
                    if let Some(hs) = &gs.hook {
                        if is_singleplayer || host.owner.as_ref().is_some_and(|o| o.uuid == uuid) {
                            game.rreturn_restore_hook_full(
                                hs.id,
                                hs.position,
                                hs.previous,
                                hs.velocity,
                                hs.rng_state,
                                hs.nibble,
                                hs.time_until_lured,
                                hs.time_until_hooked,
                                hs.fish_angle,
                                hs.open_water,
                                hs.state_bobbing,
                            );
                        } else if let Some(h) = game.hook.as_mut() {
                            h.position = Vec3::new(hs.position[0], hs.position[1], hs.position[2]);
                            h.previous = Vec3::new(hs.previous[0], hs.previous[1], hs.previous[2]);
                            h.velocity = Vec3::new(hs.velocity[0], hs.velocity[1], hs.velocity[2]);
                            h.nibble = hs.nibble;
                            h.time_until_lured = hs.time_until_lured;
                            h.time_until_hooked = hs.time_until_hooked;
                            h.fish_angle = hs.fish_angle;
                            h.open_water = hs.open_water;
                            if hs.state_bobbing {
                                h.state = fishing::State::Bobbing;
                            }
                            if hs.rng_state != 0 {
                                h.random = LegacyRandom::from_state(hs.rng_state);
                            }
                        } else {
                            game.spawn_remote_hook(
                                hs.id,
                                Vec3::new(hs.position[0], hs.position[1], hs.position[2]),
                                Vec3::new(hs.velocity[0], hs.velocity[1], hs.velocity[2]),
                                ent_id,
                            );
                        }
                    } else if let Some(h) = game.hook.take() {
                        game.remove_remote_hook(h.id());
                    }
                }

                host.hub.flush_progress(conn);
            } else if !policy.preserve_new_player_inventory {
                if let Some(play_state) = host.play.get_mut(&conn) {
                    *play_state = Default::default();
                }
                {
                    let g = &mut host.hub.guests[gi];
                    g.inventory = vec![None; 36];
                    g.armor = [None, None, None, None];
                    g.offhand = None;
                    g.ender_items = vec![None; 27];
                    g.carried = None;
                }
                host.hub.send_inventory(gi);
            }
        }
        if !game.level_teleports.is_empty() {
            game.run_level_teleports(&mut host);
        }
        game.server_trips.clear();
        game.teleport_notes.clear();
        game.spawn_wait.clear();
        for gi in 0..host.hub.guests.len() {
            let conn = host.hub.guests[gi].conn;
            {
                let g = &mut host.hub.guests[gi];
                g.landing = false;
                g.loading = false;
                g.load_timeout = 0;
            }
            if let Some(play_state) = host.play.get_mut(&conn) {
                play_state.portal = Default::default();
            }
        }
        game.portals = Default::default();
        if policy.player_inventory {
            host.hub.native_menu_events.clear();
        }
        host.hub.native_tracking.clear();
        host.hub.attachment_snapshots.clear();
        if let Some(far) = host.hub.far.as_mut() {
            far.forget_level();
        }
        let _ = horizon_client::lan::handoff::take_changed();
        if policy.world_time {
            // 1.21.7 ships no `minecraft:world_clock` registry: the sync copy
            // synthesizes the overworld entry as its only entry (id 0), and the
            // Hub's own time_packet falls back to 0 the same way.
            let overworld_clock = 0;
            let packet = horizon_protocol::packets::play::Clientbound::SetTime(
                horizon_protocol::packets::play::SetTime {
                    game_time: game.world.game_time,
                    clocks: vec![horizon_protocol::packets::play::ClockState {
                        clock: overworld_clock,
                        total_ticks: game.world.day_time,
                        partial_tick: 0.0,
                        rate: net_clock_rate,
                    }],
                },
            );
            host.hub.broadcast_level(&packet);
        }
        host.hub.synced.clear();
        game.lan = Some(host);
    }
    game.guest_packets.clear();
    game.guest_entity_events.clear();
    game.guest_player_sounds.clear();
    game.guest_block_sounds.clear();
    game.guest_cooldowns.clear();
    game.save_after_guest_turn = false;
    game.rotation_forced = false;

    if let Some(gs) = snap.guests.values().next() {
        if policy.player_abilities {
            game.set_mode_id(gs.game_mode);
        }
        if policy.player_cooldowns {
            game.shield_cooldown = gs.shield_cooldown;
            game.cooldowns = gs.cooldowns.clone();
        }
        if let Some(p) = game.player.as_mut() {
            restore_player_motion(p, gs, policy, snap.game_time);
            p.client_side = true;
        }
        if policy.player_inventory {
            game.location_armor = game.armor.clone();
            game.apply_enchantment_attributes();
        }
        if policy.player_potion_effects {
            game.potions.effects.list = gs.effects.clone();
            game.potions.effects.tick_count = gs.effects_tick_count;
            game.potions.effects.changes = gs.effects_changes;
            game.level.active_effects = game.potions.effects.saved();
        }
        if policy.player_potion_effects || policy.player_inventory {
            game.potions.applied.clear();
            game.apply_effect_status();
        }
    }

    game.ui.death_time = 0;
    game.ui.died_at = None;
    game.ui.death_confirm = None;
    game.item_activation.reset();
    game.titles = Default::default();
    game.flash = 0;
    game.screen = super::super::Screen::Playing;
    game.boss_overlay.reset();
    if policy.server_bossbars {
        game.bosses.sent.clear();
        game.publish_boss_bars();
    }
    game.using = snap.client_using;
    game.use_duration = snap.client_use_duration;
    game.crossbow_sounds = snap.client_crossbow_sounds;
}


pub fn apply_client_level_rollback(game: &mut Game<'_>, slot: &str) {
    let t_start = std::time::Instant::now();
    let _ = game.stop_remote_mining();
    if let Some(r) = game.remote.as_mut() {
        r.rreturn_reset_client_state();
    }
    for (_, sound_id) in std::mem::take(&mut game.jukebox_sounds) {
        game.audio.stop_and_release(sound_id);
    }
    game.mount_menu_reset();
    game.mount = Default::default();
    game.ender_open = None;
    game.close_sign_editor();
    game.close_dialogs();
    game.close_book();
    game.close_mod_screen();
    game.kept_block_entities.get_mut().clear();
    game.close_container();
    game.carried = None;
    game.craft_grid.fill(None);
    game.craft_size = 2;
    game.station = None;
    game.container = None;
    game.craft_table = None;
    game.sign_edit = None;
    game.book = None;
    game.command_block_screen = None;
    game.mining = None;
    game.clicks.miss_time = 0;
    game.hotbar_pop = [0; 10];
    let prev_vignette = if game.screen_fx.vignette_brightness >= 0.99 {
        0.0
    } else {
        game.screen_fx.vignette_brightness
    };
    game.screen_fx = Default::default();
    game.screen_fx.vignette_brightness = prev_vignette;
    game.sculk.darkness = Default::default();
    game.stop_emote();
    game.clear_remote_hooks();
    game.end.clear_remote_eyes();
    game.maps = Default::default();
    game.recipe_ui.reset_screen();
    game.snap_player_model_pitch();
    game.water_plane_scan.set(None);
    game.water_plane_memo.set(None);
    game.adv.toasts.clear();
    game.cart_sounds.clear();
    game.riding_cart_sounds = None;
    game.pad.menu.stop_craft();
    game.pad_clear_focus();
    game.far_beacons.clear();
    game.test_highlights.clear();
    game.spawner_tick_positions.clear();
    game.trial_spawner_tick_positions.clear();
    game.particles.clear();
    game.particles.sounds.clear();
    game.pickups.clear();
    game.transient_blocks.clear();
    game.destroying.clear();
    game.item_activation.reset();
    game.titles = Default::default();
    game.flash = 0;

    let client_snap = match get_client_slot_snapshot_clone(slot) {
        Some(s) => s,
        None => {
            let (px, pz) = game
                .player
                .as_ref()
                .map(|p| ((p.position.x as i32) >> 4, (p.position.z as i32) >> 4))
                .unwrap_or((0, 0));

            let mut candidate_chunks: HashSet<(i32, i32)> =
                game.world.modified.iter().copied().collect();
            for dz in -3..=3 {
                for dx in -3..=3 {
                    candidate_chunks.insert((px + dx, pz + dz));
                }
            }

            let mut diffs = Vec::new();
            let mut changed_biomes = Vec::new();
            for (cx, cz) in candidate_chunks {
                if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)) {
                    if let Some(disk_chunk) =
                        game.save
                            .load(cx, cz, game.pack.assets.registry, game.res.biomes())
                    {
                        let min_y = disk_chunk.min_y();
                        for (s_idx, disk_sec) in disk_chunk.sections.iter().enumerate() {
                            let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                                continue;
                            };
                            if disk_sec.biomes != live_sec.biomes {
                                changed_biomes.push((cx, cz, s_idx, disk_sec.biomes.clone()));
                            }
                            if disk_sec.blocks == live_sec.blocks {
                                continue;
                            }
                            let y_base = min_y + (s_idx as i32) * 16;
                            let x_base = cx * 16;
                            let z_base = cz * 16;
                            for sy in 0..16 {
                                for sz in 0..16 {
                                    for sx in 0..16 {
                                        let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                                        let want = disk_sec.get(idx);
                                        let current = live_sec.get(idx);
                                        if current != want {
                                            diffs.push((
                                                x_base + sx,
                                                y_base + sy,
                                                z_base + sz,
                                                current,
                                                want,
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let dirty_before = game.world.dirty_sections.len();
            for &(x, y, z, _, want) in &diffs {
                let _ = game.world.set(x, y, z, BlockStateId(want));
            }
            if !changed_biomes.is_empty() {
                let num_sections = game.world.layout().sections() as i32;
                for (cx, cz, s_idx, biomes) in changed_biomes {
                    if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)).cloned() {
                        let mut chunk = (*live_chunk).clone();
                        if let Some(sec_arc) = chunk.sections.get_mut(s_idx) {
                            Arc::make_mut(sec_arc).biomes = biomes;
                        }
                        game.world.chunks.insert((cx, cz), Arc::new(chunk));
                    }
                    for dz in -1..=1 {
                        for dy in -1..=1 {
                            for dx in -1..=1 {
                                let s = s_idx as i32 + dy;
                                if (0..num_sections).contains(&s) {
                                    game.world.dirty_sections.insert((cx + dx, s, cz + dz));
                                }
                            }
                        }
                    }
                }
                game.world.revision = game.world.revision.wrapping_add(1);
            }
            let dirty_marked = game.world.dirty_sections.len().saturating_sub(dirty_before);
            let elapsed_ms = (t_start.elapsed().as_nanos() as f64) / 1_000_000.0;

            sync_client_epoch();

            let mut report = format!(
                "[RReturn][Client-Spark] === CLIENT ROLLBACK [{slot}]: {elapsed_ms:.2} ms ===\n\
                 |-- Source: Disk Fallback (RAM Cache MISS)\n\
                 |-- Blocks Changed ({}):",
                diffs.len()
            );
            for &(x, y, z, old_id, new_id) in diffs.iter().take(10) {
                let old_name = game.res.facts().get(BlockStateId(old_id)).name.clone();
                let new_name = game.res.facts().get(BlockStateId(new_id)).name.clone();
                report.push_str(&format!(
                    "\n|   |-- [{x}, {y}, {z}]: {old_name} ({old_id}) -> {new_name} ({new_id})"
                ));
            }
            if diffs.len() > 10 {
                report.push_str(&format!("\n|   |-- ... and {} more", diffs.len() - 10));
            }
            report.push_str(&format!("\n|-- Dirty Sections Marked: {dirty_marked}"));
            log::info!("{report}");
            append_to_rreturn_log(&game.world_root, &report);
            return;
        }
    };

    if game.dim != client_snap.dim {
        let elapsed_ms = (t_start.elapsed().as_nanos() as f64) / 1_000_000.0;
        let report = format!(
            "[RReturn][Client-Spark] === CLIENT ROLLBACK [{slot}]: {elapsed_ms:.2} ms ===\n\
             |-- Status: Dimension Mismatch (game: {}, snap: {})\n\
             |-- Blocks Changed: 0",
            game.dim.id(),
            client_snap.dim.id()
        );
        log::info!("{report}");
        append_to_rreturn_log(&game.world_root, &report);
        return;
    }

    let old_chunks: FxHashMap<(i32, i32), Arc<Chunk>> = (&*game.world.chunks).clone();
    let chunks_total = client_snap.chunks.len();
    let mut chunks_skipped_ptr = 0usize;
    let mut chunks_evaluated = 0usize;
    let mut sections_total = 0usize;
    let mut sections_skipped_ptr = 0usize;
    let mut sections_skipped_uniform = 0usize;
    let mut sections_skipped_eq = 0usize;
    let mut sections_evaluated = 0usize;
    let mut changed_coords = Vec::new();
    let mut changed_biomes = Vec::new();

    let (px, pz) = game
        .player
        .as_ref()
        .map(|p| ((p.position.x as i32) >> 4, (p.position.z as i32) >> 4))
        .unwrap_or((0, 0));

    let candidate_chunks: Option<HashSet<(i32, i32)>> = if slot == "scrub" {
        let mut touched = HashSet::new();
        with_scrub_ring(|ring| {
            for frame in ring.frames.iter() {
                for delta in &frame.block_deltas {
                    touched.insert((delta.x >> 4, delta.z >> 4));
                }
                for swap in &frame.section_swaps {
                    touched.insert((swap.cx, swap.cz));
                }
                for b in &frame.biome_deltas {
                    touched.insert((b.cx, b.cz));
                }
            }
        });
        for &c in game.world.modified.iter() {
            touched.insert(c);
        }
        for dz in -4..=4 {
            for dx in -4..=4 {
                touched.insert((px + dx, pz + dz));
            }
        }
        Some(touched)
    } else {
        None
    };

    let mut chunk_keys: Vec<(i32, i32)> = client_snap
        .chunks
        .keys()
        .copied()
        .filter(|coord| candidate_chunks.as_ref().map_or(true, |set| set.contains(coord)))
        .collect();
    chunk_keys.sort_unstable_by_key(|&(cx, cz)| (cx - px).abs().max((cz - pz).abs()));

    let t_scan = std::time::Instant::now();
    for &(cx, cz) in &chunk_keys {
        let snap_chunk = &client_snap.chunks[&(cx, cz)];
        if let Some(live_chunk) = old_chunks.get(&(cx, cz)) {
            if Arc::ptr_eq(live_chunk, snap_chunk) {
                chunks_skipped_ptr += 1;
                continue;
            }
            chunks_evaluated += 1;
            let min_y = snap_chunk.min_y();
            for (s_idx, snap_sec) in snap_chunk.sections.iter().enumerate() {
                sections_total += 1;
                let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                    continue;
                };
                if Arc::ptr_eq(live_sec, snap_sec) {
                    sections_skipped_ptr += 1;
                    continue;
                }
                if snap_sec.biomes != live_sec.biomes {
                    changed_biomes.push((cx, cz, s_idx, snap_sec.biomes.clone()));
                }
                if let (Some(u1), Some(u2)) =
                    (snap_sec.blocks.uniform(), live_sec.blocks.uniform())
                {
                    if u1 == u2 {
                        sections_skipped_uniform += 1;
                        continue;
                    }
                }
                if snap_sec.blocks == live_sec.blocks {
                    sections_skipped_eq += 1;
                    continue;
                }
                sections_evaluated += 1;

                let y_base = min_y + (s_idx as i32) * 16;
                let x_base = cx * 16;
                let z_base = cz * 16;
                for sy in 0..16 {
                    for sz in 0..16 {
                        for sx in 0..16 {
                            let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                            let want = snap_sec.get(idx);
                            let current = live_sec.get(idx);
                            if current != want {
                                changed_coords.push((
                                    x_base + sx,
                                    y_base + sy,
                                    z_base + sz,
                                    current,
                                    want,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    for (&(cx, cz), live_chunk) in old_chunks.iter() {
        if !client_snap.chunks.contains_key(&(cx, cz))
            && let Some(disk_chunk) =
                game.save
                    .load(cx, cz, game.pack.assets.registry, game.res.biomes())
        {
            chunks_evaluated += 1;
            let min_y = disk_chunk.min_y();
            for (s_idx, disk_sec) in disk_chunk.sections.iter().enumerate() {
                sections_total += 1;
                let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                    continue;
                };
                if disk_sec.biomes != live_sec.biomes {
                    changed_biomes.push((cx, cz, s_idx, disk_sec.biomes.clone()));
                }
                if disk_sec.blocks == live_sec.blocks {
                    sections_skipped_eq += 1;
                    continue;
                }
                sections_evaluated += 1;
                let y_base = min_y + (s_idx as i32) * 16;
                let x_base = cx * 16;
                let z_base = cz * 16;
                for sy in 0..16 {
                    for sz in 0..16 {
                        for sx in 0..16 {
                            let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                            let want = disk_sec.get(idx);
                            let current = live_sec.get(idx);
                            if current != want {
                                changed_coords.push((
                                    x_base + sx,
                                    y_base + sy,
                                    z_base + sz,
                                    current,
                                    want,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    let scan_ms = (t_scan.elapsed().as_nanos() as f64) / 1_000_000.0;

    let t_set = std::time::Instant::now();
    let dirty_before = game.world.dirty_sections.len();
    for &(wx, wy, wz, _, want) in &changed_coords {
        let _ = game.world.set(wx, wy, wz, BlockStateId(want));
    }
    if !changed_biomes.is_empty() {
        let num_sections = game.world.layout().sections() as i32;
        for (cx, cz, s_idx, biomes) in changed_biomes {
            if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)).cloned() {
                let mut chunk = (*live_chunk).clone();
                if let Some(sec_arc) = chunk.sections.get_mut(s_idx) {
                    Arc::make_mut(sec_arc).biomes = biomes;
                }
                game.world.chunks.insert((cx, cz), Arc::new(chunk));
            }
            for dz in -1..=1 {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let s = s_idx as i32 + dy;
                        if (0..num_sections).contains(&s) {
                            game.world.dirty_sections.insert((cx + dx, s, cz + dz));
                        }
                    }
                }
            }
        }
        game.world.revision = game.world.revision.wrapping_add(1);
    }
    let dirty_marked = game.world.dirty_sections.len().saturating_sub(dirty_before);
    let set_ms = (t_set.elapsed().as_nanos() as f64) / 1_000_000.0;
    let elapsed_ms = (t_start.elapsed().as_nanos() as f64) / 1_000_000.0;

    sync_client_epoch();

    let mut report = format!(
        "[RReturn][Client-Spark] === CLIENT ROLLBACK [{slot}]: {elapsed_ms:.2} ms ===\n\
         |-- Phase 1 (Cache Lookup): {:.2} ms [RAM HIT | dim: {}]\n\
         |-- Phase 2 (Chunks & Sections Scan): {scan_ms:.2} ms\n\
         |   |-- Chunks: {chunks_total} total | {chunks_skipped_ptr} ptr_eq | {chunks_evaluated} eval (nearest-first)\n\
         |   |-- Sections: {sections_total} in eval | {sections_skipped_ptr} ptr_eq | {sections_skipped_uniform} uniform | {sections_skipped_eq} content_eq | {sections_evaluated} eval\n\
         |-- Phase 3 (Block World Sets): {set_ms:.2} ms (blocks changed: {})\n\
         |-- Phase 4 (Mesher Invalidation): {dirty_marked} dirty sections marked",
        (t_scan.duration_since(t_start).as_nanos() as f64) / 1_000_000.0,
        game.dim.id(),
        changed_coords.len()
    );
    if !changed_coords.is_empty() {
        report.push_str("\n|-- Changed Blocks Detail:");
        for &(x, y, z, old_id, new_id) in changed_coords.iter().take(10) {
            let old_name = game.res.facts().get(BlockStateId(old_id)).name.clone();
            let new_name = game.res.facts().get(BlockStateId(new_id)).name.clone();
            report.push_str(&format!(
                "\n|   |-- [{x}, {y}, {z}]: {old_name} ({old_id}) -> {new_name} ({new_id})"
            ));
        }
        if changed_coords.len() > 10 {
            report.push_str(&format!(
                "\n|   |-- ... and {} more",
                changed_coords.len() - 10
            ));
        }
    }
    log::info!("{report}");
    append_to_rreturn_log(&game.world_root, &report);
}


pub fn rollback_checkpoint_on_server(game: &mut Game<'_>) -> bool {
    let slot = with_state(|st| st.current_slot.clone());
    rollback_slot_checkpoint_on_server(game, &slot)
}

pub fn rollback_slot_checkpoint_on_server(game: &mut Game<'_>, slot: &str) -> bool {
    let t_hydrate = std::time::Instant::now();
    let mut snap = match get_slot_snapshot_clone(slot) {
        Some(s) => s,
        None => match hydrate_slot_from_disk_on_server(game, slot) {
            Some(s) => s,
            None => return false,
        },
    };

    let target_dim = snap
        .guests
        .values()
        .next()
        .map(|g| Dim::from_id(&g.dimension))
        .unwrap_or_else(|| {
            snap.levels.keys().copied().next().unwrap_or(Dim::Overworld)
        });

    if !snap.levels.contains_key(&target_dim) {
        if let Some(hydrated) = hydrate_slot_from_disk_on_server(game, slot) {
            snap = hydrated;
        }
    }
    bench_accum(Phase::HydrateSnapshot, t_hydrate);

    apply_timeline_snapshot_on_server(game, &snap, RollbackOrigin::DiskSlot(slot))
}

pub fn apply_timeline_snapshot_on_server(
    game: &mut Game<'_>,
    snap: &TimelineSnapshot,
    origin: RollbackOrigin<'_>,
) -> bool {
    let t_start = std::time::Instant::now();
    let prev_dim = game.dim;
    let bench_name = match origin {
        RollbackOrigin::DiskSlot(slot) => format!("ROLLBACK RESTORE [{}]", slot),
        RollbackOrigin::ScrubSnapshot { target_tick, .. } => {
            format!("ROLLBACK RESTORE [SCRUB @ {}]", target_tick)
        }
    };
    bench_begin(&bench_name, game.world.game_time);

    let t_flush = std::time::Instant::now();
    let _ = game.save.flush();
    for parked in game.levels.parked.values() {
        let _ = parked.save.flush();
    }
    game.world.loaded_entities.clear();
    bench_accum(Phase::FlushSave, t_flush);

    let target_dim = snap
        .guests
        .values()
        .next()
        .map(|g| Dim::from_id(&g.dimension))
        .unwrap_or_else(|| {
            snap.levels.keys().copied().next().unwrap_or(Dim::Overworld)
        });

    let (need_force_disk, is_hot_rollback, disk_files_changed) = match origin {
        RollbackOrigin::DiskSlot(slot) => {
            let need_force = !snap.disk_restored;
            let is_hot = slot == "default"
                && game.dim == target_dim
                && snap.levels.contains_key(&game.dim)
                && !need_force;
            let t_disk = std::time::Instant::now();
            let changed = restore_disk_files_for_slot_opts(&game.world_root, slot, need_force);
            bench_accum(Phase::RestoreDiskFiles, t_disk);
            (need_force, is_hot, changed)
        }
        RollbackOrigin::ScrubSnapshot { .. } => (false, true, 0),
    };

    let t_savedir = std::time::Instant::now();
    if need_force_disk || !is_hot_rollback || disk_files_changed > 0 {
        let new_save = horizon_client::save::SaveDir::new(
            game.save.root.clone(),
            game.save.shape,
        );
        if let Some(tables) = game.save.tables.get() {
            let _ = new_save.tables.set(Arc::clone(tables));
        } else {
            let tables = Arc::new(horizon_client::save::SaveTables::new(&game.pack.assets));
            let _ = new_save.tables.set(tables);
        }
        game.save = Arc::new(new_save);
    }
    bench_accum(Phase::SaveDirStreaming, t_savedir);

    bench_add_players(snap.guests.len());
    let policy = &snap.policy;

    let t_globals = std::time::Instant::now();
    if policy.world_time {
        game.world.game_time = snap.game_time;
        game.world.day_time = snap.day_time;
        game.ui.clock.rate = snap.time_rate;
        game.ui.clock.partial = snap.time_partial;
        game.ui.clock.paused = snap.time_paused;
        game.ui.command_clocks = snap.command_clocks.clone();
    }
    if policy.world_weather {
        game.world.weather = snap.weather;
    }
    if policy.server_game_rules {
        game.ui.rules = snap.rules.clone();
        game.world.health_rules = snap.health_rules;
        game.sync_rules();
        let _ = game.clock.stop_sprint();
        let _ = game.clock.stop_step();
        game.clock.set_frozen_ticks_to_run(0);
        game.clock.set_rate(snap.clock_rate);
        game.clock.set_frozen(snap.clock_frozen);
    }
    if policy.world_level_rng {
        let _ = horizon_client::random_source::set_thread_uniquifier(
            game.level.seed ^ snap.game_time.wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64),
        );
    }
    game.portals = Default::default();
    game.load_portal_arrivals();
    let locator = game.end.locator();
    game.end = Default::default();
    game.end.set_locator(locator);
    if policy.entities_presence {
        game.portals.entities = snap.portals_entities.clone();
        game.end
            .rreturn_set_gateway_cooldowns(&snap.end_gateway_cooldowns);
    }
    game.server_trips.clear();
    game.teleport_notes.clear();
    game.spawn_wait.clear();
    game.watched_vehicles.clear();
    game.clear_game_tests();
    game.xp_delay = 0;
    if policy.world_difficulty {
        game.ui.difficulty = snap.difficulty;
        game.level.set_difficulty(snap.difficulty);
        game.level.difficulty_locked = snap.difficulty_locked;
        game.sync_rules();
    }
    if policy.world_spawn {
        game.level.world_spawn = snap.world_spawn;
        game.level.world_spawn_angle = snap.world_spawn_angle;
    }
    if policy.server_world_border {
        game.border = snap.border.clone();
    }
    if policy.world_scoreboard {
        game.load_scoreboard();
        game.score.board = snap.scoreboard.clone();
        match &origin {
            RollbackOrigin::DiskSlot(slot) => {
                let cp_slot_dir = slot_dir(&game.world_root, slot);
                game.score.storage =
                    horizon_client::command_storage::CommandStorage::load(&cp_slot_dir);
                if let Some(elapsed) = &snap.stopwatches_elapsed {
                    game.score.stopwatches =
                        restore_stopwatches_elapsed(&game.world_root, elapsed);
                } else {
                    game.score.stopwatches =
                        horizon_client::stopwatches::Stopwatches::load(&cp_slot_dir);
                }
            }
            RollbackOrigin::ScrubSnapshot { .. } => {
                if let Some(storage) = &snap.command_storage {
                    game.score.storage = storage.clone();
                }
                if let Some(elapsed) = &snap.stopwatches_elapsed {
                    game.score.stopwatches =
                        restore_stopwatches_elapsed(&game.world_root, elapsed);
                }
            }
        }
        game.sync_score_registries();
    }
    bench_accum(Phase::ServerGlobals, t_globals);
    let globals_ms = (std::time::Instant::now() - t_globals).as_secs_f64() * 1000.0;

    let t_bosses = std::time::Instant::now();
    if policy.server_bossbars {
        game.load_bossbars();
        let bars = BossBars::unpack(&snap.bossbars);
        game.bosses.bars = bars;
        game.ui.registries.bossbars = game.bosses.bars.ids();
    }
    if policy.world_dragon_fight {
        if matches!(origin, RollbackOrigin::DiskSlot(_)) {
            let fight_path = fight_dat_path(&game.world_root);
            match &snap.dragon_fight_dat {
                Some(bytes) => {
                    if let Some(parent) = fight_path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(&fight_path, bytes);
                }
                None => {
                    let _ = fs::remove_file(&fight_path);
                }
            }
        }
        if let Some(ftag) = &snap.fight_tag {
            game.fight = super::super::dragon::Fight::rreturn_unpack(ftag);
        } else {
            game.fight = Default::default();
        }
    }

    game.sculk.tracker = snap.sculk_tracker;
    game.sculk.tracker_loaded = true;
    game.sculk.darkness = snap.sculk_darkness;
    game.adv.toasts.clear();
    game.adv.last_inventory = 0;
    game.adv.levitation = None;
    game.adv.marks = Default::default();
    game.adv.changed.clear();
    game.adv.unlocked.clear();
    game.adv.announced.clear();
    game.next_entity = snap.next_entity;
    game.ticked_entities_through = snap.ticked_entities_through;
    game.ordered.announced = snap.ordered_announced;
    game.creatures.cat_tick = snap.cat_tick;
    game.stats.rreturn_set_phantom_tick(snap.phantom_tick);
    game.level.player_extra = snap.player_extra.clone();
    game.creatures.shoulder_time = snap.shoulder_time.clone();
    if policy.entities_presence {
        game.fangs.list = snap.fangs.clone();
        game.ominous_spawners.clear();
        let saved_next = game.next_entity;
        for (oid, onbt) in &snap.ominous_spawners {
            game.load_ominous_item_spawner(onbt.clone());
            let last_idx = game.ominous_spawners.len().saturating_sub(1);
            if !game.ominous_spawners.is_empty() {
                {
                    let last = &mut game.ominous_spawners[last_idx];
                    last.id = *oid;
                }
            }
        }
        game.next_entity = saved_next;
    }
    game.contact_drops = 0..0;
    game.lectern_pulses = snap.lectern_pulses.clone();
    game.player_beds = snap.player_beds.clone();
    game.sleep_seen = snap.sleep_seen;
    game.lead_killers = snap.lead_killers.clone();
    if policy.block_entities {
        game.lid_openers = snap.lid_openers.clone();
    }
    game.entity_attachments = entity_attachments_by_uuid(game, &snap.entity_attachments);
    game.player_attachments.clone_from(&snap.player_attachments);
    if let Some(host) = game.lan.as_mut() {
        host.hub.guests.iter_mut().for_each(|g| {
            if let Some(att) = snap.guest_attachments.get(&g.uuid) {
                g.attachments = att.clone();
            }
        });
    }
    if policy.player_stats {
        game.stats.events.clear();
    }
    game.fns.schedule = snap.scheduled_events.clone();
    game.sync_function_registries();
    game.cmds.post_effects = snap.cmd_post_effects.clone();
    game.exec = Default::default();
    game.maps = Default::default();
    game.rand_sequences = snap.rand_sequences.clone();

    match &origin {
        RollbackOrigin::DiskSlot(_) => {
            let trader_path = trader_dat_path(&game.world_root);
            match &snap.trader_dat {
                Some(bytes) => {
                    if let Some(parent) = trader_path.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::write(&trader_path, bytes);
                }
                None => {
                    let _ = fs::remove_file(&trader_path);
                }
            }
            game.creatures.reset_trader();
            game.load_trader_data();
        }
        RollbackOrigin::ScrubSnapshot { .. } => {
            // 1.21.7 has no Spawner::load: the game loads trader data from
            // wandering_trader.dat (load_trader_data, next tick). Write the
            // snapshot's tag there (or delete the file for "no data") and
            // reset; the next wandering-trader tick picks it up. Resetting an
            // unloaded trader is a no-op (it is already the default), so the
            // else needs no "has state" guard.
            if let Some(tag) = &snap.trader_tag {
                game.creatures.reset_trader();
                let _ = write_dat(&trader_dat_path(&game.world_root), tag.clone());
            } else {
                game.creatures.reset_trader();
                let _ = fs::remove_file(trader_dat_path(&game.world_root));
            }
        }
    }
    bench_accum(Phase::Bosses, t_bosses);

    let t_mca = std::time::Instant::now();
    let mut deleted_region_files = false;
    let mut restored_unloaded_count = 0usize;
    if let RollbackOrigin::DiskSlot(_) = origin {
        let subfolders = ["region", "entities", "poi"];
        let dims = [
            "dimensions/minecraft/overworld",
            "dimensions/minecraft/the_nether",
            "dimensions/minecraft/the_end",
        ];
        for dim_path in dims {
            for sub in subfolders {
                let rdir = game.world_root.join(dim_path).join(sub);
                if let Ok(entries) = fs::read_dir(rdir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_file() && !snap.region_files.contains(&p) {
                            let _ = fs::remove_file(&p);
                            deleted_region_files = true;
                        }
                    }
                }
            }
        }
    } else if let RollbackOrigin::ScrubSnapshot {
        ref touched_unloaded,
        ref future_region_files,
        ..
    } = origin
    {
        if !touched_unloaded.is_empty()
            && (policy.blocks || policy.biomes || policy.block_entities || policy.entities_presence)
        {
            let mut by_dim: HashMap<Dim, Vec<&UnloadedChunkRestore>> = HashMap::new();
            for item in touched_unloaded {
                by_dim.entry(item.dim).or_default().push(item);
            }
            let saved_dim = game.dim;
            for (dim, items) in by_dim {
                if game.dim != dim && game.enter_level(None, dim).is_err() {
                    continue;
                }
                let mut temp_keys = Vec::new();
                let mut temp_items: Vec<&UnloadedChunkRestore> = Vec::new();
                for item in items {
                    if let Some(chunk) = &item.chunk {
                        if !game.world.chunks.contains_key(&item.pos) {
                            game.world.chunks.insert(item.pos, Arc::clone(chunk));
                            if !item.block_entities.is_empty() {
                                game.world
                                    .block_entities
                                    .load_chunk(item.block_entities.clone());
                            }
                            for (pos, name) in &item.block_names {
                                game.world.block_names.insert(*pos, name.clone());
                            }
                            temp_keys.push(item.pos);
                            temp_items.push(item);
                        }
                    }
                }
                if !temp_keys.is_empty() {
                    if policy.blocks || policy.biomes || policy.block_entities {
                        let chunks_to_write = game.with_entities(
                            temp_keys.iter().filter_map(|k| game.world.chunks.get(k)),
                        );
                        let _ = game.save.save_later(
                            &chunks_to_write,
                            game.pack.assets.registry,
                            game.res.biomes(),
                        );
                    }
                    if policy.entities_presence {
                        let saved_mobs = std::mem::take(&mut game.mobs);
                        let saved_dropped = std::mem::take(&mut game.dropped);
                        let saved_orbs = std::mem::take(&mut game.orbs);
                        let saved_proj = std::mem::take(&mut game.creatures.projectiles);
                        let saved_boats = std::mem::take(&mut game.boats);
                        let saved_carts = std::mem::take(&mut game.carts);
                        let saved_tnts = std::mem::take(&mut game.tnts);
                        let saved_falling = std::mem::take(&mut game.falling);
                        let saved_paintings = std::mem::take(&mut game.paintings);
                        let saved_frames = std::mem::take(&mut game.item_frames);
                        let saved_stands = std::mem::take(&mut game.armor_stands);
                        let saved_cushions = std::mem::take(&mut game.cushions);
                        let saved_others = std::mem::take(&mut game.others);
                        let saved_crystals = std::mem::take(&mut game.crystals);
                        let saved_tridents = std::mem::take(&mut game.tridents);
                        let saved_rockets = std::mem::take(&mut game.rockets);
                        let saved_breath = std::mem::take(&mut game.breath_clouds);
                        let saved_fangs = std::mem::take(&mut game.fangs.list);
                        let saved_ominous = std::mem::take(&mut game.ominous_spawners);
                        let saved_persist = std::mem::take(&mut game.persist);
                        let saved_next = game.next_entity;

                        let registry = game.pack.assets.registry;
                        for item in &temp_items {
                            let ent = &item.entities;
                            for m in &ent.mobs {
                                game.mobs.push(m.clone());
                            }
                            for d in &ent.dropped {
                                game.dropped.push(d.clone());
                            }
                            for o in &ent.orbs {
                                game.orbs.push(o.clone());
                            }
                            for p in &ent.projectiles {
                                game.creatures.projectiles.push(p.clone());
                            }
                            for b in &ent.boats {
                                game.boats.push(b.clone());
                            }
                            for c in &ent.carts {
                                game.carts.push(c.clone());
                            }
                            for t in &ent.tnts {
                                game.tnts.push(t.clone());
                            }
                            for f in &ent.falling {
                                game.falling.push(f.clone());
                            }
                            for p in &ent.paintings {
                                game.paintings.push(p.clone());
                            }
                            for f in &ent.item_frames {
                                game.item_frames.push(f.clone());
                            }
                            for a in &ent.armor_stands {
                                game.armor_stands.push(a.clone());
                            }
                            for c in &ent.cushions {
                                game.cushions.push(c.clone());
                            }
                            for o in &ent.others {
                                game.others.push(o.clone());
                            }
                            for c in &ent.crystals {
                                game.crystals.push(c.clone());
                            }
                            for ts in &ent.tridents {
                                if let Some(n) = horizon_client::entity_nbt::trident_from_nbt(&ts.nbt)
                                {
                                    let mut t = crate::game::trident::ThrownTrident::from_nbt(
                                        n, &ts.nbt, registry,
                                    );
                                    t.id = ts.id;
                                    t.previous = ts.previous;
                                    t.in_ground_time = ts.in_ground_time;
                                    t.no_physics = ts.no_physics;
                                    t.owner = ts.owner;
                                    t.guest = ts.guest;
                                    game.tridents.push(t);
                                }
                            }
                            for rs in &ent.rockets {
                                if let Some(rn) =
                                    horizon_client::entity_nbt::firework_rocket_from_nbt(
                                        &rs.nbt, None,
                                    )
                                {
                                    let mut r = crate::game::fireworks::Rocket::from_nbt(rn);
                                    r.id = rs.id;
                                    r.attached = rs.attached;
                                    r.guest = rs.guest;
                                    r.owner = rs.owner;
                                    r.attached_to = rs.attached_to;
                                    game.rockets.push(r);
                                }
                            }
                            for bs in &ent.breath_clouds {
                                if let Some((_, mut cloud)) =
                                    super::super::potions::potion_cloud_from_nbt(&bs.nbt)
                                {
                                    cloud.id = bs.id;
                                    cloud.from_dragon = bs.from_dragon;
                                    cloud.victims = bs.victims.clone();
                                    game.breath_clouds.push(cloud);
                                }
                            }
                            for f in &ent.fangs {
                                game.fangs.list.push(f.clone());
                            }
                            for (oid, onbt) in &ent.ominous_spawners {
                                game.load_ominous_item_spawner(onbt.clone());
                                if !game.ominous_spawners.is_empty() {
                                    let last = game.ominous_spawners.len() - 1;
                                    game.ominous_spawners[last].id = *oid;
                                }
                            }
                            for (&id, &u) in &ent.persist_uuids {
                                game.persist.uuids.insert(id, u);
                            }
                            for (&id, tag) in &ent.persist_raw {
                                game.persist.raw.insert(id, tag.clone());
                            }
                            for (&id, slots) in &ent.persist_passenger_slots {
                                game.persist.passenger_slots.insert(id, slots.clone());
                            }
                        }

                        let key_set: HashSet<(i32, i32)> = temp_keys.iter().copied().collect();
                        let ent_chunks = game.entity_chunks(&key_set, false);
                        let _ = game.save.save_entities_later(ent_chunks);

                        game.mobs = saved_mobs;
                        game.dropped = saved_dropped;
                        game.orbs = saved_orbs;
                        game.creatures.projectiles = saved_proj;
                        game.boats = saved_boats;
                        game.carts = saved_carts;
                        game.tnts = saved_tnts;
                        game.falling = saved_falling;
                        game.paintings = saved_paintings;
                        game.item_frames = saved_frames;
                        game.armor_stands = saved_stands;
                        game.cushions = saved_cushions;
                        game.others = saved_others;
                        game.crystals = saved_crystals;
                        game.tridents = saved_tridents;
                        game.rockets = saved_rockets;
                        game.breath_clouds = saved_breath;
                        game.fangs.list = saved_fangs;
                        game.ominous_spawners = saved_ominous;
                        game.persist = saved_persist;
                        game.next_entity = saved_next;
                    }
                    let _ = game.save.flush();
                    restored_unloaded_count += temp_keys.len();
                    for k in &temp_keys {
                        let _ = game.world.chunks.remove(k);
                        // 1.21.7 has no unload_chunks: drop this chunk's block
                        // entities one by one (remove() clears their slots).
                        let be_positions: Vec<(i32, i32, i32)> = game
                            .world
                            .block_entities
                            .boxes()
                            .filter(|(p, _)| (p.0 >> 4, p.2 >> 4) == *k)
                            .map(|(p, _)| *p)
                            .collect();
                        for pos in be_positions {
                            game.world.block_entities.remove(&pos);
                        }
                    }
                }
            }
            if game.dim != saved_dim {
                let _ = game.enter_level(None, saved_dim);
            }
        }
        for p in future_region_files {
            if p.is_file() {
                let _ = fs::remove_file(p);
                deleted_region_files = true;
            }
        }
    }
    bench_accum(Phase::FutureMca, t_mca);

    if target_dim != game.dim
        || deleted_region_files
        || restored_unloaded_count > 0
        || disk_files_changed > 0
        || !is_hot_rollback
    {
        let t_stream = std::time::Instant::now();
        if let RollbackOrigin::DiskSlot(_) = origin {
            restore_offline_files(&snap.offline_player_data, policy.player_stats);
        }
        game.streaming.wait(std::time::Duration::from_millis(2));
        if let Ok((fresh_streaming, fresh_save, _)) = super::super::world_loading::make_streaming(
            &game.res,
            &game.pack,
            &game.options,
            &game.settings,
            &game.world_root,
            target_dim,
            game.world.shape,
            game.level.seed,
            &game.level.enabled_features,
        ) {
            if let Some(tables) = game.save.tables.get() {
                let _ = fresh_save.tables.set(Arc::clone(tables));
            } else {
                let tables = Arc::new(horizon_client::save::SaveTables::new(&game.pack.assets));
                let _ = fresh_save.tables.set(tables);
            }
            game.streaming = fresh_streaming;
            game.save = fresh_save;
        }
        bench_accum(Phase::SaveDirStreaming, t_stream);
    }

    if game.dim != target_dim {
        let _ = game.enter_level(None, target_dim);
    }

    let saved_dims: HashSet<Dim> = snap.levels.keys().copied().collect();
    game.levels.parked.retain(|dim, _| saved_dims.contains(dim));
    for parked in game.levels.parked.values_mut() {
        if policy.server_world_border {
            parked.border_sent = None;
        }
        parked.lan_states.clear();
    }

    let other_dims: Vec<Dim> = snap
        .levels
        .keys()
        .copied()
        .filter(|&d| d != target_dim)
        .collect();

    let mut acc_blocks_ms = 0.0;
    let mut acc_containers_ms = 0.0;
    let mut acc_entities_ms = 0.0;

    for dim in other_dims {
        if let Some(level_snap) = snap.levels.get(&dim) {
            if game.enter_level(None, dim).is_ok() {
                if need_force_disk || !is_hot_rollback || disk_files_changed > 0 {
                    let new_save = horizon_client::save::SaveDir::new(
                        game.save.root.clone(),
                        game.save.shape,
                    );
                    if let Some(tables) = game.save.tables.get() {
                        let _ = new_save.tables.set(Arc::clone(tables));
                    } else {
                        let tables =
                            Arc::new(horizon_client::save::SaveTables::new(&game.pack.assets));
                        let _ = new_save.tables.set(tables);
                    }
                    game.save = Arc::new(new_save);
                }
                let (b, c, e) =
                    apply_level_snapshot_in_place(game, dim, level_snap, policy, snap.game_time);
                acc_blocks_ms += b;
                acc_containers_ms += c;
                acc_entities_ms += e;
            }
        }
    }
    if game.dim != target_dim {
        let _ = game.enter_level(None, target_dim);
        if need_force_disk || !is_hot_rollback || disk_files_changed > 0 {
            let new_save = horizon_client::save::SaveDir::new(
                game.save.root.clone(),
                game.save.shape,
            );
            if let Some(tables) = game.save.tables.get() {
                let _ = new_save.tables.set(Arc::clone(tables));
            } else {
                let tables = Arc::new(horizon_client::save::SaveTables::new(&game.pack.assets));
                let _ = new_save.tables.set(tables);
            }
            game.save = Arc::new(new_save);
        }
    }

    if let Some(level_snap) = snap.levels.get(&target_dim) {
        let (b, c, e) =
            apply_level_snapshot_in_place(game, target_dim, level_snap, policy, snap.game_time);
        acc_blocks_ms += b;
        acc_containers_ms += c;
        acc_entities_ms += e;
    } else {
        let (px, pz) = game
            .player
            .as_ref()
            .map(|p| ((p.position.x as i32) >> 4, (p.position.z as i32) >> 4))
            .or_else(|| {
                game.lan
                    .as_ref()
                    .and_then(|h| h.hub.guests.first())
                    .map(|g| ((g.position[0] as i32) >> 4, (g.position[2] as i32) >> 4))
            })
            .or_else(|| {
                snap.guests.values().next().map(|g| ((g.position[0] as i32) >> 4, (g.position[2] as i32) >> 4))
            })
            .unwrap_or((0, 0));

        let mut candidate_chunks = game.world.modified.clone();
        for dz in -3..=3 {
            for dx in -3..=3 {
                candidate_chunks.insert((px + dx, pz + dz));
            }
        }

        for (cx, cz) in candidate_chunks {
            if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)) {
                if let Some(disk_chunk) = game.save.load(cx, cz, game.pack.assets.registry, game.res.biomes()) {
                    let min_y = disk_chunk.min_y();
                    let mut chunk_diff = false;
                    for (s_idx, disk_sec) in disk_chunk.sections.iter().enumerate() {
                        let Some(live_sec) = live_chunk.sections.get(s_idx) else {
                            continue;
                        };
                        if disk_sec.blocks == live_sec.blocks {
                            continue;
                        }
                        chunk_diff = true;
                        let y_base = min_y + (s_idx as i32) * 16;
                        let x_base = cx * 16;
                        let z_base = cz * 16;
                        for sy in 0..16 {
                            for sz in 0..16 {
                                for sx in 0..16 {
                                    let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                                    let want = disk_sec.get(idx);
                                    if live_sec.get(idx) != want {
                                        let pos = (x_base + sx, y_base + sy, z_base + sz);
                                        if let Some(log) = game.world.block_log.as_mut() {
                                            log.push(pos);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if chunk_diff {
                        game.world.chunks.insert((cx, cz), Arc::new(disk_chunk));
                    }
                }
            }
        }
        game.world.modified.clear();
    }

    let t_player = std::time::Instant::now();
    restore_players_on_rollback(game, snap, prev_dim, target_dim);
    bench_accum(Phase::PlayersOnline, t_player);
    let player_ms = (std::time::Instant::now() - t_player).as_secs_f64() * 1000.0;
    let total_ms = (std::time::Instant::now() - t_start).as_secs_f64() * 1000.0;

    with_state_mut(|st| {
        st.last_save_tick = snap.game_time;
        st.pending_death_rollback = None;
        st.current_intensity = 0.0;
        st.peak_intensity = 0.0;
        st.relax_ticks = 0;
        st.last_benchmark = Some(RollbackBenchmark {
            total_ms,
            globals_ms,
            blocks_ms: acc_blocks_ms,
            containers_ms: acc_containers_ms,
            entities_ms: acc_entities_ms,
            player_ms,
        });
    });

    let t_cs = std::time::Instant::now();
    let slot_key = match origin {
        RollbackOrigin::DiskSlot(slot) => {
            if need_force_disk || !snap.levels.contains_key(&target_dim) {
                let mut updated = (*snap).clone();
                updated.disk_restored = true;
                if !updated.levels.contains_key(&target_dim) {
                    updated
                        .levels
                        .insert(target_dim, capture_level_snapshot(game, target_dim));
                }
                set_slot_snapshot(slot, Arc::new(updated));
            }
            slot
        }
        RollbackOrigin::ScrubSnapshot { .. } => "scrub",
    };

    let client_snap = ClientBlockSnapshot {
        dim: game.dim,
        chunks: (&*game.world.chunks).clone(),
    };
    set_client_slot_snapshot(slot_key, client_snap);
    bump_rollback_epoch();
    bench_accum(Phase::ClientSnapUpdate, t_cs);

    let bench_report = bench_end_and_log();
    log::info!("{}", bench_report);
    append_to_rreturn_log(&game.world_root, &bench_report);

    if let Ok(mut tr) = loop_tracker().write() {
        tr.on_rollback(snap.game_time);
    }

    true
}


pub fn handle_bench_subcommand() -> String {
    let bench = with_state(|st| st.last_benchmark);
    match bench {
        Some(b) => {
            format!(
                "[RReturn Benchmark] Last Rollback: {:.2} ms\n  ├── Blocks & Chunks:     {:.2} ms ({:.1}%)\n  ├── Entities & Mobs:     {:.2} ms ({:.1}%)\n  ├── Block Entities:      {:.2} ms ({:.1}%)\n  ├── Player & Network:    {:.2} ms ({:.1}%)\n  └── Globals & Weather:   {:.2} ms ({:.1}%)",
                b.total_ms,
                b.blocks_ms,
                if b.total_ms > 0.0 { (b.blocks_ms / b.total_ms) * 100.0 } else { 0.0 },
                b.entities_ms,
                if b.total_ms > 0.0 { (b.entities_ms / b.total_ms) * 100.0 } else { 0.0 },
                b.containers_ms,
                if b.total_ms > 0.0 { (b.containers_ms / b.total_ms) * 100.0 } else { 0.0 },
                b.player_ms,
                if b.total_ms > 0.0 { (b.player_ms / b.total_ms) * 100.0 } else { 0.0 },
                b.globals_ms,
                if b.total_ms > 0.0 { (b.globals_ms / b.total_ms) * 100.0 } else { 0.0 }
            )
        }
        None => "[RReturn Benchmark] No rollback has been executed yet.".to_owned(),
    }
}

pub fn report_metrics_json(game: &Game<'_>) -> String {
    let (intensity, peak, relax, last_boss) = with_state(|st| {
        (
            st.current_intensity,
            st.peak_intensity,
            st.relax_ticks,
            st.last_boss_death_tick,
        )
    });

    let (player_health, player_food) = game
        .lan
        .as_ref()
        .and_then(|h| h.hub.guests.iter().find(|g| g.placed))
        .map(|g| (g.health, g.food))
        .unwrap_or((20.0, 20));

    let threat_level = (intensity / 10.0).clamp(0.0, 1.0);
    let is_safe = threat_level < 0.25 && player_health >= 15.0;

    let rec = if threat_level > 0.7 || player_health < 6.0 {
        "critical_danger"
    } else if threat_level > 0.25 {
        "combat_active"
    } else {
        "safe_to_save"
    };

    serde_json::to_string_pretty(&serde_json::json!({
        "threat_level": threat_level,
        "combat_intensity": intensity,
        "peak_intensity": peak,
        "relax_ticks": relax,
        "ticks_since_boss_defeat": game.world.game_time - last_boss,
        "player_health": player_health,
        "player_food": player_food,
        "safe_to_save": is_safe,
        "recommended_action": rec,
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}

pub fn report_status_json(game: &Game<'_>) -> String {
    let now = game.world.game_time;
    let online: Vec<u128> = game
        .lan
        .as_ref()
        .map(|h| {
            h.hub
                .guests
                .iter()
                .filter(|g| g.placed)
                .map(|g| g.uuid)
                .collect()
        })
        .unwrap_or_default();

    let (
        has_cp,
        last_save,
        anchor_mode,
        cooldown_sec,
        auto_save,
        adaptive,
        interval_sec,
        intensity,
        peak,
        current_slot,
        scrub_enabled,
    ) = with_state(|st| {
        (
            st.has_checkpoint,
            st.last_save_tick,
            st.anchor.mode.id(),
            st.anchor.rollback_cooldown_seconds,
            st.auto_save,
            st.adaptive_mode,
            st.fixed_interval_sec,
            st.current_intensity,
            st.peak_intensity,
            st.current_slot.clone(),
            st.scrub_enabled,
        )
    });

    let player_json = game
        .lan
        .as_ref()
        .and_then(|h| h.hub.guests.iter().find(|g| g.placed))
        .map(|g| {
            serde_json::json!({
                "uuid": format!("{:032x}", g.uuid),
                "name": g.name,
                "dimension": g.dimension,
                "position": g.position,
                "health": g.health,
                "food": g.food,
                "game_mode": match g.game_mode {
                    1 => "creative",
                    2 => "adventure",
                    3 => "spectator",
                    _ => "survival",
                },
                "on_ground": g.on_ground,
                "flying": g.flying,
            })
        });

    let anchors: Vec<String> = with_state(|st| {
        resolve_anchors(&st.anchor, &online, now, None)
            .into_iter()
            .map(|u| format!("{:032x}", u))
            .collect()
    });

    serde_json::to_string_pretty(&serde_json::json!({
        "rreturn_version": MOD_VERSION,
        "has_checkpoint": has_cp,
        "current_slot": current_slot,
        "game_time": now,
        "day_time": game.world.day_time,
        "last_save_tick": last_save,
        "checkpoint_age_ticks": if has_cp { now - last_save } else { -1 },
        "anchor_mode": anchor_mode,
        "active_anchors": anchors,
        "rollback_cooldown_seconds": cooldown_sec,
        "auto_save": auto_save,
        "adaptive_mode": adaptive,
        "fixed_interval_seconds": interval_sec,
        "scrub_enabled": scrub_enabled,
        "combat_intensity": intensity,
        "peak_intensity": peak,
        "player": player_json,
        "last_benchmark": with_state(|st| st.last_benchmark),
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}

pub fn report_status(game: &Game<'_>) -> String {
    let online: Vec<u128> = game
        .lan
        .as_ref()
        .map(|h| {
            h.hub
                .guests
                .iter()
                .filter(|g| g.placed)
                .map(|g| g.uuid)
                .collect()
        })
        .unwrap_or_default();
    let now = game.world.game_time;
    with_state(|st| {
        let anchors = resolve_anchors(&st.anchor, &online, now, None);
        let cd_text = if st.anchor.rollback_cooldown_seconds <= 0 {
            "disabled".to_owned()
        } else {
            let rem = st
                .last_rollback_tick
                .map(|last| {
                    (i64::from(st.anchor.rollback_cooldown_seconds) * 20 - (now - last)).max(0) / 20
                })
                .unwrap_or(0);
            format!(
                "{} s (ready in {} s)",
                st.anchor.rollback_cooldown_seconds, rem
            )
        };
        format!(
            "[RReturn] Slot: {} | Key player mode: {} | rollback cooldown: {} | active key players: {} | has_checkpoint: {}",
            st.current_slot,
            st.anchor.mode.id(),
            cd_text,
            anchors.len(),
            st.has_checkpoint
        )
    })
}


pub fn execute_rreturn_command(
    game: &mut Game<'_>,
    requester: Option<u128>,
    command: &str,
) -> Vec<String> {
    let words: Vec<&str> = command.split_whitespace().collect();
    let sub = words.get(1).copied().unwrap_or("status");
    let reply = match sub {
        "json" => report_status_json(game),
        "status" => {
            if words.get(2).copied() == Some("--json") {
                report_status_json(game)
            } else {
                report_status(game)
            }
        }
        "set" | "save" => {
            let slot = words.get(2).copied().unwrap_or("default");
            if !is_valid_slot_name(slot) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else if create_slot_checkpoint_on_server(game, requester, slot) {
                with_state_mut(|st| st.current_slot = slot.to_owned());
                tr_args("command.rreturn.set.slot_success", &[slot])
            } else {
                tr_args("command.rreturn.set.slot_failed", &[slot])
            }
        }
        "load" | "rollback" => {
            if !has_level_4_permission(game, requester) {
                tr("command.rreturn.no_permission")
            } else {
                let slot = words.get(2).copied().unwrap_or("default");
                if !is_valid_slot_name(slot) {
                    "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
                } else if rollback_slot_checkpoint_on_server(game, slot) {
                    with_state_mut(|st| st.current_slot = slot.to_owned());
                    tr_args(
                        "command.rreturn.load.slot_success",
                        &[slot, &game.world.game_time.to_string()],
                    )
                } else {
                    tr_args("command.rreturn.load.slot_failed", &[slot])
                }
            }
        }
        "slot" | "slots" => handle_slot_subcommand(game, &words[2..], requester),
        "policy" => handle_policy_subcommand(game, &words[2..]),
        "metrics" => report_metrics_json(game),
        "rewind" => {
            if !has_level_4_permission(game, requester) {
                tr("command.rreturn.no_permission")
            } else {
                let slot = words.get(2).copied().unwrap_or("default");
                if !is_valid_slot_name(slot) {
                    "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
                } else if rollback_slot_checkpoint_on_server(game, slot) {
                    format!("[RReturn] Immediate rewind executed to slot '{}'.", slot)
                } else {
                    format!("[RReturn] Rewind failed: Slot '{}' not found.", slot)
                }
            }
        }
        "trigger" => handle_trigger_subcommand(game, &words[2..], requester),
        "scrub" => handle_scrub_subcommand(game, &words[2..], requester),
        "perf" => {
            if words.get(2).copied() == Some("reset") {
                reset_perf();
                "[RReturn] Performance metrics reset.".to_owned()
            } else if words.get(2).copied() == Some("json") {
                get_perf_report_json()
            } else {
                get_perf_report_tree()
            }
        }
        "purge_memory" => {
            clear_all_slots();
            clear_client_snapshots();
            "[RReturn] In-memory snapshots cleared.".to_owned()
        }
        "anchor" => handle_anchor_subcommand(game, &words[2..], requester),
        "autosave" => handle_autosave_subcommand(game, &words[2..]),
        "bench" | "benchmark" => handle_bench_subcommand(),
        "hitboxes" | "f3" => {
            let mode = words.get(2).copied();
            let val = match mode {
                Some("on" | "true" | "1") => true,
                Some("off" | "false" | "0") => false,
                _ => with_state(|st| !st.f3_loop_hitboxes),
            };
            with_state_mut(|st| st.f3_loop_hitboxes = val);
            save_current_settings(game);
            let state_str = if val {
                tr("ui.rreturn.on")
            } else {
                tr("ui.rreturn.off")
            };
            tr_args("command.rreturn.f3.status", &[&state_str])
        }
        "dev" => {
            let mode = words.get(2).copied();
            let val = match mode {
                Some("on" | "true" | "1") => true,
                Some("off" | "false" | "0") => false,
                _ => with_state(|st| !st.dev_mode),
            };
            with_state_mut(|st| st.dev_mode = val);
            save_current_settings(game);
            let state_str = if val {
                tr("ui.rreturn.on")
            } else {
                tr("ui.rreturn.off")
            };
            tr_args("command.rreturn.dev.status", &[&state_str])
        }
        _ => "[RReturn] Usage: /rreturn <set|load|json|status|slot|policy|metrics|anchor|autosave|scrub|bench|f3|dev>".to_owned(),
    };
    vec![reply]
}

pub fn handle_slot_subcommand(
    game: &mut Game<'_>,
    args: &[&str],
    requester: Option<u128>,
) -> String {
    let sub = args.first().copied().unwrap_or("list");
    match sub {
        "list" => {
            let disk_slots = list_disk_slots(&game.world_root);
            serde_json::to_string_pretty(&serde_json::json!({
                "current_slot": with_state(|st| st.current_slot.clone()),
                "slots": disk_slots,
            }))
            .unwrap_or_else(|_| "{}".to_owned())
        }
        "save" => {
            let name = args.get(1).copied().unwrap_or("default");
            if !is_valid_slot_name(name) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else if create_slot_checkpoint_on_server(game, requester, name) {
                with_state_mut(|st| st.current_slot = name.to_owned());
                format!("[RReturn] Saved timeline to slot '{}'.", name)
            } else {
                tr_args("command.rreturn.set.slot_failed", &[name])
            }
        }
        "load" => {
            if !has_level_4_permission(game, requester) {
                return tr("command.rreturn.no_permission");
            }
            let name = args.get(1).copied().unwrap_or("default");
            if !is_valid_slot_name(name) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else if rollback_slot_checkpoint_on_server(game, name) {
                with_state_mut(|st| st.current_slot = name.to_owned());
                format!("[RReturn] Rolled back to slot '{}'.", name)
            } else {
                format!("[RReturn] Slot '{}' not found.", name)
            }
        }
        "select" => {
            let name = args.get(1).copied().unwrap_or("default");
            if !is_valid_slot_name(name) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else {
                with_state_mut(|st| st.current_slot = name.to_owned());
                format!("[RReturn] Active slot set to '{}'.", name)
            }
        }
        "delete" => {
            if !has_level_4_permission(game, requester) {
                return tr("command.rreturn.no_permission");
            }
            let name = args.get(1).copied().unwrap_or("");
            if name.is_empty() || name == "default" {
                "[RReturn] Cannot delete default slot.".to_owned()
            } else if !is_valid_slot_name(name) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else {
                delete_slot_snapshot(name);
                let deleted = delete_disk_slot(&game.world_root, name);
                if deleted {
                    format!("[RReturn] Deleted slot '{}'.", name)
                } else {
                    format!("[RReturn] Slot '{}' not found.", name)
                }
            }
        }
        _ => "[RReturn] Usage: /rreturn slot <list|save|load|select|delete> [name]".to_owned(),
    }
}

pub fn handle_policy_subcommand(game: &mut Game<'_>, args: &[&str]) -> String {
    let sub = args.first().copied().unwrap_or("get");
    match sub {
        "get" => {
            let pol = with_state(|st| st.policy.to_json());
            serde_json::to_string_pretty(&pol).unwrap_or_else(|_| "{}".to_owned())
        }
        "set" => {
            let key = args.get(1).copied().unwrap_or("");
            let val = match args.get(2).copied().unwrap_or("").to_ascii_lowercase().as_str() {
                "true" | "1" | "on" => Some(true),
                "false" | "0" | "off" => Some(false),
                _ => None,
            };
            if key.is_empty() || val.is_none() {
                return "[RReturn] Usage: /rreturn policy set <field> <true|false>".to_owned();
            }
            let success = with_state_mut(|st| st.policy.set_field(key, val.unwrap()));
            if success {
                save_current_settings(game);
                format!("[RReturn] Policy '{}' set to {}.", key, val.unwrap())
            } else {
                format!("[RReturn] Unknown policy field '{}'.", key)
            }
        }
        "reset" => {
            with_state_mut(|st| st.policy = RollbackPolicy::default());
            save_current_settings(game);
            "[RReturn] Rollback policy reset to deterministic standard (100% rollback).".to_owned()
        }
        _ => "[RReturn] Usage: /rreturn policy <get|set|reset> [field] [value]".to_owned(),
    }
}

pub fn handle_trigger_subcommand(
    game: &mut Game<'_>,
    args: &[&str],
    requester: Option<u128>,
) -> String {
    match args.first().copied().unwrap_or("rewind") {
        "rewind" => {
            if !has_level_4_permission(game, requester) {
                return tr("command.rreturn.no_permission");
            }
            let slot = args.get(1).copied().unwrap_or("default");
            if !is_valid_slot_name(slot) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else if rollback_slot_checkpoint_on_server(game, slot) {
                format!("[RReturn] Triggered rewind to slot '{}'.", slot)
            } else {
                format!("[RReturn] Trigger failed: Slot '{}' not found.", slot)
            }
        }
        "checkpoint" | "save" => {
            let slot = args.get(1).copied().unwrap_or("default");
            if !is_valid_slot_name(slot) {
                "[RReturn] Invalid slot name: use 1-32 characters of [A-Za-z0-9_-].".to_owned()
            } else if create_slot_checkpoint_on_server(game, requester, slot) {
                format!("[RReturn] Triggered checkpoint creation for slot '{}'.", slot)
            } else {
                tr_args("command.rreturn.set.slot_failed", &[slot])
            }
        }
        _ => "[RReturn] Usage: /rreturn trigger <rewind|checkpoint> [slot]".to_owned(),
    }
}

pub fn handle_anchor_subcommand(
    game: &mut Game<'_>,
    args: &[&str],
    requester: Option<u128>,
) -> String {
    match args.first().copied().unwrap_or("status") {
        "cooldown" => {
            let seconds = args
                .get(1)
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0)
                .max(0);
            with_state_mut(|st| {
                st.anchor.rollback_cooldown_seconds = seconds;
                st.last_rollback_tick = None;
            });
            save_current_settings(game);
            format!("[RReturn] Rollback cooldown set to {} s", seconds)
        }
        "rotate" | "interval" => {
            let seconds = args
                .get(1)
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(300)
                .max(10);
            with_state_mut(|st| st.anchor.rotation_seconds = seconds);
            save_current_settings(game);
            format!("[RReturn] Key player rotation interval set to {} s", seconds)
        }
        "pin" => {
            let target = match args.get(1) {
                Some(name) => {
                    let host = game.lan.as_ref();
                    host.and_then(|h| {
                        h.hub
                            .guests
                            .iter()
                            .find(|g| g.name.eq_ignore_ascii_case(name))
                            .map(|g| g.uuid)
                    })
                }
                None => requester,
            };
            if let Some(uuid) = target {
                let added = with_state_mut(|st| {
                    if !st.anchor.pinned.contains(&uuid) {
                        st.anchor.pinned.push(uuid);
                        true
                    } else {
                        false
                    }
                });
                save_current_settings(game);
                if added {
                    format!("[RReturn] Pinned player {:032x} as key player.", uuid)
                } else {
                    format!("[RReturn] Player {:032x} is already pinned.", uuid)
                }
            } else {
                "[RReturn] Player not found.".to_owned()
            }
        }
        "unpin" => {
            let target = match args.get(1) {
                Some(name) => {
                    let host = game.lan.as_ref();
                    host.and_then(|h| {
                        h.hub
                            .guests
                            .iter()
                            .find(|g| g.name.eq_ignore_ascii_case(name))
                            .map(|g| g.uuid)
                    })
                }
                None => requester,
            };
            if let Some(uuid) = target {
                let removed = with_state_mut(|st| {
                    if let Some(idx) = st.anchor.pinned.iter().position(|u| *u == uuid) {
                        st.anchor.pinned.remove(idx);
                        true
                    } else {
                        false
                    }
                });
                save_current_settings(game);
                if removed {
                    format!("[RReturn] Unpinned player {:032x}.", uuid)
                } else {
                    format!("[RReturn] Player {:032x} was not pinned.", uuid)
                }
            } else {
                "[RReturn] Player not found.".to_owned()
            }
        }
        "mode" => {
            let mode_str = args.get(1).copied().unwrap_or("fixed");
            let mode = AnchorMode::by_id(mode_str);
            with_state_mut(|st| {
                st.anchor.mode = mode;
                if mode == AnchorMode::Fixed
                    && st.anchor.pinned.is_empty()
                    && let Some(req) = requester
                {
                    st.anchor.pinned = vec![req];
                }
            });
            save_current_settings(game);
            format!("[RReturn] Key player mode: {}", mode.id())
        }
        _ => report_status(game),
    }
}

pub fn handle_autosave_subcommand(game: &mut Game<'_>, args: &[&str]) -> String {
    match args.first().copied().unwrap_or("status") {
        "on" | "interval" => {
            let sec = args.get(1).and_then(|s| s.parse::<i32>().ok());
            with_state_mut(|st| {
                st.auto_save = true;
                st.adaptive_mode = false;
                if let Some(s) = sec {
                    st.fixed_interval_sec = s.max(5);
                }
                st.current_interval_ticks = i64::from(st.fixed_interval_sec) * 20;
            });
            save_current_settings(game);
            "[RReturn] Interval auto-save enabled.".to_owned()
        }
        "adaptive" => {
            let sec = args.get(1).and_then(|s| s.parse::<i32>().ok());
            with_state_mut(|st| {
                st.auto_save = true;
                st.adaptive_mode = true;
                if let Some(s) = sec {
                    st.adaptive_interval_sec = s.max(60);
                }
            });
            save_current_settings(game);
            "[RReturn] Adaptive auto-save enabled.".to_owned()
        }
        "off" => {
            with_state_mut(|st| st.auto_save = false);
            save_current_settings(game);
            "[RReturn] Auto-save disabled.".to_owned()
        }
        _ => with_state(|st| {
            format!(
                "[RReturn] Auto-save: {} | adaptive: {} | interval: {}s",
                st.auto_save, st.adaptive_mode, st.fixed_interval_sec
            )
        }),
    }
}

pub fn handle_client_command(game: &mut Game<'_>, command: &str, ran: &mut bool) {
    let trimmed = command.trim().trim_start_matches('/');
    let Some(first) = trimmed.split_whitespace().next() else {
        return;
    };
    if first != "rreturn" {
        return;
    }
    *ran = true;

    let is_dev_cmd = trimmed.starts_with("rreturn dev");

    if trimmed.starts_with("rreturn scrub") {
        let permitted = has_level_4_permission(game, None);
        if !permitted {
            mod_chat(game, &tr("command.rreturn.no_permission"));
            return;
        }
        let lines = execute_rreturn_command(game, None, trimmed);
        for line in lines {
            mod_chat(game, &line);
        }
        return;
    }

    let is_rollback = trimmed == "rreturn load"
        || trimmed.starts_with("rreturn load ")
        || trimmed == "rreturn rollback"
        || trimmed.starts_with("rreturn rollback ")
        || trimmed == "rreturn rewind"
        || trimmed.starts_with("rreturn rewind ")
        || trimmed.starts_with("rreturn slot load ")
        || trimmed.starts_with("rreturn trigger rewind");
    let needs_level_4 = is_rollback
        || trimmed == "rreturn slot delete"
        || trimmed.starts_with("rreturn slot delete ")
        || trimmed == "rreturn slots delete"
        || trimmed.starts_with("rreturn slots delete ")
        || trimmed == "rreturn dev"
        || trimmed.starts_with("rreturn dev ");
    let cmd_owned = trimmed.to_owned();
    if let Some(server) = &game.integrated {
        if let Some((allowed, lines)) = server.call(move |srv| {
            let permitted = if needs_level_4 {
                has_level_4_permission(srv, None)
            } else {
                has_cheat_permission(srv, None)
            };
            if !permitted {
                return (false, vec![tr("command.rreturn.no_permission")]);
            }
            (true, execute_rreturn_command(srv, None, &cmd_owned))
        }) {
            if allowed && is_rollback {
                game.close_container();
                game.screen = super::super::Screen::Playing;
                let slot = with_state(|st| st.current_slot.clone());
                apply_client_level_rollback(game, &slot);
            }
            for line in lines {
                if is_dev_cmd {
                    game.native_chat(&line);
                } else {
                    mod_chat(game, &line);
                }
            }
        }
    } else {
        let permitted = if needs_level_4 {
            has_level_4_permission(game, None)
        } else {
            has_cheat_permission(game, None)
        };
        if !permitted {
            if is_dev_cmd {
                game.native_chat(&tr("command.rreturn.no_permission"));
            } else {
                mod_chat(game, &tr("command.rreturn.no_permission"));
            }
            return;
        }
        if is_rollback {
            game.close_container();
            game.screen = super::super::Screen::Playing;
        }
        let lines = execute_rreturn_command(game, None, &cmd_owned);
        if is_rollback {
            let slot = with_state(|st| st.current_slot.clone());
            apply_client_level_rollback(game, &slot);
        }
        for line in lines {
            if is_dev_cmd {
                game.native_chat(&line);
            } else {
                mod_chat(game, &line);
            }
        }
    }
}

pub fn intercept_owner_console_command(
    game: &mut Game<'_>,
    command: &str,
) -> ControlFlow<Vec<String>> {
    let trimmed = command.trim().trim_start_matches('/');
    if trimmed.split_whitespace().next() != Some("rreturn") {
        return ControlFlow::Continue(());
    }
    let owner = game.serving.as_ref().map(|s| s.owner);
    let lines = execute_rreturn_command(game, owner, trimmed);
    let is_dev_cmd = trimmed.starts_with("rreturn dev");
    let should_send = with_state(|st| st.dev_mode) || is_dev_cmd;
    if let Some(host) = &game.lan
        && let Some(owner_uuid) = owner
        && let Some(g) = host.hub.guests.iter().find(|g| g.uuid == owner_uuid)
    {
        if should_send {
            for line in &lines {
                g.send(&C::SystemChat(play::SystemChat {
                    content: literal(line),
                    overlay: false,
                }));
            }
        }
    }
    ControlFlow::Break(lines)
}

fn handle_scrub_subcommand(game: &mut Game<'_>, args: &[&str], requester: Option<u128>) -> String {
    if !has_level_4_permission(game, requester) {
        return tr("command.rreturn.no_permission");
    }
    let sub = args.first().copied().unwrap_or("status");
    match sub {
        "on" | "enable" | "1" | "true" => {
            with_state_mut(|st| st.scrub_enabled = true);
            if game.audio.capture.is_none() {
                game.audio.capture = Some(Vec::new());
            }
            game.audio.record_heard = true;
            if let Some(server) = &game.integrated {
                let _ = server.call(|_| {
                    with_state_mut(|st| st.scrub_enabled = true);
                });
            }
            save_current_settings(game);
            let state_str = tr("ui.rreturn.on");
            tr_args("command.rreturn.scrub.status", &[&state_str])
        }
        "off" | "disable" | "0" | "false" => {
            if is_scrubbing() {
                cancel_scrub(game);
            }
            with_state_mut(|st| st.scrub_enabled = false);
            with_scrub_ring_mut(|r| r.clear());
            clear_server_scrub();
            clear_reverse_audio_cache();
            game.audio.capture = None;
            game.audio.record_heard = false;
            if let Some(server) = &game.integrated {
                let _ = server.call(|_| {
                    with_state_mut(|st| st.scrub_enabled = false);
                    clear_server_scrub();
                });
            }
            save_current_settings(game);
            let state_str = tr("ui.rreturn.off");
            tr_args("command.rreturn.scrub.status", &[&state_str])
        }
        "toggle" => {
            let next = with_state(|st| !st.scrub_enabled);
            if !next && is_scrubbing() {
                cancel_scrub(game);
            }
            with_state_mut(|st| st.scrub_enabled = next);
            if !next {
                with_scrub_ring_mut(|r| r.clear());
                clear_server_scrub();
                clear_reverse_audio_cache();
                game.audio.capture = None;
                game.audio.record_heard = false;
            } else {
                if game.audio.capture.is_none() {
                    game.audio.capture = Some(Vec::new());
                }
                game.audio.record_heard = true;
            }
            if let Some(server) = &game.integrated {
                let _ = server.call(move |_| {
                    with_state_mut(|st| st.scrub_enabled = next);
                    if !next {
                        clear_server_scrub();
                    }
                });
            }
            save_current_settings(game);
            let state_str = if next {
                tr("ui.rreturn.on")
            } else {
                tr("ui.rreturn.off")
            };
            tr_args("command.rreturn.scrub.status", &[&state_str])
        }
        "start" => {
            if !with_state(|st| st.scrub_enabled) {
                return tr("command.rreturn.scrub.disabled");
            }
            start_scrub(game);
            "[RReturn] Scrub mode started. Rotate mouse wheel to rewind/advance.".to_owned()
        }
        "step" => {
            if !with_state(|st| st.scrub_enabled) {
                return tr("command.rreturn.scrub.disabled");
            }
            let val: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(-1.0);
            on_mouse_scroll(game, [0.0, val], [0, val.round() as i32]);
            snap_scrub_time_to_target();
            on_frame_render_pre(game, 0.0, 0.0);
            if let Some((curr, min_t, max_t)) = get_scrub_info() {
                format!("[RReturn] Scrub cursor at tick {:.2} (range: {}..{})", curr, min_t, max_t)
            } else {
                "[RReturn] Scrub mode not active.".to_owned()
            }
        }
        "commit" => {
            commit_scrub(game);
            "[RReturn] Scrub committed.".to_owned()
        }
        "cancel" => {
            cancel_scrub(game);
            "[RReturn] Scrub cancelled.".to_owned()
        }
        "status" => {
            let enabled = with_state(|st| st.scrub_enabled);
            let swinging = game.swing.current.is_some();
            let swing_anim = game.swing.animation;
            let p_count = game.particles.len();
            let s_count = with_scrub_ring(|r| r.frames.iter().map(|f| f.sounds.len()).sum::<usize>());
            let fov = game.view.fov_modifier;
            let walk_dist = game.avatar.walk_dist;
            let day_time = game.world.day_time;
            let rain_level = game.world.weather.rain_level.1;
            let srv_range = if let Some(server) = &game.integrated {
                server
                    .call(|_| server_scrub_time_range())
                    .flatten()
                    .unwrap_or((0, 0))
            } else {
                server_scrub_time_range().unwrap_or((0, 0))
            };
            if let Some((curr, min_t, max_t)) = get_scrub_info() {
                format!(
                    r#"{{"enabled":{},"active":true,"current_time":{:.2},"min_tick":{},"anchor_tick":{},"server_min_tick":{},"server_max_tick":{},"day_time":{},"rain_level":{:.3},"swinging":{},"swing_anim":{:.2},"particles":{},"sounds":{},"fov_modifier":{:.3},"walk_dist":{:.3}}}"#,
                    enabled, curr, min_t, max_t, srv_range.0, srv_range.1, day_time, rain_level, swinging, swing_anim, p_count, s_count, fov, walk_dist
                )
            } else {
                let range = with_scrub_ring(|r| r.time_range()).unwrap_or((0, 0));
                format!(
                    r#"{{"enabled":{},"active":false,"min_tick":{},"max_tick":{},"server_min_tick":{},"server_max_tick":{},"day_time":{},"rain_level":{:.3},"swinging":{},"swing_anim":{:.2},"particles":{},"sounds":{},"fov_modifier":{:.3},"walk_dist":{:.3}}}"#,
                    enabled, range.0, range.1, srv_range.0, srv_range.1, day_time, rain_level, swinging, swing_anim, p_count, s_count, fov, walk_dist
                )
            }
        }
        "rewind" => {
            if !with_state(|st| st.scrub_enabled) {
                return tr("command.rreturn.scrub.disabled");
            }
            let secs: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5.0);
            start_scrub(game);
            let ticks = secs * 20.0;
            step_scrub_ticks(-ticks);
            snap_scrub_time_to_target();
            on_frame_render_pre(game, 0.0, 0.0);
            commit_scrub(game);
            format!("[RReturn] Scrubbed back by {:.1} seconds.", secs)
        }
        "rewind_ticks" => {
            if !with_state(|st| st.scrub_enabled) {
                return tr("command.rreturn.scrub.disabled");
            }
            let ticks: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20.0);
            start_scrub(game);
            step_scrub_ticks(-ticks);
            snap_scrub_time_to_target();
            on_frame_render_pre(game, 0.0, 0.0);
            commit_scrub(game);
            format!("[RReturn] Scrubbed back by {:.0} ticks.", ticks)
        }
        _ => "[RReturn] Usage: /rreturn scrub [on|off|toggle|start|step <N>|commit|cancel|status|rewind <sec>]".to_owned(),
    }
}

pub fn intercept_guest_command(
    game: &mut Game<'_>,
    conn: u32,
    command: &str,
) -> ControlFlow<()> {
    let trimmed = command.trim().trim_start_matches('/');
    if trimmed.split_whitespace().next() != Some("rreturn") {
        return ControlFlow::Continue(());
    }
    let Some(host) = game.lan.as_ref() else {
        return ControlFlow::Continue(());
    };
    let requester = host.hub.guest(conn).map(|g| g.uuid);
    let is_owner = requester.is_some_and(|u| host.owner.as_ref().is_some_and(|o| o.uuid == u));
    let needs_level_4 = trimmed == "rreturn load"
        || trimmed.starts_with("rreturn load ")
        || trimmed == "rreturn rollback"
        || trimmed.starts_with("rreturn rollback ")
        || trimmed == "rreturn rewind"
        || trimmed.starts_with("rreturn rewind ")
        || trimmed == "rreturn slot load"
        || trimmed.starts_with("rreturn slot load ")
        || trimmed == "rreturn slots load"
        || trimmed.starts_with("rreturn slots load ")
        || trimmed == "rreturn slot delete"
        || trimmed.starts_with("rreturn slot delete ")
        || trimmed == "rreturn slots delete"
        || trimmed.starts_with("rreturn slots delete ")
        || trimmed.starts_with("rreturn trigger rewind")
        || trimmed == "rreturn dev"
        || trimmed.starts_with("rreturn dev ");
    let min_op = if needs_level_4 { 4 } else { 2 };
    let has_op = host.hub.guest(conn).is_some_and(|g| {
        g.permission >= min_op || host.hub.ops.get(&g.uuid).copied().unwrap_or(0) >= min_op
    });
    let is_dev_cmd = trimmed.starts_with("rreturn dev");
    let should_send = with_state(|st| st.dev_mode) || is_dev_cmd;
    let allowed = has_op || (is_owner && game.allow_commands());
    if !allowed {
        if should_send {
            if let Some(g) = host.hub.guest(conn) {
                let msg = tr("command.rreturn.no_permission");
                g.send(&C::SystemChat(play::SystemChat {
                    content: literal(&msg),
                    overlay: false,
                }));
            }
        }
        return ControlFlow::Break(());
    }
    let lines = execute_rreturn_command(game, requester, trimmed);
    if should_send {
        if let Some(host) = game.lan.as_ref()
            && let Some(g) = host.hub.guest(conn)
        {
            for line in lines {
                g.send(&C::SystemChat(play::SystemChat {
                    content: literal(&line),
                    overlay: false,
                }));
            }
        }
    }
    ControlFlow::Break(())
}


pub fn load_saved_settings(game: &Game<'_>) {
    let parse_num = |s: &str| -> Option<i32> {
        s.parse::<f64>().ok().map(|v| v as i32).or_else(|| s.parse::<i32>().ok())
    };
    let auto_save = game
        .native_setting(MOD_ID, "auto_save")
        .map(|v| v != "false");
    let adaptive = game
        .native_setting(MOD_ID, "adaptive_mode")
        .map(|v| v != "false");
    let interval = game
        .native_setting(MOD_ID, "fixed_interval_sec")
        .and_then(|v| parse_num(&v));
    let mode = game
        .native_setting(MOD_ID, "anchor_mode")
        .map(|v| AnchorMode::by_id(&v));
    let cooldown = game
        .native_setting(MOD_ID, "rollback_cooldown_sec")
        .and_then(|v| parse_num(&v));
    let boss_save = game
        .native_setting(MOD_ID, "save_on_boss_defeat")
        .map(|v| v != "false");
    let logs = game.native_setting(MOD_ID, "logs").map(|v| v == "true");
    let f3_hitboxes = game
        .native_setting(MOD_ID, "f3_loop_hitboxes")
        .map(|v| v != "false");
    let dev_mode = game
        .native_setting(MOD_ID, "dev_mode")
        .map(|v| v == "true");
    let scrub_enabled = game
        .native_setting(MOD_ID, "scrub_enabled")
        .map(|v| v == "true" || v == "1");

    let json_cfg = fs::read_to_string(Path::new("config").join("rreturn.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());

    with_state_mut(|st| {
        if let Some(v) = &json_cfg {
            let b = |val: &serde_json::Value, d: bool| val.as_bool().unwrap_or(d);
            let rb = &v["checkpointPolicy"]["rollback"];
            if rb.is_object() {
                st.policy.blocks = b(&rb["blocks"], true);
                st.policy.biomes = b(&rb["biomes"], true);
                st.policy.block_entities = b(&rb["block_entities"], true);
                st.policy.block_ticks = b(&rb["block_ticks"], true);
                st.policy.fluid_ticks = b(&rb["fluid_ticks"], true);
                st.policy.block_events = b(&rb["block_events"], true);
                let ent = &rb["entities"];
                if ent.is_object() {
                    st.policy.entities_presence = b(&ent["presence"], true);
                    st.policy.dropped_items = b(&ent["dropped_items"], true);
                    st.policy.experience_orbs = b(&ent["experience_orbs"], true);
                }
                let pl = &rb["players"];
                if pl.is_object() {
                    st.policy.player_position = b(&pl["position"], true);
                    st.policy.player_motion = b(&pl["motion"], true);
                    st.policy.player_health = b(&pl["health"], true);
                    st.policy.player_hunger = b(&pl["hunger"], true);
                    st.policy.player_experience = b(&pl["experience"], true);
                    st.policy.player_inventory = b(&pl["inventory"], true);
                    st.policy.player_ender_chest = b(&pl["ender_chest"], true);
                    st.policy.player_potion_effects = b(&pl["potion_effects"], true);
                    st.policy.player_cooldowns = b(&pl["cooldowns"], true);
                    st.policy.player_abilities = b(&pl["abilities"], true);
                    st.policy.player_recipe_book = b(&pl["recipe_book"], true);
                    st.policy.player_spawn_point = b(&pl["spawn_point"], true);
                    st.policy.player_stats = b(&pl["stats"], true);
                    st.policy.preserve_new_player_inventory =
                        b(&pl["preserve_new_player_inventory"], false);
                }
                let w = &rb["world"];
                if w.is_object() {
                    st.policy.world_time = b(&w["time"], true);
                    st.policy.world_weather = b(&w["weather"], true);
                    st.policy.world_raids = b(&w["raids"], true);
                    st.policy.world_dragon_fight = b(&w["dragon_fight"], true);
                    st.policy.world_scoreboard = b(&w["scoreboard"], true);
                    st.policy.world_level_rng = b(&w["level_rng"], true);
                    st.policy.world_difficulty = b(&w["difficulty"], true);
                    st.policy.world_spawn = b(&w["world_spawn"], true);
                    let sg = &w["server_globals"];
                    if sg.is_object() {
                        st.policy.server_bossbars = b(&sg["bossbars"], true);
                        st.policy.server_forced_chunks = b(&sg["forced_chunks"], true);
                        st.policy.server_world_border = b(&sg["world_border"], true);
                        st.policy.server_game_rules = b(&sg["game_rules"], true);
                    }
                }
            }
            let ad = &v["adaptive"];
            if ad.is_object() {
                if let Some(gap) = ad["min_save_gap_seconds"].as_i64() {
                    st.min_save_gap_sec = (gap as i32).max(5);
                }
                if let Some(rel) = ad["relax_time_seconds"].as_i64() {
                    st.relax_time_sec = (rel as i32).max(1);
                }
                if let Some(pct) = ad["post_combat_save_percent"].as_i64() {
                    st.post_combat_save_pct = (pct as i32).clamp(0, 100);
                }
                st.save_on_boss_defeat = b(&ad["save_on_boss_defeat"], st.save_on_boss_defeat);
            }
            let sc = &v["scrub"];
            if sc.is_object() {
                if let Some(en) = sc["enabled"].as_bool() {
                    st.scrub_enabled = en;
                }
            } else if let Some(en) = v["scrub_enabled"].as_bool() {
                st.scrub_enabled = en;
            }
        }
        if let Some(v) = auto_save {
            st.auto_save = v;
        }
        if let Some(v) = adaptive {
            st.adaptive_mode = v;
        }
        if let Some(v) = interval {
            st.fixed_interval_sec = v.max(5);
            st.current_interval_ticks = i64::from(st.fixed_interval_sec) * 20;
        }
        if let Some(v) = mode {
            st.anchor.mode = v;
        }
        if let Some(v) = cooldown {
            st.anchor.rollback_cooldown_seconds = v.max(0);
        }
        if let Some(v) = boss_save {
            st.save_on_boss_defeat = v;
        }
        if let Some(v) = logs {
            st.logs = v;
        }
        if let Some(v) = f3_hitboxes {
            st.f3_loop_hitboxes = v;
        }
        if let Some(v) = dev_mode {
            st.dev_mode = v;
        } else if std::env::var_os("RRETURN_DEV").is_some_and(|v| v == "1" || v == "true") {
            st.dev_mode = true;
        }
        if let Some(v) = scrub_enabled {
            st.scrub_enabled = v;
        }
    });

    if !with_state(|st| st.scrub_enabled) {
        with_scrub_ring_mut(|r| r.clear());
        clear_server_scrub();
        clear_reverse_audio_cache();
    }
}

pub fn save_current_settings(game: &Game<'_>) {
    with_state(|st| {
        game.native_set_setting(
            MOD_ID,
            "auto_save",
            if st.auto_save { "true" } else { "false" },
        );
        game.native_set_setting(
            MOD_ID,
            "adaptive_mode",
            if st.adaptive_mode { "true" } else { "false" },
        );
        game.native_set_setting(
            MOD_ID,
            "fixed_interval_sec",
            &st.fixed_interval_sec.to_string(),
        );
        let mode_idx = match st.anchor.mode {
            AnchorMode::Fixed => "0",
            AnchorMode::Multi => "1",
            AnchorMode::Everyone => "2",
            AnchorMode::Rotating => "3",
        };
        game.native_set_setting(MOD_ID, "anchor_mode", mode_idx);
        game.native_set_setting(
            MOD_ID,
            "rollback_cooldown_sec",
            &st.anchor.rollback_cooldown_seconds.to_string(),
        );
        game.native_set_setting(
            MOD_ID,
            "save_on_boss_defeat",
            if st.save_on_boss_defeat {
                "true"
            } else {
                "false"
            },
        );
        game.native_set_setting(MOD_ID, "logs", if st.logs { "true" } else { "false" });
        game.native_set_setting(
            MOD_ID,
            "f3_loop_hitboxes",
            if st.f3_loop_hitboxes { "true" } else { "false" },
        );
        game.native_set_setting(
            MOD_ID,
            "dev_mode",
            if st.dev_mode { "true" } else { "false" },
        );
        game.native_set_setting(
            MOD_ID,
            "scrub_enabled",
            if st.scrub_enabled { "true" } else { "false" },
        );
    });
}


#[derive(Clone, Copy, Debug)]
pub struct MobTimelineState {
    pub pos: [f64; 3],
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub health: f32,
}

pub struct LoopTracker {
    pub checkpoint_tick: i64,
    pub previous_tracks: FxHashMap<u32, Vec<(i64, MobTimelineState)>>,
    pub current_tracks: FxHashMap<u32, Vec<(i64, MobTimelineState)>>,
}

impl LoopTracker {
    pub fn new() -> Self {
        Self {
            checkpoint_tick: 0,
            previous_tracks: FxHashMap::default(),
            current_tracks: FxHashMap::default(),
        }
    }

    pub fn on_checkpoint(&mut self, save_tick: i64) {
        self.checkpoint_tick = save_tick;
        self.previous_tracks.clear();
        self.current_tracks.clear();
    }

    pub fn on_rollback(&mut self, restore_tick: i64) {
        self.checkpoint_tick = restore_tick;
        self.previous_tracks = std::mem::take(&mut self.current_tracks);
        self.current_tracks.clear();
    }

    pub fn record_tick(&mut self, now_tick: i64, mobs: &horizon_client::join_seq::JoinList<Mob>) {
        let delta_t = now_tick - self.checkpoint_tick;
        if delta_t < 0 {
            return;
        }
        for m in mobs.iter() {
            if m.removed {
                continue;
            }
            let track = self.current_tracks.entry(m.id).or_default();
            if track.len() > 3600 {
                track.remove(0);
            }
            track.push((
                delta_t,
                MobTimelineState {
                    pos: [m.position.x, m.position.y, m.position.z],
                    head_yaw: m.head_yaw,
                    head_pitch: m.head_pitch,
                    health: m.health,
                },
            ));
        }
    }

    pub fn get_mob_color(
        &self,
        mob_id: u32,
        now_tick: i64,
        current_pos: [f64; 3],
        current_yaw: f32,
        current_hp: f32,
    ) -> u32 {
        let Some(prev_track) = self.previous_tracks.get(&mob_id) else {
            return 0xFFFF_FFFF;
        };

        if prev_track.is_empty() {
            return 0xFFFF_FFFF;
        }

        let delta_t = (now_tick - self.checkpoint_tick).max(0);
        let frame = match prev_track.binary_search_by_key(&delta_t, |&(t, _)| t) {
            Ok(idx) => Some(&prev_track[idx].1),
            Err(idx) => {
                if idx == 0 {
                    prev_track.first().map(|(_, f)| f)
                } else if idx >= prev_track.len() {
                    prev_track.last().map(|(_, f)| f)
                } else {
                    let (t_left, f_left) = &prev_track[idx - 1];
                    let (t_right, f_right) = &prev_track[idx];
                    if (delta_t - t_left).abs() <= (delta_t - t_right).abs() {
                        Some(f_left)
                    } else {
                        Some(f_right)
                    }
                }
            }
        };

        let Some(prev_state) = frame else {
            return 0xFFFF_FFFF;
        };

        let dx = current_pos[0] - prev_state.pos[0];
        let dy = current_pos[1] - prev_state.pos[1];
        let dz = current_pos[2] - prev_state.pos[2];
        let dist_sq = dx * dx + dy * dy + dz * dz;

        let mut dyaw = (current_yaw - prev_state.head_yaw).abs() % 360.0;
        if dyaw > 180.0 {
            dyaw = 360.0 - dyaw;
        }

        let dhp = (current_hp - prev_state.health).abs();

        if dist_sq <= (0.35 * 0.35) && dyaw <= 40.0 && dhp < 0.5 {
            0xFF22_FF55
        } else {
            0xFFFF_3333
        }
    }
}

static LOOP_TRACKER: OnceLock<RwLock<LoopTracker>> = OnceLock::new();

pub fn loop_tracker() -> &'static RwLock<LoopTracker> {
    LOOP_TRACKER.get_or_init(|| RwLock::new(LoopTracker::new()))
}

pub fn process_hitbox_lines(game: &Game<'_>, lines: &mut Vec<horizon_client::gizmos::Line>) {
    let enabled = with_state(|st| st.f3_loop_hitboxes);
    if !enabled {
        return;
    }

    let tracker_guard = match loop_tracker().read() {
        Ok(g) => g,
        Err(_) => return,
    };

    let now_tick = game.world.game_time;

    for m in game.mobs.iter() {
        if m.removed || m.invisible {
            continue;
        }
        let pos = [m.position.x, m.position.y, m.position.z];
        let color = tracker_guard.get_mob_color(m.id, now_tick, pos, m.head_yaw, m.health);

        if color == 0xFFFF_FFFF {
            continue;
        }

        let half = f64::from(m.width()) / 2.0;
        let min_x = pos[0] - half - 0.08;
        let max_x = pos[0] + half + 0.08;
        let min_y = pos[1] - 0.08;
        let max_y = pos[1] + f64::from(m.height()) + 0.08;
        let min_z = pos[2] - half - 0.08;
        let max_z = pos[2] + half + 0.08;

        for line in lines.iter_mut() {
            if line.color == 0xFFFF_FFFF {
                let inside_start = line.start[0] >= min_x && line.start[0] <= max_x
                    && line.start[1] >= min_y && line.start[1] <= max_y
                    && line.start[2] >= min_z && line.start[2] <= max_z;
                let inside_end = line.end[0] >= min_x && line.end[0] <= max_x
                    && line.end[1] >= min_y && line.end[1] <= max_y
                    && line.end[2] >= min_z && line.end[2] <= max_z;
                if inside_start && inside_end {
                    line.color = color;
                }
            }
        }
    }
}


pub const RRTL_MAGIC: [u8; 4] = *b"RRTL";
pub const RRTL_VERSION: u16 = 1;
pub const RRTL_HEADER_LEN: u64 = 64;
pub const RRTL_SEGMENT_TICKS: usize = 100;
pub const MAX_RRTL_SERVER_RAM_BYTES: usize = 96 * 1024 * 1024;
pub const MAX_RRTL_CLIENT_RAM_BYTES: usize = 32 * 1024 * 1024;
const PARTICLE_LRU_CAP: usize = 8;

pub const RRTL_STREAM_MOBS: u8 = 3;
pub const RRTL_STREAM_PARTICLES: u8 = 6;
pub const RRTL_STREAM_CLIENT_MOBS: u8 = 7;

#[derive(Clone, Copy, Debug)]
pub struct MobPoseRecord {
    pub id: u32,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub body_yaw: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub limb_position: f32,
    pub limb_speed: f32,
    pub attack_anim: f32,
    pub swell: f32,
    pub health: f32,
    pub alive: bool,
    pub hurt_time: i32,
    pub death_time: i32,
    pub sheared: bool,
    pub color: u8,
    pub size: i32,
}

pub fn rrtl_crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[derive(Clone, Copy, Debug)]
pub struct RrtlDiskSlice {
    pub offset: u64,
    pub len: u32,
    pub crc32: u32,
}

#[derive(Clone)]
pub enum RrtlBlob {
    RamLz4 {
        data: Vec<u8>,
        raw_len: usize,
    },
    DiskZlib {
        slice: RrtlDiskSlice,
        raw_len: usize,
    },
}

impl RrtlBlob {
    pub fn ram_bytes(&self) -> usize {
        match self {
            Self::RamLz4 { data, .. } => data.len(),
            Self::DiskZlib { .. } => 0,
        }
    }

    pub fn disk_bytes(&self) -> usize {
        match self {
            Self::RamLz4 { .. } => 0,
            Self::DiskZlib { slice, .. } => slice.len as usize,
        }
    }

    pub fn raw_bytes(&self) -> usize {
        match self {
            Self::RamLz4 { raw_len, .. } | Self::DiskZlib { raw_len, .. } => *raw_len,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RrtlBranchMeta {
    pub branch_id: u32,
    pub parent_branch_id: Option<u32>,
    pub split_tick: i64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RrtlStats {
    pub active_branch_id: u32,
    pub branch_count: usize,
    pub server_ram_bytes: usize,
    pub server_disk_bytes: usize,
    pub server_raw_bytes: usize,
    pub server_sealed_segments: usize,
    pub client_ram_bytes: usize,
    pub client_disk_bytes: usize,
    pub client_raw_bytes: usize,
    pub client_sealed_segments: usize,
    pub spilled_blobs: usize,
}

struct RrtlDiskFile {
    path: PathBuf,
    file: File,
    write_pos: u64,
    world_seed: i64,
}

impl RrtlDiskFile {
    fn open_fresh(world_root: &Path, world_seed: i64) -> Option<Self> {
        let dir = world_root.join("rreturn");
        fs::create_dir_all(&dir).ok()?;
        let path = dir.join("timeline.rrtl");
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .ok()?;
        let _ = file.try_lock();
        let mut header = [0u8; 64];
        header[0..4].copy_from_slice(&RRTL_MAGIC);
        header[4..6].copy_from_slice(&RRTL_VERSION.to_le_bytes());
        header[6..8].copy_from_slice(&1u16.to_le_bytes());
        header[8..16].copy_from_slice(&world_seed.to_le_bytes());
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        header[16..24].copy_from_slice(&now_ms.to_le_bytes());
        file.write_all(&header).ok()?;
        Some(Self {
            path,
            file,
            write_pos: RRTL_HEADER_LEN,
            world_seed,
        })
    }

    fn append_zlib(
        &mut self,
        seg_id: u64,
        branch_id: u32,
        parent_seg_id: u64,
        stream_kind: u8,
        start_tick: i64,
        end_tick: i64,
        zlib_bytes: &[u8],
    ) -> Option<RrtlDiskSlice> {
        let len = u32::try_from(zlib_bytes.len()).ok()?;
        let crc = rrtl_crc32(zlib_bytes);
        self.file.seek(SeekFrom::Start(self.write_pos)).ok()?;
        let mut frame_hdr = [0u8; 48];
        frame_hdr[0..8].copy_from_slice(&seg_id.to_le_bytes());
        frame_hdr[8..12].copy_from_slice(&branch_id.to_le_bytes());
        frame_hdr[12..20].copy_from_slice(&parent_seg_id.to_le_bytes());
        frame_hdr[20] = stream_kind;
        frame_hdr[21] = Compression::Zlib as u8;
        frame_hdr[24..32].copy_from_slice(&start_tick.to_le_bytes());
        frame_hdr[32..40].copy_from_slice(&end_tick.to_le_bytes());
        frame_hdr[40..44].copy_from_slice(&len.to_le_bytes());
        frame_hdr[44..48].copy_from_slice(&crc.to_le_bytes());
        self.file.write_all(&frame_hdr).ok()?;
        let payload_offset = self.write_pos + 48;
        self.file.write_all(zlib_bytes).ok()?;
        self.write_pos = payload_offset + u64::from(len);
        Some(RrtlDiskSlice {
            offset: payload_offset,
            len,
            crc32: crc,
        })
    }

    fn read_slice(&mut self, slice: RrtlDiskSlice) -> Option<Vec<u8>> {
        self.file.seek(SeekFrom::Start(slice.offset)).ok()?;
        let mut buf = vec![0u8; slice.len as usize];
        self.file.read_exact(&mut buf).ok()?;
        if rrtl_crc32(&buf) != slice.crc32 {
            return None;
        }
        Some(buf)
    }
}

struct RrtlClientSegment {
    seg_id: u64,
    start_tick: i64,
    end_tick: i64,
    blob: RrtlBlob,
}

#[derive(Default)]
struct RrtlGlobalStore {
    world_root: Option<PathBuf>,
    world_seed: i64,
    disk: Option<RrtlDiskFile>,
    active_branch_id: u32,
    next_branch_id: u32,
    branches: Vec<RrtlBranchMeta>,
    stats: RrtlStats,
    particle_segments: VecDeque<RrtlClientSegment>,
    particle_lru: VecDeque<(u64, Vec<Vec<ParticleTickState>>)>,
    client_mob_segments: VecDeque<RrtlClientSegment>,
    client_mob_lru: VecDeque<(u64, Vec<Vec<MobPoseRecord>>)>,
}

impl RrtlGlobalStore {
    fn ensure_disk(&mut self) -> Option<&mut RrtlDiskFile> {
        if self.disk.is_none() {
            let root = self.world_root.as_ref()?;
            self.disk = RrtlDiskFile::open_fresh(root, self.world_seed);
        }
        self.disk.as_mut()
    }

    fn spill_lz4_to_disk(
        &mut self,
        seg_id: u64,
        branch_id: u32,
        parent_seg_id: u64,
        stream_kind: u8,
        start_tick: i64,
        end_tick: i64,
        lz4_bytes: &[u8],
        raw_len: usize,
    ) -> Option<RrtlBlob> {
        let raw = Compression::Lz4
            .decode(lz4_bytes, raw_len.saturating_add(64).max(64 * 1024 * 1024))
            .ok()?;
        let zlib = Compression::Zlib.encode(&raw).ok()?;
        let disk = self.ensure_disk()?;
        let slice = disk.append_zlib(
            seg_id,
            branch_id,
            parent_seg_id,
            stream_kind,
            start_tick,
            end_tick,
            &zlib,
        )?;
        self.stats.spilled_blobs += 1;
        Some(RrtlBlob::DiskZlib { slice, raw_len })
    }

    fn decode_blob_raw(&mut self, blob: &RrtlBlob) -> Option<Vec<u8>> {
        match blob {
            RrtlBlob::RamLz4 { data, raw_len } => Compression::Lz4
                .decode(data, raw_len.saturating_add(64).max(64 * 1024 * 1024))
                .ok(),
            RrtlBlob::DiskZlib { slice, raw_len } => {
                let disk = self.disk.as_mut()?;
                let zlib = disk.read_slice(*slice)?;
                Compression::Zlib
                    .decode(&zlib, raw_len.saturating_add(64).max(64 * 1024 * 1024))
                    .ok()
            }
        }
    }

    fn recompute_client_stats(&mut self) {
        let mut ram = 0usize;
        let mut disk = 0usize;
        let mut raw = 0usize;
        for seg in self
            .particle_segments
            .iter()
            .chain(self.client_mob_segments.iter())
        {
            ram += seg.blob.ram_bytes();
            disk += seg.blob.disk_bytes();
            raw += seg.blob.raw_bytes();
        }
        self.stats.client_ram_bytes = ram;
        self.stats.client_disk_bytes = disk;
        self.stats.client_raw_bytes = raw;
        self.stats.client_sealed_segments = self.particle_segments.len();
    }

    fn maybe_spill_client(&mut self) {
        self.recompute_client_stats();
        let branch_id = self.active_branch_id;
        let mut ram_now = self.stats.client_ram_bytes;
        if ram_now <= MAX_RRTL_CLIENT_RAM_BYTES {
            return;
        }
        let plen = self.particle_segments.len();
        for i in 0..plen.saturating_sub(2) {
            if ram_now <= MAX_RRTL_CLIENT_RAM_BYTES {
                break;
            }
            let (sid, s_t, e_t, data_opt) = {
                let seg = &self.particle_segments[i];
                match &seg.blob {
                    RrtlBlob::RamLz4 { data, raw_len } => (
                        seg.seg_id,
                        seg.start_tick,
                        seg.end_tick,
                        Some((data.clone(), *raw_len)),
                    ),
                    RrtlBlob::DiskZlib { .. } => (seg.seg_id, seg.start_tick, seg.end_tick, None),
                }
            };
            if let Some((data, rlen)) = data_opt {
                let freed = data.len();
                if let Some(spilled) = self.spill_lz4_to_disk(
                    sid,
                    branch_id,
                    0,
                    RRTL_STREAM_PARTICLES,
                    s_t,
                    e_t,
                    &data,
                    rlen,
                ) {
                    self.particle_segments[i].blob = spilled;
                    ram_now = ram_now.saturating_sub(freed);
                }
            }
        }
        let mlen = self.client_mob_segments.len();
        for i in 0..mlen.saturating_sub(2) {
            if ram_now <= MAX_RRTL_CLIENT_RAM_BYTES {
                break;
            }
            let (sid, s_t, e_t, data_opt) = {
                let seg = &self.client_mob_segments[i];
                match &seg.blob {
                    RrtlBlob::RamLz4 { data, raw_len } => (
                        seg.seg_id,
                        seg.start_tick,
                        seg.end_tick,
                        Some((data.clone(), *raw_len)),
                    ),
                    RrtlBlob::DiskZlib { .. } => (seg.seg_id, seg.start_tick, seg.end_tick, None),
                }
            };
            if let Some((data, rlen)) = data_opt {
                let freed = data.len();
                if let Some(spilled) = self.spill_lz4_to_disk(
                    sid,
                    branch_id,
                    0,
                    RRTL_STREAM_CLIENT_MOBS,
                    s_t,
                    e_t,
                    &data,
                    rlen,
                ) {
                    self.client_mob_segments[i].blob = spilled;
                    ram_now = ram_now.saturating_sub(freed);
                }
            }
        }
        self.recompute_client_stats();
    }

    fn clear_all(&mut self) {
        if let Some(d) = self.disk.take() {
            let path = d.path.clone();
            drop(d);
            let _ = fs::remove_file(path);
        }
        self.particle_segments.clear();
        self.particle_lru.clear();
        self.client_mob_segments.clear();
        self.client_mob_lru.clear();
        self.active_branch_id = 0;
        self.next_branch_id = 1;
        self.branches.clear();
        self.stats = RrtlStats::default();
    }
}

static RRTL_STORE: OnceLock<Mutex<RrtlGlobalStore>> = OnceLock::new();

fn rrtl_store() -> &'static Mutex<RrtlGlobalStore> {
    RRTL_STORE.get_or_init(|| {
        Mutex::new(RrtlGlobalStore {
            next_branch_id: 1,
            ..Default::default()
        })
    })
}

pub fn rrtl_configure_world(world_root: &Path, world_seed: i64) {
    if let Ok(mut st) = rrtl_store().lock() {
        let changed = st.world_root.as_deref() != Some(world_root) || st.world_seed != world_seed;
        if changed {
            st.clear_all();
            st.world_root = Some(world_root.to_path_buf());
            st.world_seed = world_seed;
            st.branches.push(RrtlBranchMeta {
                branch_id: 0,
                parent_branch_id: None,
                split_tick: 0,
            });
            st.stats.branch_count = 1;
        }
    }
}

pub fn rrtl_begin_branch(split_tick: i64) -> u32 {
    if let Ok(mut st) = rrtl_store().lock() {
        let parent = st.active_branch_id;
        let next_id = st.next_branch_id;
        st.next_branch_id = st.next_branch_id.wrapping_add(1).max(1);
        st.active_branch_id = next_id;
        st.branches.push(RrtlBranchMeta {
            branch_id: next_id,
            parent_branch_id: Some(parent),
            split_tick,
        });
        st.stats.active_branch_id = next_id;
        st.stats.branch_count = st.branches.len();
        next_id
    } else {
        0
    }
}

pub fn rrtl_active_branch() -> u32 {
    rrtl_store()
        .lock()
        .map(|s| s.active_branch_id)
        .unwrap_or(0)
}

pub fn rrtl_update_server_stats(
    ram_bytes: usize,
    disk_bytes: usize,
    raw_bytes: usize,
    sealed_segments: usize,
) {
    if let Ok(mut st) = rrtl_store().lock() {
        st.stats.server_ram_bytes = ram_bytes;
        st.stats.server_disk_bytes = disk_bytes;
        st.stats.server_raw_bytes = raw_bytes;
        st.stats.server_sealed_segments = sealed_segments;
    }
}

pub fn rrtl_spill_server_blob(
    seg_id: u64,
    branch_id: u32,
    parent_seg_id: u64,
    start_tick: i64,
    end_tick: i64,
    blob: &mut RrtlBlob,
) -> bool {
    let RrtlBlob::RamLz4 { data, raw_len } = blob else {
        return false;
    };
    let raw_len = *raw_len;
    if let Ok(mut st) = rrtl_store().lock()
        && let Some(spilled) = st.spill_lz4_to_disk(
            seg_id,
            branch_id,
            parent_seg_id,
            RRTL_STREAM_MOBS,
            start_tick,
            end_tick,
            data,
            raw_len,
        )
    {
        *blob = spilled;
        return true;
    }
    false
}

pub fn rrtl_decode_blob_raw(blob: &RrtlBlob) -> Option<Vec<u8>> {
    rrtl_store().lock().ok()?.decode_blob_raw(blob)
}

pub fn rrtl_memory_stats() -> RrtlStats {
    rrtl_store()
        .lock()
        .map(|s| s.stats)
        .unwrap_or_default()
}

pub fn rrtl_clear_all() {
    if let Ok(mut st) = rrtl_store().lock() {
        st.clear_all();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ParticleTickState {
    pub id: u32,
    pub template_id: u32,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub size: f32,
    pub rgba: [f32; 4],
    pub age: i32,
}

fn encode_particles_soa_raw(frames: &[Vec<ParticleTickState>]) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    for states in frames {
        let n = states.len();
        raw.extend_from_slice(&(n as u32).to_le_bytes());
        let mut prev_id = 0u32;
        for s in states {
            raw.extend_from_slice(&s.id.wrapping_sub(prev_id).to_le_bytes());
            prev_id = s.id;
        }
        let mut prev_tpl = 0u32;
        for s in states {
            raw.extend_from_slice(&(s.template_id ^ prev_tpl).to_le_bytes());
            prev_tpl = s.template_id;
        }
        for axis in 0..3 {
            let mut prev = 0u64;
            for s in states {
                let bits = s.pos[axis].to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }
        for axis in 0..3 {
            let mut prev = 0u64;
            for s in states {
                let bits = s.vel[axis].to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }
        let mut prev_sz = 0u32;
        for s in states {
            let bits = s.size.to_bits();
            raw.extend_from_slice(&(bits ^ prev_sz).to_le_bytes());
            prev_sz = bits;
        }
        for ch in 0..4 {
            let mut prev = 0u32;
            for s in states {
                let bits = s.rgba[ch].to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }
        for s in states {
            raw.extend_from_slice(&s.age.to_le_bytes());
        }
    }
    raw
}

fn decode_particles_soa_raw(raw: &[u8]) -> Option<Vec<Vec<ParticleTickState>>> {
    let mut pos = 0usize;
    let read_u32 = |buf: &[u8], idx: &mut usize| -> Option<u32> {
        let slice = buf.get(*idx..*idx + 4)?;
        *idx += 4;
        Some(u32::from_le_bytes(slice.try_into().ok()?))
    };
    let read_u64 = |buf: &[u8], idx: &mut usize| -> Option<u64> {
        let slice = buf.get(*idx..*idx + 8)?;
        *idx += 8;
        Some(u64::from_le_bytes(slice.try_into().ok()?))
    };
    let frame_count = read_u32(raw, &mut pos)? as usize;
    let mut out = Vec::with_capacity(frame_count);
    for _ in 0..frame_count {
        let n = read_u32(raw, &mut pos)? as usize;
        let mut ids = Vec::with_capacity(n);
        let mut prev_id = 0u32;
        for _ in 0..n {
            prev_id = prev_id.wrapping_add(read_u32(raw, &mut pos)?);
            ids.push(prev_id);
        }
        let mut tpls = Vec::with_capacity(n);
        let mut prev_tpl = 0u32;
        for _ in 0..n {
            prev_tpl ^= read_u32(raw, &mut pos)?;
            tpls.push(prev_tpl);
        }
        let mut read_f64_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f64>> {
            let mut col = Vec::with_capacity(n);
            let mut prev = 0u64;
            for _ in 0..n {
                prev ^= read_u64(buf, idx)?;
                col.push(f64::from_bits(prev));
            }
            Some(col)
        };
        let mut read_f32_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f32>> {
            let mut col = Vec::with_capacity(n);
            let mut prev = 0u32;
            for _ in 0..n {
                prev ^= read_u32(buf, idx)?;
                col.push(f32::from_bits(prev));
            }
            Some(col)
        };
        let px = read_f64_col(raw, &mut pos)?;
        let py = read_f64_col(raw, &mut pos)?;
        let pz = read_f64_col(raw, &mut pos)?;
        let vx = read_f64_col(raw, &mut pos)?;
        let vy = read_f64_col(raw, &mut pos)?;
        let vz = read_f64_col(raw, &mut pos)?;
        let sz = read_f32_col(raw, &mut pos)?;
        let r = read_f32_col(raw, &mut pos)?;
        let g = read_f32_col(raw, &mut pos)?;
        let b = read_f32_col(raw, &mut pos)?;
        let a = read_f32_col(raw, &mut pos)?;
        let mut frame = Vec::with_capacity(n);
        for i in 0..n {
            let age = read_u32(raw, &mut pos)? as i32;
            frame.push(ParticleTickState {
                id: ids[i],
                template_id: tpls[i],
                pos: [px[i], py[i], pz[i]],
                vel: [vx[i], vy[i], vz[i]],
                size: sz[i],
                rgba: [r[i], g[i], b[i], a[i]],
                age,
            });
        }
        out.push(frame);
    }
    Some(out)
}

fn encode_client_mobs_soa_raw(frames: &[Vec<MobPoseRecord>]) -> Vec<u8> {
    let mut raw = Vec::new();
    let total: usize = frames.iter().map(Vec::len).sum();
    raw.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    raw.extend_from_slice(&(total as u32).to_le_bytes());
    for f in frames {
        raw.extend_from_slice(&(f.len() as u32).to_le_bytes());
    }
    let flat: Vec<&MobPoseRecord> = frames.iter().flat_map(|f| f.iter()).collect();
    let mut prev_id = 0u32;
    for p in &flat {
        raw.extend_from_slice(&p.id.wrapping_sub(prev_id).to_le_bytes());
        prev_id = p.id;
    }
    for axis in 0..3 {
        let mut prev = 0u64;
        for p in &flat {
            let bits = p.pos[axis].to_bits();
            raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
            prev = bits;
        }
    }
    macro_rules! c_f32 {
        ($get:expr) => {{
            let mut prev = 0u32;
            for p in &flat {
                let bits = ($get)(*p).to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }
    macro_rules! c_i32 {
        ($get:expr) => {{
            let mut prev = 0u32;
            for p in &flat {
                let bits = ($get)(*p) as u32;
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }
    c_f32!(|p: &MobPoseRecord| p.yaw);
    c_f32!(|p: &MobPoseRecord| p.body_yaw);
    c_f32!(|p: &MobPoseRecord| p.head_yaw);
    c_f32!(|p: &MobPoseRecord| p.head_pitch);
    c_f32!(|p: &MobPoseRecord| p.limb_position);
    c_f32!(|p: &MobPoseRecord| p.limb_speed);
    c_f32!(|p: &MobPoseRecord| p.attack_anim);
    c_f32!(|p: &MobPoseRecord| p.swell);
    c_f32!(|p: &MobPoseRecord| p.health);
    c_i32!(|p: &MobPoseRecord| p.hurt_time);
    c_i32!(|p: &MobPoseRecord| p.death_time);
    c_i32!(|p: &MobPoseRecord| p.size);
    for p in &flat {
        let mut flags = 0u8;
        if p.alive {
            flags |= 1;
        }
        if p.sheared {
            flags |= 2;
        }
        raw.push(flags);
    }
    for p in &flat {
        raw.push(p.color);
    }
    raw
}

fn decode_client_mobs_soa_raw(raw: &[u8]) -> Option<Vec<Vec<MobPoseRecord>>> {
    let mut pos = 0usize;
    let read_u32 = |buf: &[u8], idx: &mut usize| -> Option<u32> {
        let slice = buf.get(*idx..*idx + 4)?;
        *idx += 4;
        Some(u32::from_le_bytes(slice.try_into().ok()?))
    };
    let read_u64 = |buf: &[u8], idx: &mut usize| -> Option<u64> {
        let slice = buf.get(*idx..*idx + 8)?;
        *idx += 8;
        Some(u64::from_le_bytes(slice.try_into().ok()?))
    };
    let frame_count = read_u32(raw, &mut pos)? as usize;
    let total = read_u32(raw, &mut pos)? as usize;
    let mut lens = Vec::with_capacity(frame_count);
    for _ in 0..frame_count {
        lens.push(read_u32(raw, &mut pos)? as usize);
    }
    let mut ids = Vec::with_capacity(total);
    let mut prev_id = 0u32;
    for _ in 0..total {
        prev_id = prev_id.wrapping_add(read_u32(raw, &mut pos)?);
        ids.push(prev_id);
    }
    let mut read_f64_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f64>> {
        let mut col = Vec::with_capacity(total);
        let mut prev = 0u64;
        for _ in 0..total {
            prev ^= read_u64(buf, idx)?;
            col.push(f64::from_bits(prev));
        }
        Some(col)
    };
    let mut read_f32_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f32>> {
        let mut col = Vec::with_capacity(total);
        let mut prev = 0u32;
        for _ in 0..total {
            prev ^= read_u32(buf, idx)?;
            col.push(f32::from_bits(prev));
        }
        Some(col)
    };
    let mut read_i32_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<i32>> {
        let mut col = Vec::with_capacity(total);
        let mut prev = 0u32;
        for _ in 0..total {
            prev ^= read_u32(buf, idx)?;
            col.push(prev as i32);
        }
        Some(col)
    };
    let px = read_f64_col(raw, &mut pos)?;
    let py = read_f64_col(raw, &mut pos)?;
    let pz = read_f64_col(raw, &mut pos)?;
    let yaw = read_f32_col(raw, &mut pos)?;
    let byaw = read_f32_col(raw, &mut pos)?;
    let hyaw = read_f32_col(raw, &mut pos)?;
    let hpitch = read_f32_col(raw, &mut pos)?;
    let lpos = read_f32_col(raw, &mut pos)?;
    let lspd = read_f32_col(raw, &mut pos)?;
    let atk = read_f32_col(raw, &mut pos)?;
    let sw = read_f32_col(raw, &mut pos)?;
    let hp = read_f32_col(raw, &mut pos)?;
    let ht = read_i32_col(raw, &mut pos)?;
    let dt = read_i32_col(raw, &mut pos)?;
    let sz = read_i32_col(raw, &mut pos)?;
    let flags = raw.get(pos..pos + total)?;
    pos += total;
    let colors = raw.get(pos..pos + total)?;
    let mut out = Vec::with_capacity(frame_count);
    let mut cursor = 0usize;
    for len in lens {
        let mut frame = Vec::with_capacity(len);
        for _ in 0..len {
            let i = cursor;
            cursor += 1;
            let f = flags[i];
            frame.push(MobPoseRecord {
                id: ids[i],
                pos: [px[i], py[i], pz[i]],
                yaw: yaw[i],
                body_yaw: byaw[i],
                head_yaw: hyaw[i],
                head_pitch: hpitch[i],
                limb_position: lpos[i],
                limb_speed: lspd[i],
                attack_anim: atk[i],
                swell: sw[i],
                health: hp[i],
                alive: f & 1 != 0,
                hurt_time: ht[i],
                death_time: dt[i],
                sheared: f & 2 != 0,
                color: colors[i],
                size: sz[i],
            });
        }
        out.push(frame);
    }
    Some(out)
}

pub fn rrtl_seal_client_segment(
    seg_id: u64,
    start_tick: i64,
    end_tick: i64,
    particle_frames: Vec<Vec<ParticleTickState>>,
    mob_frames: Vec<Vec<MobPoseRecord>>,
) {
    let p_raw = encode_particles_soa_raw(&particle_frames);
    let p_raw_len = p_raw.len();
    let p_lz4 = Compression::Lz4.encode(&p_raw).unwrap_or(p_raw);
    let m_raw = encode_client_mobs_soa_raw(&mob_frames);
    let m_raw_len = m_raw.len();
    let m_lz4 = Compression::Lz4.encode(&m_raw).unwrap_or(m_raw);
    if let Ok(mut st) = rrtl_store().lock() {
        st.particle_segments.push_back(RrtlClientSegment {
            seg_id,
            start_tick,
            end_tick,
            blob: RrtlBlob::RamLz4 {
                data: p_lz4,
                raw_len: p_raw_len,
            },
        });
        st.client_mob_segments.push_back(RrtlClientSegment {
            seg_id,
            start_tick,
            end_tick,
            blob: RrtlBlob::RamLz4 {
                data: m_lz4,
                raw_len: m_raw_len,
            },
        });
        st.maybe_spill_client();
    }
}

pub fn rrtl_load_particle_frame(seg_id: u64, offset: usize) -> Vec<ParticleTickState> {
    let Ok(mut st) = rrtl_store().lock() else {
        return Vec::new();
    };
    if let Some(pos) = st.particle_lru.iter().position(|(id, _)| *id == seg_id) {
        let entry = st.particle_lru.remove(pos).unwrap();
        let res = entry.1.get(offset).cloned().unwrap_or_default();
        st.particle_lru.push_back(entry);
        return res;
    }
    let blob = match st.particle_segments.iter().find(|s| s.seg_id == seg_id) {
        Some(seg) => seg.blob.clone(),
        None => return Vec::new(),
    };
    let Some(raw) = st.decode_blob_raw(&blob) else {
        return Vec::new();
    };
    let Some(decoded) = decode_particles_soa_raw(&raw) else {
        return Vec::new();
    };
    let res = decoded.get(offset).cloned().unwrap_or_default();
    if st.particle_lru.len() >= PARTICLE_LRU_CAP {
        st.particle_lru.pop_front();
    }
    st.particle_lru.push_back((seg_id, decoded));
    res
}

pub fn rrtl_load_client_mobs_frame(seg_id: u64, offset: usize) -> Vec<MobPoseRecord> {
    let Ok(mut st) = rrtl_store().lock() else {
        return Vec::new();
    };
    if let Some(pos) = st.client_mob_lru.iter().position(|(id, _)| *id == seg_id) {
        let entry = st.client_mob_lru.remove(pos).unwrap();
        let res = entry.1.get(offset).cloned().unwrap_or_default();
        st.client_mob_lru.push_back(entry);
        return res;
    }
    let blob = match st.client_mob_segments.iter().find(|s| s.seg_id == seg_id) {
        Some(seg) => seg.blob.clone(),
        None => return Vec::new(),
    };
    let Some(raw) = st.decode_blob_raw(&blob) else {
        return Vec::new();
    };
    let Some(decoded) = decode_client_mobs_soa_raw(&raw) else {
        return Vec::new();
    };
    let res = decoded.get(offset).cloned().unwrap_or_default();
    if st.client_mob_lru.len() >= PARTICLE_LRU_CAP {
        st.client_mob_lru.pop_front();
    }
    st.client_mob_lru.push_back((seg_id, decoded));
    res
}

pub fn rrtl_truncate_client_after(max_tick: i64) {
    if let Ok(mut st) = rrtl_store().lock() {
        st.particle_segments.retain(|s| s.start_tick <= max_tick);
        st.particle_lru.clear();
        st.client_mob_segments.retain(|s| s.start_tick <= max_tick);
        st.client_mob_lru.clear();
        st.recompute_client_stats();
    }
}

pub fn rrtl_clear_client() {
    if let Ok(mut st) = rrtl_store().lock() {
        st.particle_segments.clear();
        st.particle_lru.clear();
        st.client_mob_segments.clear();
        st.client_mob_lru.clear();
        st.recompute_client_stats();
    }
}

#[derive(Clone, Copy)]
pub struct MobCompactPatch {
    pub id: u32,
    pub position: Vec3,
    pub previous: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub previous_yaw: f32,
    pub body_yaw: f32,
    pub previous_body_yaw: f32,
    pub head_yaw: f32,
    pub previous_head_yaw: f32,
    pub head_pitch: f32,
    pub previous_head_pitch: f32,
    pub limb_position: f32,
    pub limb_speed: f32,
    pub previous_limb_speed: f32,
    pub attack_anim: f32,
    pub health: f32,
    pub hurt_time: i32,
    pub invulnerable: i32,
    pub last_hurt: f32,
    pub death_time: i32,
    pub age: u32,
    pub swell: i32,
    pub previous_swell: i32,
    pub ambient_timer: i32,
    pub rng_state: u64,
    pub rng_gaussian: Option<f64>,
    pub anger: i32,
    pub anger_end: i64,
    pub counter: i32,
    pub counter2: i32,
    pub anim_ticks: i32,
    pub egg_time: i32,
    pub flag: bool,
    pub flag2: bool,
    pub sheared: bool,
    pub color: u8,
    pub size: i32,
    pub mount: Option<u32>,
    pub rider: Option<u32>,
    pub leader: Option<u32>,
    pub aggressive: bool,
    pub vector: [f64; 3],
    pub ints: [i32; 6],
}

impl MobCompactPatch {
    pub fn from_mob(m: &super::super::Mob) -> Self {
        Self {
            id: m.id,
            position: m.position,
            previous: m.previous,
            velocity: m.velocity,
            yaw: m.yaw,
            previous_yaw: m.previous_yaw,
            body_yaw: m.body_yaw,
            previous_body_yaw: m.previous_body_yaw,
            head_yaw: m.head_yaw,
            previous_head_yaw: m.previous_head_yaw,
            head_pitch: m.head_pitch,
            previous_head_pitch: m.previous_head_pitch,
            limb_position: m.limb_position,
            limb_speed: m.limb_speed,
            previous_limb_speed: m.previous_limb_speed,
            attack_anim: m.anim.attack_anim,
            health: m.health,
            hurt_time: m.hurt_time,
            invulnerable: m.invulnerable,
            last_hurt: m.last_hurt,
            death_time: m.death_time,
            age: m.age,
            swell: m.swell,
            previous_swell: m.previous_swell,
            ambient_timer: m.ambient_timer,
            rng_state: m.random.state(),
            // 1.21.7: LegacyRandom's cached gaussian is not readable;
            // stored as None for disk compat (see restore above).
            rng_gaussian: None,
            anger: m.extra.anger,
            anger_end: m.extra.anger_end,
            counter: m.extra.counter,
            counter2: m.extra.counter2,
            anim_ticks: m.extra.anim_ticks,
            egg_time: m.extra.egg_time,
            flag: m.extra.flag,
            flag2: m.extra.flag2,
            sheared: m.extra.sheared,
            color: m.extra.color,
            size: m.extra.size,
            mount: m.extra.mount,
            rider: m.extra.rider,
            leader: m.extra.leader,
            aggressive: m.ai.aggressive,
            vector: m.extra.vector,
            ints: m.extra.ints,
        }
    }

    pub fn apply_to(&self, m: &mut super::super::Mob) {
        m.position = self.position;
        m.previous = self.previous;
        m.velocity = self.velocity;
        m.yaw = self.yaw;
        m.previous_yaw = self.previous_yaw;
        m.body_yaw = self.body_yaw;
        m.previous_body_yaw = self.previous_body_yaw;
        m.head_yaw = self.head_yaw;
        m.previous_head_yaw = self.previous_head_yaw;
        m.head_pitch = self.head_pitch;
        m.previous_head_pitch = self.previous_head_pitch;
        m.limb_position = self.limb_position;
        m.limb_speed = self.limb_speed;
        m.previous_limb_speed = self.previous_limb_speed;
        m.anim.attack_anim = self.attack_anim;
        m.anim.attack_anim_o = self.attack_anim;
        m.health = self.health;
        m.hurt_time = self.hurt_time;
        m.invulnerable = self.invulnerable;
        m.last_hurt = self.last_hurt;
        m.death_time = self.death_time;
        m.age = self.age;
        m.swell = self.swell;
        m.previous_swell = self.previous_swell;
        m.ambient_timer = self.ambient_timer;
        if self.rng_state != 0 || self.rng_gaussian.is_some() {
            // 1.21.7: LegacyRandom exposes no readable cached gaussian, so a
            // restored random reseeds from state only; the next gaussian draw
            // after restore differs by one cached value from the captured one.
            m.random = LegacyRandom::from_state(self.rng_state);
        }
        m.extra.anger = self.anger;
        m.extra.anger_end = self.anger_end;
        m.extra.counter = self.counter;
        m.extra.counter2 = self.counter2;
        m.extra.anim_ticks = self.anim_ticks;
        m.extra.egg_time = self.egg_time;
        m.extra.flag = self.flag;
        m.extra.flag2 = self.flag2;
        m.extra.sheared = self.sheared;
        m.extra.color = self.color;
        m.extra.size = self.size;
        m.extra.mount = self.mount;
        m.extra.rider = self.rider;
        m.extra.leader = self.leader;
        m.ai.aggressive = self.aggressive;
        m.extra.vector = self.vector;
        m.extra.ints = self.ints;
    }
}

pub fn encode_mob_patch_batches_rrtl(
    batches: &[(u16, u16, Vec<MobCompactPatch>)],
) -> RrtlBlob {
    let mut raw = Vec::new();
    let total: usize = batches.iter().map(|(_, _, v)| v.len()).sum();
    raw.extend_from_slice(&(batches.len() as u32).to_le_bytes());
    raw.extend_from_slice(&(total as u32).to_le_bytes());
    for (tick_idx, dim_idx, list) in batches {
        raw.extend_from_slice(&tick_idx.to_le_bytes());
        raw.extend_from_slice(&dim_idx.to_le_bytes());
        raw.extend_from_slice(&(list.len() as u32).to_le_bytes());
    }
    let flat: Vec<&MobCompactPatch> = batches.iter().flat_map(|(_, _, v)| v.iter()).collect();
    let mut prev_u32 = 0u32;
    for p in &flat {
        raw.extend_from_slice(&p.id.wrapping_sub(prev_u32).to_le_bytes());
        prev_u32 = p.id;
    }
    macro_rules! col_f64 {
        ($get:expr) => {{
            let mut prev = 0u64;
            for p in &flat {
                let bits = ($get)(*p).to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }
    macro_rules! col_f32 {
        ($get:expr) => {{
            let mut prev = 0u32;
            for p in &flat {
                let bits = ($get)(*p).to_bits();
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }
    macro_rules! col_i32 {
        ($get:expr) => {{
            let mut prev = 0u32;
            for p in &flat {
                let bits = ($get)(*p) as u32;
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }
    macro_rules! col_u64 {
        ($get:expr) => {{
            let mut prev = 0u64;
            for p in &flat {
                let bits = ($get)(*p);
                raw.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }};
    }

    col_f64!(|p: &MobCompactPatch| p.position.x);
    col_f64!(|p: &MobCompactPatch| p.position.y);
    col_f64!(|p: &MobCompactPatch| p.position.z);
    col_f64!(|p: &MobCompactPatch| p.previous.x);
    col_f64!(|p: &MobCompactPatch| p.previous.y);
    col_f64!(|p: &MobCompactPatch| p.previous.z);
    col_f64!(|p: &MobCompactPatch| p.velocity.x);
    col_f64!(|p: &MobCompactPatch| p.velocity.y);
    col_f64!(|p: &MobCompactPatch| p.velocity.z);
    col_f64!(|p: &MobCompactPatch| p.vector[0]);
    col_f64!(|p: &MobCompactPatch| p.vector[1]);
    col_f64!(|p: &MobCompactPatch| p.vector[2]);

    col_f32!(|p: &MobCompactPatch| p.yaw);
    col_f32!(|p: &MobCompactPatch| p.previous_yaw);
    col_f32!(|p: &MobCompactPatch| p.body_yaw);
    col_f32!(|p: &MobCompactPatch| p.previous_body_yaw);
    col_f32!(|p: &MobCompactPatch| p.head_yaw);
    col_f32!(|p: &MobCompactPatch| p.previous_head_yaw);
    col_f32!(|p: &MobCompactPatch| p.head_pitch);
    col_f32!(|p: &MobCompactPatch| p.previous_head_pitch);
    col_f32!(|p: &MobCompactPatch| p.limb_position);
    col_f32!(|p: &MobCompactPatch| p.limb_speed);
    col_f32!(|p: &MobCompactPatch| p.previous_limb_speed);
    col_f32!(|p: &MobCompactPatch| p.attack_anim);
    col_f32!(|p: &MobCompactPatch| p.health);
    col_f32!(|p: &MobCompactPatch| p.last_hurt);

    col_i32!(|p: &MobCompactPatch| p.hurt_time);
    col_i32!(|p: &MobCompactPatch| p.invulnerable);
    col_i32!(|p: &MobCompactPatch| p.death_time);
    col_i32!(|p: &MobCompactPatch| p.age as i32);
    col_i32!(|p: &MobCompactPatch| p.swell);
    col_i32!(|p: &MobCompactPatch| p.previous_swell);
    col_i32!(|p: &MobCompactPatch| p.ambient_timer);
    col_i32!(|p: &MobCompactPatch| p.anger);
    col_i32!(|p: &MobCompactPatch| p.counter);
    col_i32!(|p: &MobCompactPatch| p.counter2);
    col_i32!(|p: &MobCompactPatch| p.anim_ticks);
    col_i32!(|p: &MobCompactPatch| p.egg_time);
    col_i32!(|p: &MobCompactPatch| p.size);
    for idx in 0..6 {
        col_i32!(|p: &MobCompactPatch| p.ints[idx]);
    }
    col_i32!(|p: &MobCompactPatch| p.mount.map_or(-1, |v| v as i32));
    col_i32!(|p: &MobCompactPatch| p.rider.map_or(-1, |v| v as i32));
    col_i32!(|p: &MobCompactPatch| p.leader.map_or(-1, |v| v as i32));

    col_u64!(|p: &MobCompactPatch| p.rng_state);
    col_u64!(|p: &MobCompactPatch| p.anger_end as u64);
    col_u64!(|p: &MobCompactPatch| p.rng_gaussian.map_or(0, f64::to_bits));

    for p in &flat {
        let mut flags = 0u8;
        if p.flag {
            flags |= 1;
        }
        if p.flag2 {
            flags |= 2;
        }
        if p.sheared {
            flags |= 4;
        }
        if p.aggressive {
            flags |= 8;
        }
        if p.rng_gaussian.is_some() {
            flags |= 16;
        }
        raw.push(flags);
    }
    for p in &flat {
        raw.push(p.color);
    }

    let raw_len = raw.len();
    let data = Compression::Lz4.encode(&raw).unwrap_or(raw);
    RrtlBlob::RamLz4 { data, raw_len }
}

pub fn decode_mob_patch_batches_rrtl(
    blob: &RrtlBlob,
) -> Option<Vec<(u16, u16, Vec<MobCompactPatch>)>> {
    let raw = rrtl_decode_blob_raw(blob)?;
    let mut pos = 0usize;
    let read_u16 = |buf: &[u8], idx: &mut usize| -> Option<u16> {
        let s = buf.get(*idx..*idx + 2)?;
        *idx += 2;
        Some(u16::from_le_bytes(s.try_into().ok()?))
    };
    let read_u32 = |buf: &[u8], idx: &mut usize| -> Option<u32> {
        let s = buf.get(*idx..*idx + 4)?;
        *idx += 4;
        Some(u32::from_le_bytes(s.try_into().ok()?))
    };
    let read_u64 = |buf: &[u8], idx: &mut usize| -> Option<u64> {
        let s = buf.get(*idx..*idx + 8)?;
        *idx += 8;
        Some(u64::from_le_bytes(s.try_into().ok()?))
    };

    let batch_count = read_u32(&raw, &mut pos)? as usize;
    let total = read_u32(&raw, &mut pos)? as usize;
    let mut headers = Vec::with_capacity(batch_count);
    for _ in 0..batch_count {
        let t = read_u16(&raw, &mut pos)?;
        let d = read_u16(&raw, &mut pos)?;
        let n = read_u32(&raw, &mut pos)? as usize;
        headers.push((t, d, n));
    }

    let mut ids = Vec::with_capacity(total);
    let mut prev_id = 0u32;
    for _ in 0..total {
        prev_id = prev_id.wrapping_add(read_u32(&raw, &mut pos)?);
        ids.push(prev_id);
    }

    let mut read_f64_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f64>> {
        let mut out = Vec::with_capacity(total);
        let mut prev = 0u64;
        for _ in 0..total {
            prev ^= read_u64(buf, idx)?;
            out.push(f64::from_bits(prev));
        }
        Some(out)
    };
    let mut read_f32_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<f32>> {
        let mut out = Vec::with_capacity(total);
        let mut prev = 0u32;
        for _ in 0..total {
            prev ^= read_u32(buf, idx)?;
            out.push(f32::from_bits(prev));
        }
        Some(out)
    };
    let mut read_i32_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<i32>> {
        let mut out = Vec::with_capacity(total);
        let mut prev = 0u32;
        for _ in 0..total {
            prev ^= read_u32(buf, idx)?;
            out.push(prev as i32);
        }
        Some(out)
    };
    let mut read_u64_col = |buf: &[u8], idx: &mut usize| -> Option<Vec<u64>> {
        let mut out = Vec::with_capacity(total);
        let mut prev = 0u64;
        for _ in 0..total {
            prev ^= read_u64(buf, idx)?;
            out.push(prev);
        }
        Some(out)
    };

    let px = read_f64_col(&raw, &mut pos)?;
    let py = read_f64_col(&raw, &mut pos)?;
    let pz = read_f64_col(&raw, &mut pos)?;
    let prx = read_f64_col(&raw, &mut pos)?;
    let pry = read_f64_col(&raw, &mut pos)?;
    let prz = read_f64_col(&raw, &mut pos)?;
    let vx = read_f64_col(&raw, &mut pos)?;
    let vy = read_f64_col(&raw, &mut pos)?;
    let vz = read_f64_col(&raw, &mut pos)?;
    let vec0 = read_f64_col(&raw, &mut pos)?;
    let vec1 = read_f64_col(&raw, &mut pos)?;
    let vec2 = read_f64_col(&raw, &mut pos)?;

    let yaw = read_f32_col(&raw, &mut pos)?;
    let pyaw = read_f32_col(&raw, &mut pos)?;
    let byaw = read_f32_col(&raw, &mut pos)?;
    let pbyaw = read_f32_col(&raw, &mut pos)?;
    let hyaw = read_f32_col(&raw, &mut pos)?;
    let phyaw = read_f32_col(&raw, &mut pos)?;
    let hpitch = read_f32_col(&raw, &mut pos)?;
    let phpitch = read_f32_col(&raw, &mut pos)?;
    let limb_pos = read_f32_col(&raw, &mut pos)?;
    let limb_spd = read_f32_col(&raw, &mut pos)?;
    let plimb_spd = read_f32_col(&raw, &mut pos)?;
    let attack = read_f32_col(&raw, &mut pos)?;
    let health = read_f32_col(&raw, &mut pos)?;
    let last_hurt = read_f32_col(&raw, &mut pos)?;

    let hurt_time = read_i32_col(&raw, &mut pos)?;
    let invuln = read_i32_col(&raw, &mut pos)?;
    let death_time = read_i32_col(&raw, &mut pos)?;
    let age = read_i32_col(&raw, &mut pos)?;
    let swell = read_i32_col(&raw, &mut pos)?;
    let pswell = read_i32_col(&raw, &mut pos)?;
    let amb = read_i32_col(&raw, &mut pos)?;
    let anger = read_i32_col(&raw, &mut pos)?;
    let counter = read_i32_col(&raw, &mut pos)?;
    let counter2 = read_i32_col(&raw, &mut pos)?;
    let anim_ticks = read_i32_col(&raw, &mut pos)?;
    let egg_time = read_i32_col(&raw, &mut pos)?;
    let size = read_i32_col(&raw, &mut pos)?;
    let i0 = read_i32_col(&raw, &mut pos)?;
    let i1 = read_i32_col(&raw, &mut pos)?;
    let i2 = read_i32_col(&raw, &mut pos)?;
    let i3 = read_i32_col(&raw, &mut pos)?;
    let i4 = read_i32_col(&raw, &mut pos)?;
    let i5 = read_i32_col(&raw, &mut pos)?;
    let mount = read_i32_col(&raw, &mut pos)?;
    let rider = read_i32_col(&raw, &mut pos)?;
    let leader = read_i32_col(&raw, &mut pos)?;

    let rng_state = read_u64_col(&raw, &mut pos)?;
    let anger_end = read_u64_col(&raw, &mut pos)?;
    let rng_g_bits = read_u64_col(&raw, &mut pos)?;

    let flags = raw.get(pos..pos + total)?;
    pos += total;
    let colors = raw.get(pos..pos + total)?;

    let mut out = Vec::with_capacity(batch_count);
    let mut cursor = 0usize;
    for (tick_idx, dim_idx, count) in headers {
        let mut list = Vec::with_capacity(count);
        for _ in 0..count {
            let i = cursor;
            cursor += 1;
            let f = flags[i];
            list.push(MobCompactPatch {
                id: ids[i],
                position: Vec3::new(px[i], py[i], pz[i]),
                previous: Vec3::new(prx[i], pry[i], prz[i]),
                velocity: Vec3::new(vx[i], vy[i], vz[i]),
                yaw: yaw[i],
                previous_yaw: pyaw[i],
                body_yaw: byaw[i],
                previous_body_yaw: pbyaw[i],
                head_yaw: hyaw[i],
                previous_head_yaw: phyaw[i],
                head_pitch: hpitch[i],
                previous_head_pitch: phpitch[i],
                limb_position: limb_pos[i],
                limb_speed: limb_spd[i],
                previous_limb_speed: plimb_spd[i],
                attack_anim: attack[i],
                health: health[i],
                hurt_time: hurt_time[i],
                invulnerable: invuln[i],
                last_hurt: last_hurt[i],
                death_time: death_time[i],
                age: age[i] as u32,
                swell: swell[i],
                previous_swell: pswell[i],
                ambient_timer: amb[i],
                rng_state: rng_state[i],
                rng_gaussian: (f & 16 != 0).then(|| f64::from_bits(rng_g_bits[i])),
                anger: anger[i],
                anger_end: anger_end[i] as i64,
                counter: counter[i],
                counter2: counter2[i],
                anim_ticks: anim_ticks[i],
                egg_time: egg_time[i],
                flag: f & 1 != 0,
                flag2: f & 2 != 0,
                sheared: f & 4 != 0,
                color: colors[i],
                size: size[i],
                mount: (mount[i] >= 0).then_some(mount[i] as u32),
                rider: (rider[i] >= 0).then_some(rider[i] as u32),
                leader: (leader[i] >= 0).then_some(leader[i] as u32),
                aggressive: f & 8 != 0,
                vector: [vec0[i], vec1[i], vec2[i]],
                ints: [i0[i], i1[i], i2[i], i3[i], i4[i], i5[i]],
            });
        }
        out.push((tick_idx, dim_idx, list));
    }
    Some(out)
}

pub fn rrtl_encode_tag_bytes(tag: &Tag) -> Option<Vec<u8>> {
    nbt::write_network(tag, NbtLimits::saved()).ok()
}

pub fn rrtl_decode_tag_bytes(bytes: &[u8]) -> Option<Tag> {
    nbt::read_network(bytes, NbtLimits::saved())
        .ok()
        .map(|(t, _)| t)
}


const MAX_AUDIO_CACHE_ENTRIES: usize = 128;
const MAX_AUDIO_CACHE_BYTES: usize = 32 * 1024 * 1024;

struct ReverseAudioCache {
    map: FxHashMap<String, (Arc<Vec<f32>>, u32)>,
    order: VecDeque<String>,
    in_flight: Vec<String>,
    total_bytes: usize,
}

impl Default for ReverseAudioCache {
    fn default() -> Self {
        Self {
            map: FxHashMap::default(),
            order: VecDeque::new(),
            in_flight: Vec::new(),
            total_bytes: 0,
        }
    }
}

struct DecodeAudioJob {
    key: String,
    bytes: Vec<u8>,
}

static AUDIO_CACHE: OnceLock<Mutex<ReverseAudioCache>> = OnceLock::new();
static AUDIO_TX: OnceLock<mpsc::Sender<DecodeAudioJob>> = OnceLock::new();

fn audio_cache() -> &'static Mutex<ReverseAudioCache> {
    AUDIO_CACHE.get_or_init(|| Mutex::new(ReverseAudioCache::default()))
}

fn decode_ogg_bytes(bytes: Vec<u8>) -> Option<(Vec<f32>, u32)> {
    use symphonia::core::{
        audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream,
        meta::MetadataOptions, probe::Hint,
    };
    let cursor = Cursor::new(bytes);
    let stream = MediaSourceStream::new(Box::new(cursor), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()?;
    let mut format = probed.format;
    let track = format.default_track()?;
    let id = track.id;
    let rate = track.codec_params.sample_rate?;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .ok()?;
    let mut mono_samples = Vec::new();
    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != id {
            continue;
        }
        let Ok(buffer) = decoder.decode(&packet) else {
            continue;
        };
        let spec = *buffer.spec();
        let frame_channels = spec.channels.count().max(1);
        let mut decoded = SampleBuffer::<f32>::new(buffer.capacity() as u64, spec);
        decoded.copy_interleaved_ref(buffer);
        let raw_samples = decoded.samples();
        if frame_channels == 1 {
            mono_samples.extend_from_slice(raw_samples);
        } else {
            for frame in raw_samples.chunks(frame_channels) {
                let sum: f32 = frame.iter().sum();
                mono_samples.push(sum / frame_channels as f32);
            }
        }
    }
    if mono_samples.is_empty() {
        None
    } else {
        mono_samples.reverse();
        Some((mono_samples, rate))
    }
}

fn audio_worker_tx() -> &'static mpsc::Sender<DecodeAudioJob> {
    AUDIO_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<DecodeAudioJob>();
        let _ = std::thread::Builder::new()
            .name("rreturn-reverse-audio".to_owned())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    let decoded = decode_ogg_bytes(job.bytes);
                    if let Ok(mut cache) = audio_cache().lock() {
                        cache.in_flight.retain(|k| k != &job.key);
                        if let Some((samples, rate)) = decoded {
                            let new_bytes = samples.len().saturating_mul(4);
                            if let Some((old_samples, _)) = cache.map.remove(&job.key) {
                                cache.total_bytes = cache
                                    .total_bytes
                                    .saturating_sub(old_samples.len().saturating_mul(4));
                            } else {
                                cache.order.push_back(job.key.clone());
                            }
                            cache.total_bytes = cache.total_bytes.saturating_add(new_bytes);
                            cache.map.insert(job.key, (Arc::new(samples), rate));
                            while cache.order.len() > MAX_AUDIO_CACHE_ENTRIES
                                || cache.total_bytes > MAX_AUDIO_CACHE_BYTES
                            {
                                if let Some(oldest) = cache.order.pop_front() {
                                    if let Some((evicted, _)) = cache.map.remove(&oldest) {
                                        cache.total_bytes = cache
                                            .total_bytes
                                            .saturating_sub(evicted.len().saturating_mul(4));
                                    }
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                }
            });
        tx
    })
}

pub fn prewarm_reverse_sound(game: &Game<'_>, identifier: &str) {
    let mut rng = LegacyRandom::new(42);
    let norm = if identifier.contains(':') {
        identifier.to_owned()
    } else {
        format!("minecraft:{identifier}")
    };
    if norm.starts_with("minecraft:music.") || norm.starts_with("minecraft:music_disc.") {
        return;
    }
    let Some(sound_def) = game.audio.engine.registry.sound(&norm, &mut rng) else {
        return;
    };
    let (namespace, sound_path) = sound_def.path();
    let cache_key = format!("{namespace}:{sound_path}");
    let needs_decode = audio_cache()
        .lock()
        .map(|mut c| {
            if c.map.contains_key(&cache_key) || c.in_flight.contains(&cache_key) {
                false
            } else {
                c.in_flight.push(cache_key.clone());
                true
            }
        })
        .unwrap_or(false);
    if !needs_decode {
        return;
    }
    let asset_path = format!("assets/{namespace}/{sound_path}");
    // 1.21.7 has no pack source reader: read the asset straight off disk
    // from the resource root the audio engine itself resolves against.
    if let Ok(bytes) = std::fs::read(game.options.resources.join(&asset_path)) {
        let _ = audio_worker_tx().send(DecodeAudioJob {
            key: cache_key,
            bytes,
        });
    } else if let Ok(mut c) = audio_cache().lock() {
        c.in_flight.retain(|k| k != &cache_key);
    }
}

pub fn play_scrub_sounds(
    game: &mut Game<'_>,
    sounds_to_play: Vec<(SoundRecord, bool)>,
    to_tick: i64,
    jog_accel: f64,
) {
    let mut rng = LegacyRandom::new(42);
    let speed_factor = (0.85 + (jog_accel - 1.0) * 0.04).clamp(0.75, 1.8) as f32;
    for (idx, (s, backwards)) in sounds_to_play.into_iter().take(4).enumerate() {
        let at = if s.relative { None } else { Some(s.position) };
        let norm = if s.identifier.contains(':') {
            s.identifier.clone()
        } else {
            format!("minecraft:{}", s.identifier)
        };
        if backwards {
            let mut played = false;
            if let Some(sound_def) = game.audio.engine.registry.sound(&norm, &mut rng) {
                let (namespace, sound_path) = sound_def.path();
                let cache_key = format!("{namespace}:{sound_path}");
                let cached = audio_cache()
                    .lock()
                    .ok()
                    .and_then(|c| c.map.get(&cache_key).cloned());
                if let Some((samples, rate)) = cached {
                    let scaled_rate = ((rate as f32) * speed_factor).clamp(8000.0, 96000.0) as u32;
                    let source_id = ((to_tick as u128) << 32) ^ (idx as u128) ^ 0x52524554;
                    if game
                        .audio
                        .push_voice("rreturn", source_id, &samples, scaled_rate, at)
                    {
                        played = true;
                    }
                } else {
                    prewarm_reverse_sound(game, &norm);
                }
            }
            if !played {
                // 1.21.7 has no SoundPlay builder or play_local_sound; play the
                // event directly. Relative (UI) sounds were recorded at the
                // listener's position, so s.position plays them at full volume.
                game.native_play_local_sound(
                    &norm,
                    s.position,
                    0.9,
                    (0.85 * speed_factor).clamp(0.5, 2.0),
                    0,
                );
            }
        } else {
            // 1.21.7: no SoundPlay builder; play the event directly (see above).
            game.native_play_local_sound(
                &norm,
                s.position,
                0.9,
                speed_factor.clamp(0.5, 2.0),
                0,
            );
        }
    }
}

pub fn clear_reverse_audio_cache() {
    if let Ok(mut c) = audio_cache().lock() {
        c.map.clear();
        c.order.clear();
        c.in_flight.clear();
        c.total_bytes = 0;
    }
}


pub const MAX_SCRUB_TICKS: usize = 24_000;
const SECTION_SWAP_THRESHOLD: usize = 256;

#[derive(Clone, Copy, Debug)]
pub struct BlockDeltaRecord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub old_state: u32,
    pub new_state: u32,
}

#[derive(Clone)]
pub struct SectionSwapDelta {
    pub cx: i32,
    pub cz: i32,
    pub s_idx: usize,
    pub old_section: Arc<Section>,
    pub new_section: Arc<Section>,
}

#[derive(Clone)]
pub struct BiomeDeltaRecord {
    pub cx: i32,
    pub cz: i32,
    pub s_idx: usize,
    pub old_section: Arc<Section>,
    pub new_section: Arc<Section>,
}

#[derive(Clone, Copy, Debug)]
pub struct BreakProgressRecord {
    pub breaker: i32,
    pub pos: [i32; 3],
    pub stage: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct ArmSwingRecord {
    pub swinging: bool,
    pub hand: u8,
    pub animation: f32,
    pub old_animation: f32,
    pub ticks: i32,
    pub duration: i32,
    pub height_main: f32,
    pub height_off: f32,
}

#[derive(Clone)]
pub enum MobPoseFrameRef {
    Inline(Vec<MobPoseRecord>),
    RrtlSealed { segment_id: u64, offset: usize },
}

#[derive(Clone, Copy, Debug)]
pub struct EntityPoseRecord {
    pub id: u32,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub extra_i32: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct HookVisualRecord {
    pub id: u32,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub nibble: i32,
    pub bobbing: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct SpawnerSpinRecord {
    pub pos: [i32; 3],
    pub spin: f64,
    pub o_spin: f64,
    pub client_delay: i32,
}

#[derive(Clone, Debug)]
pub struct SoundRecord {
    pub identifier: String,
    pub position: [f64; 3],
    pub relative: bool,
}

#[derive(Clone)]
pub enum ParticleFrameRef {
    Inline(Vec<ParticleTickState>),
    RrtlSealed { segment_id: u64, offset: usize },
}

#[derive(Clone)]
pub struct TickHistoryFrame {
    pub game_time: i64,
    pub dim: Dim,
    pub day_time: i64,
    pub weather: Weather,
    pub border: Arc<WorldBorder>,
    pub boss_overlay: BossOverlay,
    pub sculk_darkness: (f32, f32),
    pub flash: u32,
    pub be_anims: Arc<BlockEntityAnims>,
    pub spawner_spins: Vec<SpawnerSpinRecord>,
    pub moving_pistons: Vec<([i32; 3], MovingPistonState)>,
    pub player_pos: [f64; 3],
    pub player_yaw: f32,
    pub player_pitch: f32,
    pub player_selected: usize,
    pub player_inventory: Arc<Vec<Option<ItemStack>>>,
    pub player_armor: Arc<[Option<ItemStack>; 4]>,
    pub player_offhand: Arc<Option<ItemStack>>,
    pub player_using: Option<(usize, u32)>,
    pub player_use_duration: i32,
    pub player_health: f32,
    pub player_absorption: f32,
    pub player_food: i32,
    pub player_fire_ticks: i32,
    pub player_air: i32,
    pub player_ticks_frozen: i32,
    pub player_sneaking: bool,
    pub player_fall_flying: bool,
    pub mobs: MobPoseFrameRef,
    pub items: Vec<EntityPoseRecord>,
    pub orbs: Vec<EntityPoseRecord>,
    pub tnts: Vec<EntityPoseRecord>,
    pub falling: Vec<EntityPoseRecord>,
    pub boats: Vec<EntityPoseRecord>,
    pub carts: Vec<EntityPoseRecord>,
    pub projectiles: Vec<EntityPoseRecord>,
    pub tridents: Vec<EntityPoseRecord>,
    pub rockets: Vec<EntityPoseRecord>,
    pub crystals: Vec<EntityPoseRecord>,
    pub paintings: Arc<Vec<Painting>>,
    pub item_frames: Arc<Vec<ItemFrame>>,
    pub armor_stands: Arc<Vec<ArmorStand>>,
    pub cushions: Arc<Vec<Cushion>>,
    pub others: Arc<Vec<OtherEntity>>,
    pub dragon: Option<DragonSnapshot>,
    pub breath_clouds: Arc<Vec<BreathSnapshot>>,
    pub fangs: Arc<Vec<super::super::fangs::Fangs>>,
    pub thrown_potions: Vec<(u32, [f64; 3], [f64; 3], u32)>,
    pub hook: Option<HookVisualRecord>,
    pub block_deltas: Vec<BlockDeltaRecord>,
    pub section_swaps: Vec<SectionSwapDelta>,
    pub biome_deltas: Vec<BiomeDeltaRecord>,
    pub break_progress: Vec<BreakProgressRecord>,
    pub arm_swing: ArmSwingRecord,
    pub particles: ParticleFrameRef,
    pub elder_guardians: Vec<i32>,
    pub sounds: Vec<SoundRecord>,
    pub fov_modifier: f32,
    pub avatar_walk_dist: f32,
    pub avatar_bob: f32,
    pub player_sprinting: bool,
    pub player_hurt_time: i32,
    pub player_hurt_dir: f32,
}

#[derive(Default)]
pub struct PreviewEntityPool {
    pub mobs: FxHashMap<u32, Mob>,
    pub dropped: FxHashMap<u32, ItemEntity>,
    pub orbs: FxHashMap<u32, ExperienceOrb>,
    pub tnts: FxHashMap<u32, PrimedTnt>,
    pub falling: FxHashMap<u32, FallingBlock>,
    pub boats: FxHashMap<u32, Boat>,
    pub carts: FxHashMap<u32, Minecart>,
    pub projectiles: FxHashMap<u32, horizon_client::projectiles::Projectile>,
    pub crystals: FxHashMap<u32, Crystal>,
    pub tridents: FxHashMap<u32, TridentSnapshot>,
    pub rockets: FxHashMap<u32, RocketSnapshot>,
    pub thrown_potions: ThrownPotionsSnapshot,
}

impl PreviewEntityPool {
    pub fn clear(&mut self) {
        self.mobs.clear();
        self.dropped.clear();
        self.orbs.clear();
        self.tnts.clear();
        self.falling.clear();
        self.boats.clear();
        self.carts.clear();
        self.projectiles.clear();
        self.crystals.clear();
        self.tridents.clear();
        self.rockets.clear();
        self.thrown_potions.clear();
    }

    pub fn observe(&mut self, game: &Game<'_>) {
        for m in game.mobs.iter() {
            if !m.removed {
                self.mobs.entry(m.id).or_insert_with(|| m.clone());
            }
        }
        for d in game.dropped.iter() {
            self.dropped.entry(d.id).or_insert_with(|| d.clone());
        }
        for o in game.orbs.iter() {
            self.orbs.entry(o.id).or_insert_with(|| o.clone());
        }
        for t in game.tnts.iter() {
            self.tnts.entry(t.id).or_insert_with(|| t.clone());
        }
        for f in game.falling.iter() {
            self.falling.entry(f.id).or_insert_with(|| f.clone());
        }
        for b in game.boats.iter() {
            self.boats.entry(b.id).or_insert_with(|| b.clone());
        }
        for c in game.carts.iter() {
            self.carts.entry(c.id).or_insert_with(|| c.clone());
        }
        for p in game.creatures.projectiles.iter() {
            self.projectiles.entry(p.id).or_insert_with(|| p.clone());
        }
        for c in game.crystals.iter() {
            self.crystals.entry(c.id).or_insert_with(|| c.clone());
        }
        let registry = game.pack.assets.registry;
        for t in game.tridents.iter() {
            self.tridents.entry(t.id).or_insert_with(|| {
                let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
                let raw = game.persist.raw.get(&t.id);
                TridentSnapshot {
                    join: t.join,
                    id: t.id,
                    nbt: t.to_nbt(uuid, registry, raw),
                    previous: t.previous,
                    in_ground_time: t.in_ground_time,
                    no_physics: t.no_physics,
                    owner: t.owner,
                    guest: t.guest,
                }
            });
        }
        for r in game.rockets.iter() {
            self.rockets.entry(r.id).or_insert_with(|| {
                let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
                let raw = game.persist.raw.get(&r.id);
                RocketSnapshot {
                    id: r.id,
                    nbt: r.to_nbt(uuid, None, raw),
                    attached: r.attached,
                    guest: r.guest,
                    owner: r.owner,
                    attached_to: r.attached_to,
                }
            });
        }
        let current_potions = game.potions.rreturn_capture_thrown();
        if !current_potions.is_empty() {
            self.thrown_potions.merge_from(&current_potions);
        }
    }
}

pub struct ScrubHistoryRing {
    pub frames: VecDeque<TickHistoryFrame>,
    pub last_world_revision: u64,
    pub last_dim: Option<Dim>,
    pub reference_chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
    pub dim_snapshots: HashMap<Dim, FxHashMap<(i32, i32), Arc<Chunk>>>,
    pub entity_pool: PreviewEntityPool,
    pub particle_templates: Vec<Particle>,
    pub prev_particle_positions:
        Vec<(u32, u32, horizon_client::particles::ParticleType, i32, [u64; 3])>,
    pub next_particle_id: u32,
    pub next_client_seg_id: u64,
    pub unsealed_inline_frames: usize,
    pub checkpoint_markers: Vec<i64>,
    pub dim_markers: Vec<(i64, Dim)>,
    pub damage_markers: Vec<i64>,
    last_border_tag: Option<Tag>,
    last_border: Option<Arc<WorldBorder>>,
    last_inventory: Option<Arc<Vec<Option<ItemStack>>>>,
    last_armor: Option<Arc<[Option<ItemStack>; 4]>>,
    last_offhand: Option<Arc<Option<ItemStack>>>,
    last_stands_stamp: Option<horizon_client::join_seq::ListStamp>,
    last_armor_stands: Arc<Vec<ArmorStand>>,
    last_others: Arc<Vec<OtherEntity>>,
    last_breath: Arc<Vec<BreathSnapshot>>,
    last_fangs: Arc<Vec<super::super::fangs::Fangs>>,
}

pub fn extract_chunk_deltas(
    old_chunks: &FxHashMap<(i32, i32), Arc<Chunk>>,
    new_chunks: &FxHashMap<(i32, i32), Arc<Chunk>>,
) -> (
    Vec<BlockDeltaRecord>,
    Vec<SectionSwapDelta>,
    Vec<BiomeDeltaRecord>,
) {
    let mut deltas = Vec::new();
    let mut swaps = Vec::new();
    let mut biome_deltas = Vec::new();
    for (&(cx, cz), live_chunk) in new_chunks.iter() {
        let Some(old_chunk) = old_chunks.get(&(cx, cz)) else {
            continue;
        };
        if Arc::ptr_eq(live_chunk, old_chunk) {
            continue;
        }
        let min_y = live_chunk.min_y();
        for (s_idx, live_sec) in live_chunk.sections.iter().enumerate() {
            let Some(old_sec) = old_chunk.sections.get(s_idx) else {
                continue;
            };
            if Arc::ptr_eq(live_sec, old_sec) {
                continue;
            }
            if old_sec.biomes != live_sec.biomes {
                biome_deltas.push(BiomeDeltaRecord {
                    cx,
                    cz,
                    s_idx,
                    old_section: Arc::clone(old_sec),
                    new_section: Arc::clone(live_sec),
                });
            }
            if let (Some(u1), Some(u2)) = (old_sec.blocks.uniform(), live_sec.blocks.uniform()) {
                if u1 == u2 {
                    continue;
                }
            }
            if old_sec.blocks == live_sec.blocks {
                continue;
            }
            let y_base = min_y + (s_idx as i32) * 16;
            let x_base = cx * 16;
            let z_base = cz * 16;
            let mut sec_changes = Vec::new();
            let mut overflow = false;
            'scan: for sy in 0..16 {
                for sz in 0..16 {
                    for sx in 0..16 {
                        let idx = ((sy << 8) | (sz << 4) | sx) as usize;
                        let want = live_sec.get(idx);
                        let prev = old_sec.get(idx);
                        if prev != want {
                            if sec_changes.len() >= SECTION_SWAP_THRESHOLD {
                                overflow = true;
                                break 'scan;
                            }
                            sec_changes.push(BlockDeltaRecord {
                                x: x_base + sx,
                                y: y_base + sy,
                                z: z_base + sz,
                                old_state: prev,
                                new_state: want,
                            });
                        }
                    }
                }
            }
            if overflow {
                swaps.push(SectionSwapDelta {
                    cx,
                    cz,
                    s_idx,
                    old_section: Arc::clone(old_sec),
                    new_section: Arc::clone(live_sec),
                });
            } else {
                deltas.extend(sec_changes);
            }
        }
    }
    (deltas, swaps, biome_deltas)
}

impl ScrubHistoryRing {
    pub fn new() -> Self {
        Self {
            frames: VecDeque::with_capacity(1200),
            last_world_revision: 0,
            last_dim: None,
            reference_chunks: FxHashMap::default(),
            dim_snapshots: HashMap::new(),
            entity_pool: PreviewEntityPool::default(),
            particle_templates: Vec::new(),
            prev_particle_positions: Vec::new(),
            next_particle_id: 1,
            next_client_seg_id: 1,
            unsealed_inline_frames: 0,
            checkpoint_markers: Vec::new(),
            dim_markers: Vec::new(),
            damage_markers: Vec::new(),
            last_border_tag: None,
            last_border: None,
            last_inventory: None,
            last_armor: None,
            last_offhand: None,
            last_stands_stamp: None,
            last_armor_stands: Arc::new(Vec::new()),
            last_others: Arc::new(Vec::new()),
            last_breath: Arc::new(Vec::new()),
            last_fangs: Arc::new(Vec::new()),
        }
    }

    pub fn clear(&mut self) {
        self.frames.clear();
        self.last_world_revision = 0;
        self.last_dim = None;
        self.reference_chunks.clear();
        self.dim_snapshots.clear();
        self.entity_pool.clear();
        self.particle_templates.clear();
        self.prev_particle_positions.clear();
        self.next_particle_id = 1;
        self.next_client_seg_id = 1;
        self.unsealed_inline_frames = 0;
        rrtl_clear_client();
        self.checkpoint_markers.clear();
        self.dim_markers.clear();
        self.damage_markers.clear();
        self.last_border_tag = None;
        self.last_border = None;
        self.last_inventory = None;
        self.last_armor = None;
        self.last_offhand = None;
        self.last_stands_stamp = None;
        self.last_armor_stands = Arc::new(Vec::new());
        self.last_others = Arc::new(Vec::new());
        self.last_breath = Arc::new(Vec::new());
        self.last_fangs = Arc::new(Vec::new());
    }

    pub fn time_range(&self) -> Option<(i64, i64)> {
        let first = self.frames.front()?.game_time;
        let last = self.frames.back()?.game_time;
        Some((first, last))
    }

    pub fn resolve_particles(&self, pref: &ParticleFrameRef) -> Vec<ParticleTickState> {
        match pref {
            ParticleFrameRef::Inline(v) => v.clone(),
            ParticleFrameRef::RrtlSealed { segment_id, offset } => {
                rrtl_load_particle_frame(*segment_id, *offset)
            }
        }
    }

    pub fn resolve_mobs(&self, mref: &MobPoseFrameRef) -> Vec<MobPoseRecord> {
        match mref {
            MobPoseFrameRef::Inline(v) => v.clone(),
            MobPoseFrameRef::RrtlSealed { segment_id, offset } => {
                rrtl_load_client_mobs_frame(*segment_id, *offset)
            }
        }
    }

    fn intern_particle_template(&mut self, p: &Particle) -> u32 {
        let g_bits = p.gravity.to_bits();
        let uv_bits = [
            p.uv[0].to_bits(),
            p.uv[1].to_bits(),
            p.uv[2].to_bits(),
            p.uv[3].to_bits(),
        ];
        for (idx, t) in self.particle_templates.iter().enumerate() {
            if t.ty == p.ty
                && t.lifetime == p.lifetime
                && t.gravity.to_bits() == g_bits
                && t.uv[0].to_bits() == uv_bits[0]
                && t.uv[1].to_bits() == uv_bits[1]
                && t.uv[2].to_bits() == uv_bits[2]
                && t.uv[3].to_bits() == uv_bits[3]
            {
                return idx as u32;
            }
        }
        let idx = self.particle_templates.len() as u32;
        self.particle_templates.push(p.clone());
        idx
    }

    fn track_live_particles(&mut self, game: &Game<'_>) -> Vec<ParticleTickState> {
        let mut prev_map: FxHashMap<
            (u64, u64, u64),
            VecDeque<(u32, u32, horizon_client::particles::ParticleType, i32)>,
        > = FxHashMap::default();
        for &(id, tpl_id, ty, lifetime, pos_bits) in &self.prev_particle_positions {
            prev_map
                .entry((pos_bits[0], pos_bits[1], pos_bits[2]))
                .or_default()
                .push_back((id, tpl_id, ty, lifetime));
        }

        let mut next_prev = Vec::new();
        let mut states = Vec::new();
        for p in game.particles.live() {
            let prev_key = (
                p.previous[0].to_bits(),
                p.previous[1].to_bits(),
                p.previous[2].to_bits(),
            );
            let mut matched = None;
            if let Some(bucket) = prev_map.get_mut(&prev_key)
                && let Some(pos) = bucket
                    .iter()
                    .position(|&(_, _, ty, lt)| ty == p.ty && lt == p.lifetime)
            {
                let (id, tpl_id, _, _) = bucket.remove(pos).unwrap();
                matched = Some((id, tpl_id));
            }
            let (id, template_id) = match matched {
                Some(existing) => existing,
                None => {
                    let id = self.next_particle_id;
                    self.next_particle_id = self.next_particle_id.wrapping_add(1).max(1);
                    let tpl_id = self.intern_particle_template(p);
                    (id, tpl_id)
                }
            };
            let cur_bits = [
                p.position[0].to_bits(),
                p.position[1].to_bits(),
                p.position[2].to_bits(),
            ];
            next_prev.push((id, template_id, p.ty, p.lifetime, cur_bits));
            states.push(ParticleTickState {
                id,
                template_id,
                pos: p.position,
                vel: p.velocity,
                size: p.size,
                rgba: p.rgba,
                age: p.age,
            });
        }
        self.prev_particle_positions = next_prev;
        states
    }

    fn maybe_seal_client_segment(&mut self) {
        if self.unsealed_inline_frames < RRTL_SEGMENT_TICKS * 2 {
            return;
        }
        let mut indices = Vec::with_capacity(RRTL_SEGMENT_TICKS);
        for (i, f) in self.frames.iter().enumerate() {
            if matches!(f.particles, ParticleFrameRef::Inline(_)) {
                indices.push(i);
                if indices.len() >= RRTL_SEGMENT_TICKS {
                    break;
                }
            }
        }
        if indices.len() < RRTL_SEGMENT_TICKS {
            return;
        }
        let seg_id = self.next_client_seg_id;
        self.next_client_seg_id += 1;
        let start_tick = self.frames[indices[0]].game_time;
        let end_tick = self.frames[*indices.last().unwrap()].game_time;
        let mut p_batch = Vec::with_capacity(RRTL_SEGMENT_TICKS);
        let mut m_batch = Vec::with_capacity(RRTL_SEGMENT_TICKS);
        for (offset, &frame_idx) in indices.iter().enumerate() {
            let old_p = std::mem::replace(
                &mut self.frames[frame_idx].particles,
                ParticleFrameRef::RrtlSealed {
                    segment_id: seg_id,
                    offset,
                },
            );
            if let ParticleFrameRef::Inline(states) = old_p {
                p_batch.push(states);
            } else {
                p_batch.push(Vec::new());
            }
            let old_m = std::mem::replace(
                &mut self.frames[frame_idx].mobs,
                MobPoseFrameRef::RrtlSealed {
                    segment_id: seg_id,
                    offset,
                },
            );
            if let MobPoseFrameRef::Inline(mobs) = old_m {
                m_batch.push(mobs);
            } else {
                m_batch.push(Vec::new());
            }
        }
        self.unsealed_inline_frames = self.unsealed_inline_frames.saturating_sub(indices.len());
        rrtl_seal_client_segment(seg_id, start_tick, end_tick, p_batch, m_batch);
    }

    pub fn record_tick(&mut self, game: &mut Game<'_>) {
        if !with_state(|st| st.scrub_enabled) {
            return;
        }
        if !game.clock.runs_normally() {
            return;
        }
        let t_client_start = std::time::Instant::now();
        let m_cli_0 = StatmMem::current();
        let now = game.world.game_time;

        if let Some(back) = self.frames.back() {
            if now == back.game_time {
                return;
            }
            if now < back.game_time {
                self.frames.retain(|f| f.game_time < now);
                rrtl_truncate_client_after(now - 1);
                self.checkpoint_markers.retain(|&t| t < now);
                self.dim_markers.retain(|&(t, _)| t < now);
                self.damage_markers.retain(|&t| t < now);
                self.reference_chunks = (&*game.world.chunks).clone();
                self.last_world_revision = game.world.revision;
                self.last_dim = Some(game.dim);
            }
        }

        if self.last_dim != Some(game.dim) {
            if let Some(prev_dim) = self.last_dim {
                self.dim_snapshots
                    .insert(prev_dim, self.reference_chunks.clone());
                self.dim_markers.push((now, game.dim));
            }
            self.reference_chunks = (&*game.world.chunks).clone();
            self.last_world_revision = game.world.revision;
            self.last_dim = Some(game.dim);
        }

        let t_deltas_0 = std::time::Instant::now();
        let (mut block_deltas, mut section_swaps, mut biome_deltas) =
            (Vec::new(), Vec::new(), Vec::new());
        if self.reference_chunks.is_empty() {
            self.reference_chunks = (&*game.world.chunks).clone();
            self.last_world_revision = game.world.revision;
        } else if game.world.revision != self.last_world_revision {
            let extracted = extract_chunk_deltas(&self.reference_chunks, &game.world.chunks);
            block_deltas = extracted.0;
            section_swaps = extracted.1;
            biome_deltas = extracted.2;
            for (&coord, live_chunk) in game.world.chunks.iter() {
                if let Some(old_chunk) = self.reference_chunks.get(&coord) {
                    if !Arc::ptr_eq(live_chunk, old_chunk) {
                        self.reference_chunks.insert(coord, Arc::clone(live_chunk));
                    }
                } else {
                    self.reference_chunks.insert(coord, Arc::clone(live_chunk));
                }
            }
            if self.reference_chunks.len() != game.world.chunks.len() {
                self.reference_chunks.retain(|k, _| game.world.chunks.contains_key(k));
            }
            self.last_world_revision = game.world.revision;
        }
        let t_deltas = t_deltas_0.elapsed();

        let t_entity_0 = std::time::Instant::now();
        self.entity_pool.observe(game);
        let t_entity_pool = t_entity_0.elapsed();

        let mut break_progress = Vec::new();
        for (&breaker, &(pos, stage, _)) in game.destroying.iter() {
            break_progress.push(BreakProgressRecord {
                breaker,
                pos,
                stage,
            });
        }

        let mut spawner_spins = Vec::new();
        for (&pos, be) in game.world.block_entities.iter() {
            if let BlockEntity::Spawner(s) = be {
                spawner_spins.push(SpawnerSpinRecord {
                    pos: [pos.0, pos.1, pos.2],
                    spin: s.spin,
                    o_spin: s.o_spin,
                    client_delay: s.client_delay,
                });
            }
        }

        let p_pos = game
            .player
            .as_ref()
            .map(|p| [p.position.x, p.position.y, p.position.z])
            .unwrap_or([0.0; 3]);
        let p_yaw = game.yaw;
        let p_pitch = game.pitch;

        let player_inventory = if let Some(prev) = &self.last_inventory
            && **prev == game.inventory
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(game.inventory.clone());
            self.last_inventory = Some(Arc::clone(&arc));
            arc
        };
        let player_armor = if let Some(prev) = &self.last_armor
            && **prev == game.armor
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(game.armor.clone());
            self.last_armor = Some(Arc::clone(&arc));
            arc
        };
        let player_offhand = if let Some(prev) = &self.last_offhand
            && **prev == game.offhand
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(game.offhand.clone());
            self.last_offhand = Some(Arc::clone(&arc));
            arc
        };

        let fov_modifier = if game.view.fov_modifier > 0.05 {
            game.view.fov_modifier
        } else {
            1.0
        };
        let avatar_walk_dist = game.avatar.walk_dist;
        let avatar_bob = game.avatar.bob;
        let (
            player_sprinting,
            player_sneaking,
            player_fall_flying,
            player_hurt_time,
            player_hurt_dir,
            player_health,
            player_absorption,
            player_food,
            player_fire_ticks,
            player_air,
            player_ticks_frozen,
        ) = game
            .player
            .as_ref()
            .map(|p| {
                (
                    p.sprinting,
                    p.local_crouching,
                    p.fall_flying,
                    p.health.hurt_animation_time,
                    p.health.hurt_dir,
                    p.health.health(),
                    p.health.absorption(),
                    p.health.food.food,
                    p.fire_ticks,
                    p.air,
                    p.ticks_frozen,
                )
            })
            .unwrap_or((false, false, false, 0, 0.0, 20.0, 0.0, 20, 0, 300, 0));

        if player_hurt_time >= 9 && self.damage_markers.last().copied() != Some(now) {
            self.damage_markers.push(now);
        }

        let t_poses_0 = std::time::Instant::now();
        let mut mobs = Vec::with_capacity(game.mobs.len());
        for m in game.mobs.iter() {
            if m.removed {
                continue;
            }
            mobs.push(MobPoseRecord {
                id: m.id,
                pos: [m.position.x, m.position.y, m.position.z],
                yaw: m.yaw,
                body_yaw: m.body_yaw,
                head_yaw: m.head_yaw,
                head_pitch: m.head_pitch,
                limb_position: m.limb_position,
                limb_speed: m.limb_speed,
                attack_anim: m.anim.attack_anim,
                swell: m.swell as f32,
                health: m.health,
                alive: m.alive(),
                hurt_time: m.hurt_time,
                death_time: m.death_time,
                sheared: m.extra.sheared,
                color: m.extra.color,
                size: m.extra.size,
            });
        }

        let items = game
            .dropped
            .iter()
            .map(|d| EntityPoseRecord {
                id: d.id,
                pos: [d.position.x, d.position.y, d.position.z],
                vel: [d.velocity.x, d.velocity.y, d.velocity.z],
                yaw: 0.0,
                pitch: 0.0,
                extra_i32: d.ticks as i32,
            })
            .collect();

        let orbs = game
            .orbs
            .iter()
            .map(|o| EntityPoseRecord {
                id: o.id,
                pos: [o.position.x, o.position.y, o.position.z],
                vel: [o.velocity.x, o.velocity.y, o.velocity.z],
                yaw: 0.0,
                pitch: 0.0,
                extra_i32: o.ticks as i32,
            })
            .collect();

        let tnts = game
            .tnts
            .iter()
            .map(|t| EntityPoseRecord {
                id: t.id,
                pos: [t.position.x, t.position.y, t.position.z],
                vel: [t.velocity.x, t.velocity.y, t.velocity.z],
                yaw: t.rotation[0],
                pitch: t.rotation[1],
                extra_i32: t.fuse,
            })
            .collect();

        let falling = game
            .falling
            .iter()
            .map(|f| EntityPoseRecord {
                id: f.id,
                pos: [f.position.x, f.position.y, f.position.z],
                vel: [f.velocity.x, f.velocity.y, f.velocity.z],
                yaw: f.rotation[0],
                pitch: f.rotation[1],
                extra_i32: f.age,
            })
            .collect();

        let boats = game
            .boats
            .iter()
            .map(|b| EntityPoseRecord {
                id: b.id,
                pos: [b.position.x, b.position.y, b.position.z],
                vel: [b.velocity.x, b.velocity.y, b.velocity.z],
                yaw: b.yaw,
                pitch: 0.0,
                extra_i32: b.hurt_time,
            })
            .collect();

        let carts = game
            .carts
            .iter()
            .map(|c| EntityPoseRecord {
                id: c.id,
                pos: [c.position.x, c.position.y, c.position.z],
                vel: [c.velocity.x, c.velocity.y, c.velocity.z],
                yaw: c.yaw,
                pitch: c.pitch,
                extra_i32: c.hurt_time,
            })
            .collect();

        let projectiles = game
            .creatures
            .projectiles
            .iter()
            .map(|p| EntityPoseRecord {
                id: p.id,
                pos: [p.position.x, p.position.y, p.position.z],
                vel: [p.velocity.x, p.velocity.y, p.velocity.z],
                yaw: p.yaw,
                pitch: p.pitch,
                extra_i32: p.age as i32,
            })
            .collect();

        let tridents = game
            .tridents
            .iter()
            .map(|tr| EntityPoseRecord {
                id: tr.id,
                pos: [tr.position.x, tr.position.y, tr.position.z],
                vel: [tr.velocity.x, tr.velocity.y, tr.velocity.z],
                yaw: tr.yaw,
                pitch: tr.pitch,
                extra_i32: tr.in_ground_time as i32,
            })
            .collect();

        let rockets = game
            .rockets
            .iter()
            .map(|r| EntityPoseRecord {
                id: r.id,
                pos: [r.position.x, r.position.y, r.position.z],
                vel: [r.velocity.x, r.velocity.y, r.velocity.z],
                yaw: r.rotation[0],
                pitch: r.rotation[1],
                extra_i32: r.life,
            })
            .collect();

        let crystals = game
            .crystals
            .iter()
            .map(|c| EntityPoseRecord {
                id: c.id,
                pos: [c.position.x, c.position.y, c.position.z],
                vel: [0.0; 3],
                yaw: 0.0,
                pitch: 0.0,
                extra_i32: 0,
            })
            .collect();

        // 1.21.7: paintings are a plain Vec with no change stamp, so there
        // is nothing to cache on; re-clone (the list is small).
        let paintings = Arc::new(game.paintings.clone());

        // 1.21.7: item frames are a plain Vec with no change stamp.
        let item_frames = Arc::new(game.item_frames.clone());

        let a_stamp = game.armor_stands.stamp();
        let armor_stands = if self.last_stands_stamp == Some(a_stamp) {
            Arc::clone(&self.last_armor_stands)
        } else {
            let arc = Arc::new(game.armor_stands.iter().cloned().collect());
            self.last_stands_stamp = Some(a_stamp);
            self.last_armor_stands = Arc::clone(&arc);
            arc
        };

        // 1.21.7: cushions are a plain Vec with no change stamp.
        let cushions = Arc::new(game.cushions.clone());

        let others = if game.others.is_empty() && self.last_others.is_empty() {
            Arc::clone(&self.last_others)
        } else {
            let arc = Arc::new(game.others.iter().cloned().collect());
            self.last_others = Arc::clone(&arc);
            arc
        };

        let dragon = game.dragon.as_ref().map(DragonSnapshot::from_live);

        let breath_clouds = if game.breath_clouds.is_empty() && self.last_breath.is_empty() {
            Arc::clone(&self.last_breath)
        } else {
            let v: Vec<BreathSnapshot> = game
                .breath_clouds
                .iter()
                .map(|c| {
                    let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
                    let raw = game.persist.raw.get(&c.id);
                    BreathSnapshot {
                        id: c.id,
                        nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                        at: c.at,
                        radius: c.radius,
                        age: c.age,
                        duration: c.duration,
                        from_dragon: c.from_dragon,
                        potion_none: c.potion.is_none(),
                        victims: c.victims.clone(),
                    }
                })
                .collect();
            let arc = Arc::new(v);
            self.last_breath = Arc::clone(&arc);
            arc
        };

        let fangs = if game.fangs.list.is_empty() && self.last_fangs.is_empty() {
            Arc::clone(&self.last_fangs)
        } else {
            let arc = Arc::new(game.fangs.list.iter().cloned().collect());
            self.last_fangs = Arc::clone(&arc);
            arc
        };

        let thrown_potions = game.potions.rreturn_thrown_poses();

        let hook = game.hook.as_ref().map(|h| {
            let (nibble, _, _, _, _, bobbing) = h.rreturn_fishing_state();
            HookVisualRecord {
                id: h.id(),
                pos: [h.position.x, h.position.y, h.position.z],
                vel: h.rreturn_velocity(),
                nibble,
                bobbing,
            }
        });

        let (is_swinging, swing_hand, swing_dur) = if let Some(c) = game.swing.current {
            (
                true,
                if c.hand == horizon_client::first_person::Hand::Off {
                    1
                } else {
                    0
                },
                c.duration_ticks,
            )
        } else {
            (false, 0, 0)
        };

        let arm_swing = ArmSwingRecord {
            swinging: is_swinging,
            hand: swing_hand,
            animation: game.swing.animation,
            old_animation: game.swing.old_animation,
            ticks: game.swing.ticks,
            duration: swing_dur,
            height_main: game.heights.main,
            height_off: game.heights.off,
        };
        let t_poses = t_poses_0.elapsed();

        let t_part_0 = std::time::Instant::now();
        let particle_states = self.track_live_particles(game);
        let live_particle_count = particle_states.len();
        // 1.21.7: the apparition is one countdown, not a particle list;
        // the snapshot only ever reads this Vec's length.
        let elder_guardians = if game.creatures.elder_apparition > 0 {
            vec![game.creatures.elder_apparition]
        } else {
            Vec::new()
        };

        game.audio.record_heard = true;
        let mut sounds = Vec::new();
        let captured = std::mem::take(game.audio.capture.get_or_insert_with(Vec::new));
        for sound in captured {
            let norm = if sound.event.contains(':') {
                sound.event
            } else {
                format!("minecraft:{}", sound.event)
            };
            prewarm_reverse_sound(game, &norm);
            sounds.push(SoundRecord {
                identifier: norm,
                position: sound.position,
                relative: false,
            });
        }
        let notifications = std::mem::take(&mut game.audio.engine.notifications);
        for notif in notifications {
            let norm = if notif.identifier.contains(':') {
                notif.identifier
            } else {
                format!("minecraft:{}", notif.identifier)
            };
            if !sounds.iter().any(|s| s.identifier == norm) {
                prewarm_reverse_sound(game, &norm);
                sounds.push(SoundRecord {
                    identifier: norm,
                    position: notif.position,
                    relative: notif.relative,
                });
            }
        }

        if self.frames.len() >= MAX_SCRUB_TICKS {
            if let Some(evicted) = self.frames.pop_front()
                && matches!(evicted.particles, ParticleFrameRef::Inline(_))
            {
                self.unsealed_inline_frames = self.unsealed_inline_frames.saturating_sub(1);
            }
        }

        let b_tag = game.border.pack();
        let border = if self.last_border_tag.as_ref() == Some(&b_tag)
            && let Some(prev) = &self.last_border
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(game.border.clone());
            self.last_border_tag = Some(b_tag);
            self.last_border = Some(Arc::clone(&arc));
            arc
        };

        let boss_overlay = game.boss_overlay.clone();
        let saved_kinds = std::mem::take(&mut game.be_anims.kinds);
        let be_anims = if game.be_anims.chests.is_empty()
            && game.be_anims.books.is_empty()
            && game.be_anims.shulkers.is_empty()
            && game.be_anims.bells.is_empty()
            && game.be_anims.conduits.is_empty()
            && game.be_anims.skulls.is_empty()
            && game.be_anims.pots.is_empty()
            && game.be_anims.gateways.is_empty()
        {
            empty_client_be_anims()
        } else {
            Arc::new(game.be_anims.clone())
        };
        game.be_anims.kinds = saved_kinds;

        self.frames.push_back(TickHistoryFrame {
            game_time: now,
            dim: game.dim,
            day_time: game.world.day_time,
            weather: game.world.weather,
            border,
            boss_overlay,
            sculk_darkness: game.sculk.darkness,
            flash: game.flash,
            be_anims,
            spawner_spins,
            moving_pistons: game.world.moving_pistons.clone(),
            player_pos: p_pos,
            player_yaw: p_yaw,
            player_pitch: p_pitch,
            player_selected: game.selected,
            player_inventory,
            player_armor,
            player_offhand,
            player_using: game.using,
            player_use_duration: game.use_duration,
            player_health,
            player_absorption,
            player_food,
            player_fire_ticks,
            player_air,
            player_ticks_frozen,
            player_sneaking,
            player_fall_flying,
            mobs: MobPoseFrameRef::Inline(mobs),
            items,
            orbs,
            tnts,
            falling,
            boats,
            carts,
            projectiles,
            tridents,
            rockets,
            crystals,
            paintings,
            item_frames,
            armor_stands,
            cushions,
            others,
            dragon,
            breath_clouds,
            fangs,
            thrown_potions,
            hook,
            block_deltas,
            section_swaps,
            biome_deltas,
            break_progress,
            arm_swing,
            particles: ParticleFrameRef::Inline(particle_states),
            elder_guardians,
            sounds,
            fov_modifier,
            avatar_walk_dist,
            avatar_bob,
            player_sprinting,
            player_hurt_time,
            player_hurt_dir,
        });
        self.unsealed_inline_frames += 1;
        self.maybe_seal_client_segment();
        let t_part = t_part_0.elapsed();
        let t_total = t_client_start.elapsed();
        let t_sub = t_deltas + t_entity_pool + t_poses + t_part;
        let t_misc = if t_total > t_sub { t_total - t_sub } else { std::time::Duration::ZERO };
        record_client_tick_perf(
            t_total.as_micros() as u64,
            t_deltas.as_micros() as u64,
            t_entity_pool.as_micros() as u64,
            t_poses.as_micros() as u64,
            t_part.as_micros() as u64,
            t_misc.as_micros() as u64,
        );
        let m_cli_1 = StatmMem::current();
        record_mem_client_tick(now, m_cli_0, m_cli_1, self.frames.len(), live_particle_count);
    }

    pub fn find_frame_pair(
        &self,
        target_time: f64,
    ) -> Option<(&TickHistoryFrame, &TickHistoryFrame, f32)> {
        if self.frames.is_empty() {
            return None;
        }
        if self.frames.len() == 1 {
            let f = &self.frames[0];
            return Some((f, f, 0.0));
        }

        let target_tick = target_time.floor() as i64;
        let first_tick = self.frames.front()?.game_time;
        let last_tick = self.frames.back()?.game_time;

        if target_tick <= first_tick {
            let f = self.frames.front()?;
            return Some((f, f, 0.0));
        }
        if target_tick >= last_tick {
            let f = self.frames.back()?;
            return Some((f, f, 1.0));
        }

        let idx = match self
            .frames
            .binary_search_by_key(&target_tick, |f| f.game_time)
        {
            Ok(i) => i,
            Err(i) => {
                if i == 0 {
                    0
                } else {
                    i - 1
                }
            }
        };

        let next_idx = (idx + 1).min(self.frames.len() - 1);
        let left = &self.frames[idx];
        let right = &self.frames[next_idx];

        let tick_delta = right.game_time - left.game_time;
        let alpha = if tick_delta <= 0 {
            0.0
        } else {
            let progress = (target_time - left.game_time as f64) / (tick_delta as f64);
            (progress as f32).clamp(0.0, 1.0)
        };

        Some((left, right, alpha))
    }
}

fn empty_client_be_anims() -> Arc<BlockEntityAnims> {
    static E: OnceLock<Arc<BlockEntityAnims>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(BlockEntityAnims::default())))
}

thread_local! {
    static SCRUB_RING: RefCell<ScrubHistoryRing> = RefCell::new(ScrubHistoryRing::new());
}

pub fn with_scrub_ring<R>(f: impl FnOnce(&ScrubHistoryRing) -> R) -> R {
    SCRUB_RING.with(|cell| f(&cell.borrow()))
}

pub fn with_scrub_ring_mut<R>(f: impl FnOnce(&mut ScrubHistoryRing) -> R) -> R {
    SCRUB_RING.with(|cell| f(&mut cell.borrow_mut()))
}

pub fn record_scrub_checkpoint_marker(tick: i64) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    with_scrub_ring_mut(|r| {
        if r.checkpoint_markers.last().copied() != Some(tick) {
            r.checkpoint_markers.push(tick);
        }
    });
}

pub fn handle_client_chunk_unload(_game: &mut Game<'_>, _dimension: &str, chunk: [i32; 2]) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    with_scrub_ring_mut(|r| {
        r.reference_chunks.remove(&(chunk[0], chunk[1]));
    });
}


pub const MAX_SERVER_SCRUB_TICKS: usize = 24_000;
pub const SERVER_SEGMENT_TICKS: usize = RRTL_SEGMENT_TICKS;
const HOT_MOB_SEGMENTS: usize = 1;
const HEADER_KEYFRAME_STRIDE: usize = 5;

fn in_chunk(pos: Vec3, cx: i32, cz: i32) -> bool {
    (pos.x.floor() as i32 >> 4) == cx && (pos.z.floor() as i32 >> 4) == cz
}

fn in_chunk_arr(pos: [f64; 3], cx: i32, cz: i32) -> bool {
    (pos[0].floor() as i32 >> 4) == cx && (pos[2].floor() as i32 >> 4) == cz
}

fn in_chunk_block(pos: [i32; 3], cx: i32, cz: i32) -> bool {
    (pos[0] >> 4) == cx && (pos[2] >> 4) == cz
}

fn capture_chunk_entities_active(game: &Game<'_>, cx: i32, cz: i32) -> UnloadedChunkEntities {
    let mut out = UnloadedChunkEntities::default();
    let mut ids = HashSet::new();
    for m in game.mobs.iter() {
        if !m.removed && in_chunk(m.position, cx, cz) {
            ids.insert(m.id);
            out.mobs.push(m.clone());
        }
    }
    for d in game.dropped.iter() {
        if in_chunk(d.position, cx, cz) {
            ids.insert(d.id);
            out.dropped.push(d.clone());
        }
    }
    for o in game.orbs.iter() {
        if in_chunk(o.position, cx, cz) {
            ids.insert(o.id);
            out.orbs.push(o.clone());
        }
    }
    for p in game.creatures.projectiles.iter() {
        if in_chunk(p.position, cx, cz) {
            ids.insert(p.id);
            out.projectiles.push(p.clone());
        }
    }
    for b in game.boats.iter() {
        if in_chunk(b.position, cx, cz) {
            ids.insert(b.id);
            out.boats.push(b.clone());
        }
    }
    for c in game.carts.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.carts.push(c.clone());
        }
    }
    for t in game.tnts.iter() {
        if in_chunk(t.position, cx, cz) {
            ids.insert(t.id);
            out.tnts.push(t.clone());
        }
    }
    for f in game.falling.iter() {
        if in_chunk(f.position, cx, cz) {
            ids.insert(f.id);
            out.falling.push(f.clone());
        }
    }
    for p in game.paintings.iter() {
        if in_chunk_block(p.pos, cx, cz) {
            ids.insert(p.id);
            out.paintings.push(p.clone());
        }
    }
    for f in game.item_frames.iter() {
        if in_chunk_block(f.pos, cx, cz) {
            ids.insert(f.id);
            out.item_frames.push(f.clone());
        }
    }
    for a in game.armor_stands.iter() {
        if in_chunk(a.position, cx, cz) {
            ids.insert(a.id);
            out.armor_stands.push(a.clone());
        }
    }
    for c in game.cushions.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.cushions.push(c.clone());
        }
    }
    for c in game.crystals.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.crystals.push(c.clone());
        }
    }
    let registry = game.pack.assets.registry;
    for t in game.tridents.iter() {
        if in_chunk(t.position, cx, cz) {
            ids.insert(t.id);
            let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&t.id);
            out.tridents.push(TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            });
        }
    }
    for r in game.rockets.iter() {
        if in_chunk(r.position, cx, cz) {
            ids.insert(r.id);
            let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&r.id);
            out.rockets.push(RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            });
        }
    }
    for c in game.breath_clouds.iter() {
        if in_chunk_arr(c.at, cx, cz) {
            ids.insert(c.id);
            let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&c.id);
            out.breath_clouds.push(BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            });
        }
    }
    for f in game.fangs.list.iter() {
        if in_chunk_arr(f.pos, cx, cz) {
            ids.insert(f.id);
            out.fangs.push(f.clone());
        }
    }
    for s in game.ominous_spawners.iter() {
        if in_chunk_arr(s.position, cx, cz) {
            ids.insert(s.id);
            out.ominous_spawners.push((
                s.id,
                horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                    &s.item,
                    Vec3::new(s.position[0], s.position[1], s.position[2]),
                    s.spawn_item_after,
                    s.uuid,
                    s.raw.as_deref(),
                ),
            ));
        }
    }
    for id in ids {
        if let Some(&u) = game.persist.uuids.get(&id) {
            out.persist_uuids.insert(id, u);
        }
        if let Some(tag) = game.persist.raw.get(&id) {
            out.persist_raw.insert(id, tag.clone());
        }
        if let Some(slots) = game.persist.passenger_slots.get(&id) {
            out.persist_passenger_slots.insert(id, slots.clone());
        }
    }
    out
}

fn capture_chunk_entities_parked(
    game: &Game<'_>,
    p: &crate::game::levels::Parked,
    cx: i32,
    cz: i32,
) -> UnloadedChunkEntities {
    let mut out = UnloadedChunkEntities::default();
    let mut ids = HashSet::new();
    for m in p.mobs.iter() {
        if !m.removed && in_chunk(m.position, cx, cz) {
            ids.insert(m.id);
            out.mobs.push(m.clone());
        }
    }
    for d in p.dropped.iter() {
        if in_chunk(d.position, cx, cz) {
            ids.insert(d.id);
            out.dropped.push(d.clone());
        }
    }
    for o in p.orbs.iter() {
        if in_chunk(o.position, cx, cz) {
            ids.insert(o.id);
            out.orbs.push(o.clone());
        }
    }
    for pr in p.projectiles.iter() {
        if in_chunk(pr.position, cx, cz) {
            ids.insert(pr.id);
            out.projectiles.push(pr.clone());
        }
    }
    for b in p.boats.iter() {
        if in_chunk(b.position, cx, cz) {
            ids.insert(b.id);
            out.boats.push(b.clone());
        }
    }
    for c in p.carts.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.carts.push(c.clone());
        }
    }
    for t in p.tnts.iter() {
        if in_chunk(t.position, cx, cz) {
            ids.insert(t.id);
            out.tnts.push(t.clone());
        }
    }
    for f in p.falling.iter() {
        if in_chunk(f.position, cx, cz) {
            ids.insert(f.id);
            out.falling.push(f.clone());
        }
    }
    for pa in p.paintings.iter() {
        if in_chunk_block(pa.pos, cx, cz) {
            ids.insert(pa.id);
            out.paintings.push(pa.clone());
        }
    }
    for f in p.item_frames.iter() {
        if in_chunk_block(f.pos, cx, cz) {
            ids.insert(f.id);
            out.item_frames.push(f.clone());
        }
    }
    for a in p.armor_stands.iter() {
        if in_chunk(a.position, cx, cz) {
            ids.insert(a.id);
            out.armor_stands.push(a.clone());
        }
    }
    for c in p.cushions.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.cushions.push(c.clone());
        }
    }
    for c in p.crystals.iter() {
        if in_chunk(c.position, cx, cz) {
            ids.insert(c.id);
            out.crystals.push(c.clone());
        }
    }
    let registry = game.pack.assets.registry;
    for t in p.tridents.iter() {
        if in_chunk(t.position, cx, cz) {
            ids.insert(t.id);
            let uuid = p.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&t.id);
            out.tridents.push(TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            });
        }
    }
    for r in p.rockets.iter() {
        if in_chunk(r.position, cx, cz) {
            ids.insert(r.id);
            let uuid = p.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&r.id);
            out.rockets.push(RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            });
        }
    }
    for c in p.breath_clouds.iter() {
        if in_chunk_arr(c.at, cx, cz) {
            ids.insert(c.id);
            let uuid = p.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = p.persist.raw.get(&c.id);
            out.breath_clouds.push(BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            });
        }
    }
    for f in p.fangs.list.iter() {
        if in_chunk_arr(f.pos, cx, cz) {
            ids.insert(f.id);
            out.fangs.push(f.clone());
        }
    }
    for s in p.ominous_spawners.iter() {
        if in_chunk_arr(s.position, cx, cz) {
            ids.insert(s.id);
            out.ominous_spawners.push((
                s.id,
                horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                    &s.item,
                    Vec3::new(s.position[0], s.position[1], s.position[2]),
                    s.spawn_item_after,
                    s.uuid,
                    s.raw.as_deref(),
                ),
            ));
        }
    }
    for id in ids {
        if let Some(&u) = p.persist.uuids.get(&id) {
            out.persist_uuids.insert(id, u);
        }
        if let Some(tag) = p.persist.raw.get(&id) {
            out.persist_raw.insert(id, tag.clone());
        }
        if let Some(slots) = p.persist.passenger_slots.get(&id) {
            out.persist_passenger_slots.insert(id, slots.clone());
        }
    }
    out
}

#[derive(Clone)]
pub struct ChunkBaseline {
    pub first_seen_tick: i64,
    pub chunk: Arc<Chunk>,
    pub block_entities: Vec<((i32, i32, i32), BlockEntity)>,
    pub block_names: Vec<((i32, i32, i32), Tag)>,
    pub entities: UnloadedChunkEntities,
}

#[derive(Clone)]
pub struct ChunkHistoryEntry {
    pub tick: i64,
    pub chunk: Arc<Chunk>,
    pub block_entities: Vec<((i32, i32, i32), BlockEntity)>,
    pub block_names: Vec<((i32, i32, i32), Tag)>,
    pub entities: UnloadedChunkEntities,
}

#[derive(Default)]
pub struct UnloadedChunkJournal {
    pub baselines: FxHashMap<(Dim, i32, i32), ChunkBaseline>,
    pub last_seen_chunks: FxHashMap<(Dim, i32, i32), Arc<Chunk>>,
    pub last_modified_tick: FxHashMap<(Dim, i32, i32), i64>,
    pub history: FxHashMap<(Dim, i32, i32), Vec<ChunkHistoryEntry>>,
    pub unloaded_set: HashSet<(Dim, i32, i32)>,
    pub region_first_seen: FxHashMap<PathBuf, i64>,
    pub regions_initialized: bool,
    touch_cursors: HashMap<Dim, u64>,
}

impl UnloadedChunkJournal {
    pub fn clear(&mut self) {
        self.baselines.clear();
        self.last_seen_chunks.clear();
        self.last_modified_tick.clear();
        self.history.clear();
        self.unloaded_set.clear();
        self.region_first_seen.clear();
        self.regions_initialized = false;
        self.touch_cursors.clear();
    }

    pub fn scan_regions(&mut self, world_root: &Path, now_tick: i64) {
        let mark_tick = if !self.regions_initialized {
            self.regions_initialized = true;
            i64::MIN
        } else {
            now_tick
        };
        let subfolders = ["region", "entities", "poi"];
        let dims = [
            "dimensions/minecraft/overworld",
            "dimensions/minecraft/the_nether",
            "dimensions/minecraft/the_end",
        ];
        for dim_path in dims {
            for sub in subfolders {
                let rdir = world_root.join(dim_path).join(sub);
                if let Ok(entries) = fs::read_dir(rdir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_file() {
                            self.region_first_seen.entry(p).or_insert(mark_tick);
                        }
                    }
                }
            }
        }
    }

    fn collect_chunk_bes(
        world: &horizon_client::world::World,
        cx: i32,
        cz: i32,
    ) -> (Vec<((i32, i32, i32), BlockEntity)>, Vec<((i32, i32, i32), Tag)>) {
        let mut bes = Vec::new();
        let mut names = Vec::new();
        for (&pos, _) in world.block_entities.boxes().filter(|(p, _)| (p.0 >> 4, p.2 >> 4) == (cx, cz)) {
            if let Some(be) = world.block_entities.get(&pos) {
                bes.push((pos, be.clone()));
            }
            if let Some(tag) = world.block_names.get(&pos) {
                names.push((pos, tag.clone()));
            }
        }
        (bes, names)
    }

    fn observe_chunk_active(
        &mut self,
        game: &Game<'_>,
        cx: i32,
        cz: i32,
        chunk: &Arc<Chunk>,
        tick: i64,
    ) {
        let key = (game.dim, cx, cz);
        self.unloaded_set.remove(&key);
        if !self.baselines.contains_key(&key) {
            let (block_entities, block_names) = Self::collect_chunk_bes(&game.world, cx, cz);
            let entities = capture_chunk_entities_active(game, cx, cz);
            self.baselines.insert(
                key,
                ChunkBaseline {
                    first_seen_tick: tick,
                    chunk: Arc::clone(chunk),
                    block_entities,
                    block_names,
                    entities,
                },
            );
            self.last_seen_chunks.insert(key, Arc::clone(chunk));
        } else if let Some(prev) = self.last_seen_chunks.get(&key)
            && !Arc::ptr_eq(prev, chunk)
        {
            self.last_modified_tick.insert(key, tick);
            self.last_seen_chunks.insert(key, Arc::clone(chunk));
        }
    }

    fn observe_chunk_parked(
        &mut self,
        game: &Game<'_>,
        dim: Dim,
        parked: &crate::game::levels::Parked,
        cx: i32,
        cz: i32,
        chunk: &Arc<Chunk>,
        tick: i64,
    ) {
        let key = (dim, cx, cz);
        self.unloaded_set.remove(&key);
        if !self.baselines.contains_key(&key) {
            let (block_entities, block_names) = Self::collect_chunk_bes(&parked.world, cx, cz);
            let entities = capture_chunk_entities_parked(game, parked, cx, cz);
            self.baselines.insert(
                key,
                ChunkBaseline {
                    first_seen_tick: tick,
                    chunk: Arc::clone(chunk),
                    block_entities,
                    block_names,
                    entities,
                },
            );
            self.last_seen_chunks.insert(key, Arc::clone(chunk));
        } else if let Some(prev) = self.last_seen_chunks.get(&key)
            && !Arc::ptr_eq(prev, chunk)
        {
            self.last_modified_tick.insert(key, tick);
            self.last_seen_chunks.insert(key, Arc::clone(chunk));
        }
    }

    pub fn observe_game(&mut self, game: &Game<'_>, tick: i64) {
        if !self.regions_initialized {
            self.scan_regions(&game.world_root, tick);
        }
        let active_cursor = self.touch_cursors.get(&game.dim).copied();
        let active_touched: Option<Vec<(i32, i32)>> = active_cursor
            .and_then(|c| {
                let mut keys = Vec::new();
                for (_, d) in game.world.chunks.deltas_since(c)? {
                    match d {
                        horizon_client::chunk_map::ChunkMembershipDelta::Added(k)
                        | horizon_client::chunk_map::ChunkMembershipDelta::Removed(k) => {
                            keys.push(k);
                        }
                        // A reset rebuilds the whole map: answer nothing so the
                        // caller falls back to a full scan, as it did before.
                        horizon_client::chunk_map::ChunkMembershipDelta::Reset => return None,
                    }
                }
                Some(keys)
            });
        if let Some(keys) = active_touched {
            let mut seen = HashSet::with_capacity(keys.len());
            for (cx, cz) in keys {
                if seen.insert((cx, cz))
                    && let Some(chunk) = game.world.chunks.get(&(cx, cz))
                {
                    self.observe_chunk_active(game, cx, cz, chunk, tick);
                }
            }
        } else {
            for (&(cx, cz), chunk) in game.world.chunks.iter() {
                self.observe_chunk_active(game, cx, cz, chunk, tick);
            }
        }
        self.touch_cursors
            .insert(game.dim, game.world.chunks.membership_revision());

        for (&dim, parked) in &game.levels.parked {
            let p_cursor = self.touch_cursors.get(&dim).copied();
            let p_touched: Option<Vec<(i32, i32)>> = p_cursor
                .and_then(|c| {
                    let mut keys = Vec::new();
                    for (_, d) in parked.world.chunks.deltas_since(c)? {
                        match d {
                            horizon_client::chunk_map::ChunkMembershipDelta::Added(k)
                            | horizon_client::chunk_map::ChunkMembershipDelta::Removed(k) => {
                                keys.push(k);
                            }
                            // A reset rebuilds the whole map: answer nothing so the
                            // caller falls back to a full scan, as it did before.
                            horizon_client::chunk_map::ChunkMembershipDelta::Reset => return None,
                        }
                    }
                    Some(keys)
                });
            if let Some(keys) = p_touched {
                let mut seen = HashSet::with_capacity(keys.len());
                for (cx, cz) in keys {
                    if seen.insert((cx, cz))
                        && let Some(chunk) = parked.world.chunks.get(&(cx, cz))
                    {
                        self.observe_chunk_parked(game, dim, parked, cx, cz, chunk, tick);
                    }
                }
            } else {
                for (&(cx, cz), chunk) in parked.world.chunks.iter() {
                    self.observe_chunk_parked(game, dim, parked, cx, cz, chunk, tick);
                }
            }
            self.touch_cursors
                .insert(dim, parked.world.chunks.membership_revision());
        }
    }

    pub fn on_chunk_unloaded(
        &mut self,
        game: &Game<'_>,
        dim: Dim,
        cx: i32,
        cz: i32,
        tick: i64,
    ) {
        self.scan_regions(&game.world_root, tick);
        let key = (dim, cx, cz);
        let was_modified = self.last_modified_tick.contains_key(&key);
        if !was_modified {
            self.baselines.remove(&key);
            self.last_seen_chunks.remove(&key);
            return;
        }
        self.unloaded_set.insert(key);
        let mod_tick = self.last_modified_tick.get(&key).copied().unwrap_or(tick);
        if let Some(last_chunk) = self.last_seen_chunks.remove(&key) {
            let (block_entities, block_names, entities) = if game.dim == dim {
                let (bes, names) = Self::collect_chunk_bes(&game.world, cx, cz);
                let ents = capture_chunk_entities_active(game, cx, cz);
                (bes, names, ents)
            } else if let Some(parked) = game.levels.parked.get(&dim) {
                let (bes, names) = Self::collect_chunk_bes(&parked.world, cx, cz);
                let ents = capture_chunk_entities_parked(game, parked, cx, cz);
                (bes, names, ents)
            } else {
                (Vec::new(), Vec::new(), UnloadedChunkEntities::default())
            };
            let hist = self.history.entry(key).or_default();
            if hist.last().is_none_or(|e| e.tick < mod_tick) {
                hist.push(ChunkHistoryEntry {
                    tick: mod_tick,
                    chunk: last_chunk,
                    block_entities,
                    block_names,
                    entities,
                });
            }
        }
    }

    pub fn build_unloaded_restores(
        &mut self,
        game: &Game<'_>,
        target_tick: i64,
    ) -> (Vec<UnloadedChunkRestore>, Vec<PathBuf>) {
        self.scan_regions(&game.world_root, game.world.game_time);
        let mut restores = Vec::new();
        for (&key, hist) in &self.history {
            let modified_after = hist.iter().any(|e| e.tick > target_tick);
            if !modified_after {
                continue;
            }
            let (dim, cx, cz) = key;
            let is_loaded_now = if game.dim == dim {
                game.world.chunks.contains_key(&(cx, cz))
            } else {
                game.levels
                    .parked
                    .get(&dim)
                    .is_some_and(|p| p.world.chunks.contains_key(&(cx, cz)))
            };
            if is_loaded_now {
                continue;
            }
            let at_target = hist
                .iter()
                .rev()
                .find(|e| e.tick <= target_tick)
                .map(|e| {
                    (
                        Arc::clone(&e.chunk),
                        e.block_entities.clone(),
                        e.block_names.clone(),
                        e.entities.clone(),
                    )
                })
                .or_else(|| {
                    self.baselines.get(&key).map(|b| {
                        (
                            Arc::clone(&b.chunk),
                            b.block_entities.clone(),
                            b.block_names.clone(),
                            b.entities.clone(),
                        )
                    })
                });
            if let Some((chunk, block_entities, block_names, entities)) = at_target {
                restores.push(UnloadedChunkRestore {
                    dim,
                    pos: (cx, cz),
                    chunk: Some(chunk),
                    block_entities,
                    block_names,
                    entities,
                });
            }
        }
        let mut future_regions = Vec::new();
        for (path, &first_seen) in &self.region_first_seen {
            if first_seen > target_tick && path.is_file() {
                future_regions.push(path.clone());
            }
        }
        (restores, future_regions)
    }

    pub fn evict_before(&mut self, min_tick: i64) {
        for hist in self.history.values_mut() {
            if let Some(pos) = hist.iter().rposition(|e| e.tick <= min_tick) {
                if pos > 0 {
                    hist.drain(0..pos);
                }
            }
        }
        self.history.retain(|_, v| !v.is_empty());
        self.last_modified_tick.retain(|_, &mut t| t >= min_tick);
    }

    pub fn truncate_after(&mut self, max_tick: i64) {
        for hist in self.history.values_mut() {
            hist.retain(|e| e.tick <= max_tick);
        }
        self.history.retain(|_, v| !v.is_empty());
        self.last_modified_tick.retain(|_, &mut t| t <= max_tick);
        self.region_first_seen.retain(|_, &mut t| t <= max_tick);
        self.touch_cursors.clear();
    }
}

fn mob_unchanged(live: &super::super::Mob, prev: &super::super::Mob) -> bool {
    live.id == prev.id
        && live.removed == prev.removed
        && live.age == prev.age
        && live.position == prev.position
        && live.previous == prev.previous
        && live.velocity == prev.velocity
        && live.yaw.to_bits() == prev.yaw.to_bits()
        && live.body_yaw.to_bits() == prev.body_yaw.to_bits()
        && live.head_yaw.to_bits() == prev.head_yaw.to_bits()
        && live.head_pitch.to_bits() == prev.head_pitch.to_bits()
        && live.health.to_bits() == prev.health.to_bits()
        && live.hurt_time == prev.hurt_time
        && live.invulnerable == prev.invulnerable
        && live.death_time == prev.death_time
        && live.swell == prev.swell
        && live.ambient_timer == prev.ambient_timer
        // 1.21.7: LegacyRandom's cached gaussian is not readable (the
        // capture stores None for it); only the state is comparable.
        && live.random.state() == prev.random.state()
        && live.limb_position.to_bits() == prev.limb_position.to_bits()
        && live.limb_speed.to_bits() == prev.limb_speed.to_bits()
        && live.anim.attack_anim.to_bits() == prev.anim.attack_anim.to_bits()
        && live.extra.anger == prev.extra.anger
        && live.extra.anger_end == prev.extra.anger_end
        && live.extra.counter == prev.extra.counter
        && live.extra.counter2 == prev.extra.counter2
        && live.extra.anim_ticks == prev.extra.anim_ticks
        && live.extra.egg_time == prev.extra.egg_time
        && live.extra.flag == prev.extra.flag
        && live.extra.flag2 == prev.extra.flag2
        && live.extra.sheared == prev.extra.sheared
        && live.extra.color == prev.extra.color
        && live.extra.size == prev.extra.size
        && live.extra.mount == prev.extra.mount
        && live.extra.rider == prev.extra.rider
        && live.extra.leader == prev.extra.leader
        && live.ai.aggressive == prev.ai.aggressive
}

fn chunk_ticks_eq(live: Option<&ChunkTicks>, cached: &ChunkTicks) -> bool {
    match live {
        None => cached.count() == 0,
        Some(t) => t.count() == cached.count() && t.queued() == cached.queued(),
    }
}

#[derive(Clone)]
struct CowGuestRecord {
    uuid: u128,
    dimension: Arc<str>,
    position: [f64; 3],
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    head_yaw: f32,
    on_ground: bool,
    ground: horizon_world::ground_support::GroundState,
    game_mode: i32,
    previous_game_mode: Option<i32>,
    flying: bool,
    flying_speed: f32,
    allow_flight: bool,
    sprinting: bool,
    sneaking: bool,
    fall_flying: bool,
    sleeping: bool,
    shoulders: [Option<i32>; 2],
    living_flags: i8,
    stuck: (i32, i32),
    bed: Option<[i32; 3]>,
    sleep_timer: u32,
    vehicle: Option<u32>,
    vehicle_order: u64,
    vehicle_good: Option<[f64; 3]>,
    spawn: Option<[f64; 3]>,
    respawn_elsewhere: Option<(String, [i32; 3], f32, bool)>,
    last_death: Option<(String, [i32; 3])>,
    health: f32,
    absorption: f32,
    food: i32,
    saturation: f32,
    exhaustion: f32,
    food_timer: i32,
    fire_ticks: i32,
    air: i32,
    ticks_frozen: i32,
    fall_distance: f64,
    xp_level: i32,
    xp_progress: f32,
    xp_total: i32,
    xp_seed: i32,
    inventory: Arc<Vec<Option<ItemStack>>>,
    armor: Arc<[Option<ItemStack>; 4]>,
    offhand: Arc<Option<ItemStack>>,
    carried: Arc<Option<ItemStack>>,
    ender_items: Arc<Vec<Option<ItemStack>>>,
    selected: usize,
    craft_grid: Arc<[Option<ItemStack>; 4]>,
    craft_result: Arc<Option<ItemStack>>,
    effects: Arc<Vec<horizon_client::effects::EffectInstance>>,
    effects_tick_count: i32,
    effects_changes: u32,
    shield_cooldown: u32,
    cooldowns: Arc<horizon_client::cooldowns::Cooldowns>,
    recipe_book: Arc<horizon_client::recipe_book::Settings>,
    advancements: Arc<horizon_client::advancements::Progress>,
    stats: Arc<BTreeMap<String, BTreeMap<String, i32>>>,
    seen_credits: bool,
    post_effects: Arc<Vec<String>>,
    attachments: Arc<horizon_world::attachments::Attachments>,
    saved: Arc<Option<Tag>>,
    hook: Option<HookSnapshot>,
    motion: Option<Arc<horizon_client::motion::PlayerMotion>>,
}

impl CowGuestRecord {
    fn to_guest_snapshot(&self, game_time: i64) -> GuestSnapshot {
        let motion = self.motion.as_ref().map(|m_arc| {
            let mut m = (**m_arc).clone();
            let pos = Vec3::new(self.position[0], self.position[1], self.position[2]);
            m.position = pos;
            m.old_position = pos;
            m.velocity = self.velocity;
            m.yaw = self.yaw;
            m.head_yaw = self.head_yaw;
            m.pitch = self.pitch;
            m.ground = self.ground;
            m.fall_distance = self.fall_distance;
            let _ = m.set_sprinting(self.sprinting);
            m.shift_key_down = self.sneaking;
            m.local_crouching = self.sneaking;
            m.fall_flying = self.fall_flying;
            m.sleeping = self.sleeping;
            m.fire_ticks = self.fire_ticks;
            m.air = self.air;
            m.ticks_frozen = self.ticks_frozen;
            let _ = m.set_health(self.health.max(1.0), false);
            let _ = m.internal_set_absorption(self.absorption);
            m.health.food.food = self.food;
            m.health.food.saturation = self.saturation;
            m.health.food.exhaustion = self.exhaustion;
            m.health.food.timer = self.food_timer;
            m.health.game_time = game_time;
            m.invulnerable = self.game_mode == 1 || self.game_mode == 3;
            m.may_fly = m.invulnerable || self.allow_flight;
            m.spectator = self.game_mode == 3;
            m.flying = self.flying;
            m.flying_speed = self.flying_speed;
            m
        });
        GuestSnapshot {
            uuid: self.uuid,
            dimension: self.dimension.to_string(),
            position: self.position,
            velocity: self.velocity,
            yaw: self.yaw,
            pitch: self.pitch,
            head_yaw: self.head_yaw,
            on_ground: self.on_ground,
            ground: self.ground,
            game_mode: self.game_mode,
            previous_game_mode: self.previous_game_mode,
            flying: self.flying,
            flying_speed: self.flying_speed,
            allow_flight: self.allow_flight,
            sprinting: self.sprinting,
            sneaking: self.sneaking,
            fall_flying: self.fall_flying,
            sleeping: self.sleeping,
            shoulders: self.shoulders,
            living_flags: self.living_flags,
            stuck: self.stuck,
            bed: self.bed,
            sleep_timer: self.sleep_timer,
            vehicle: self.vehicle,
            vehicle_order: self.vehicle_order,
            vehicle_good: self.vehicle_good,
            spawn: self.spawn,
            respawn_elsewhere: self.respawn_elsewhere.clone(),
            last_death: self.last_death.clone(),
            health: self.health,
            absorption: self.absorption,
            food: self.food,
            saturation: self.saturation,
            exhaustion: self.exhaustion,
            food_timer: self.food_timer,
            fire_ticks: self.fire_ticks,
            air: self.air,
            ticks_frozen: self.ticks_frozen,
            fall_distance: self.fall_distance,
            xp_level: self.xp_level,
            xp_progress: self.xp_progress,
            xp_total: self.xp_total,
            xp_seed: self.xp_seed,
            inventory: (*self.inventory).clone(),
            armor: (*self.armor).clone(),
            offhand: (*self.offhand).clone(),
            carried: (*self.carried).clone(),
            ender_items: (*self.ender_items).clone(),
            selected: self.selected,
            craft_grid: (*self.craft_grid).clone(),
            craft_result: (*self.craft_result).clone(),
            effects: (*self.effects).clone(),
            effects_tick_count: self.effects_tick_count,
            effects_changes: self.effects_changes,
            shield_cooldown: self.shield_cooldown,
            cooldowns: (*self.cooldowns).clone(),
            recipe_book: (*self.recipe_book).clone(),
            advancements: (*self.advancements).clone(),
            stats: (*self.stats).clone(),
            seen_credits: self.seen_credits,
            post_effects: (*self.post_effects).clone(),
            attachments: (*self.attachments).clone(),
            saved: (*self.saved).clone(),
            hook: self.hook.clone(),
            motion,
        }
    }
}

#[derive(Default)]
struct CowGuestPrev {
    dimension: Option<Arc<str>>,
    inventory: Option<Arc<Vec<Option<ItemStack>>>>,
    armor: Option<Arc<[Option<ItemStack>; 4]>>,
    offhand: Option<Arc<Option<ItemStack>>>,
    carried: Option<Arc<Option<ItemStack>>>,
    ender_items: Option<Arc<Vec<Option<ItemStack>>>>,
    craft_grid: Option<Arc<[Option<ItemStack>; 4]>>,
    craft_result: Option<Arc<Option<ItemStack>>>,
    advancements: Option<Arc<horizon_client::advancements::Progress>>,
    stats: Option<Arc<BTreeMap<String, BTreeMap<String, i32>>>>,
    post_effects: Option<Arc<Vec<String>>>,
    saved: Option<Arc<Option<Tag>>>,
    attachments: Option<Arc<horizon_world::attachments::Attachments>>,
    recipe_book: Option<Arc<horizon_client::recipe_book::Settings>>,
    motion: Option<Arc<horizon_client::motion::PlayerMotion>>,
}

fn cow_capture_guests(
    game: &Game<'_>,
    prev_map: &mut HashMap<u128, CowGuestPrev>,
    force_full: bool,
) -> (Vec<CowGuestRecord>, Vec<u128>) {
    let (raw_guests, online) = capture_guests_snapshot(game);
    let mut out = Vec::with_capacity(raw_guests.len());
    for (uuid, g) in raw_guests {
        let p = prev_map.entry(uuid).or_default();
        let dimension = if let Some(prev) = &p.dimension
            && &**prev == g.dimension.as_str()
        {
            Arc::clone(prev)
        } else {
            let arc: Arc<str> = Arc::from(g.dimension.as_str());
            p.dimension = Some(Arc::clone(&arc));
            arc
        };
        let inventory = if let Some(prev) = &p.inventory
            && **prev == g.inventory
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.inventory);
            p.inventory = Some(Arc::clone(&arc));
            arc
        };
        let armor = if let Some(prev) = &p.armor
            && **prev == g.armor
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.armor);
            p.armor = Some(Arc::clone(&arc));
            arc
        };
        let offhand = if let Some(prev) = &p.offhand
            && **prev == g.offhand
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.offhand);
            p.offhand = Some(Arc::clone(&arc));
            arc
        };
        let carried = if let Some(prev) = &p.carried
            && **prev == g.carried
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.carried);
            p.carried = Some(Arc::clone(&arc));
            arc
        };
        let ender_items = if let Some(prev) = &p.ender_items
            && **prev == g.ender_items
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.ender_items);
            p.ender_items = Some(Arc::clone(&arc));
            arc
        };
        let craft_grid = if let Some(prev) = &p.craft_grid
            && **prev == g.craft_grid
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.craft_grid);
            p.craft_grid = Some(Arc::clone(&arc));
            arc
        };
        let craft_result = if let Some(prev) = &p.craft_result
            && **prev == g.craft_result
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.craft_result);
            p.craft_result = Some(Arc::clone(&arc));
            arc
        };
        let advancements = if let Some(prev) = &p.advancements
            && prev.criteria == g.advancements.criteria
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.advancements);
            p.advancements = Some(Arc::clone(&arc));
            arc
        };
        let stats = if let Some(prev) = &p.stats
            && **prev == g.stats
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.stats);
            p.stats = Some(Arc::clone(&arc));
            arc
        };
        let post_effects = if let Some(prev) = &p.post_effects
            && **prev == g.post_effects
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.post_effects);
            p.post_effects = Some(Arc::clone(&arc));
            arc
        };
        let saved = if let Some(prev) = &p.saved
            && **prev == g.saved
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.saved);
            p.saved = Some(Arc::clone(&arc));
            arc
        };
        let attachments = if !force_full
            && let Some(prev) = &p.attachments
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.attachments);
            p.attachments = Some(Arc::clone(&arc));
            arc
        };
        let recipe_book = if !force_full
            && let Some(prev) = &p.recipe_book
            && prev.open == g.recipe_book.open
            && prev.filtering == g.recipe_book.filtering
        {
            Arc::clone(prev)
        } else {
            let arc = Arc::new(g.recipe_book);
            p.recipe_book = Some(Arc::clone(&arc));
            arc
        };
        let motion = if force_full || p.motion.is_none() {
            let arc = g.motion.map(Arc::new);
            p.motion = arc.clone();
            arc
        } else {
            p.motion.clone()
        };
        out.push(CowGuestRecord {
            uuid: g.uuid,
            dimension,
            position: g.position,
            velocity: g.velocity,
            yaw: g.yaw,
            pitch: g.pitch,
            head_yaw: g.head_yaw,
            on_ground: g.on_ground,
            ground: g.ground,
            game_mode: g.game_mode,
            previous_game_mode: g.previous_game_mode,
            flying: g.flying,
            flying_speed: g.flying_speed,
            allow_flight: g.allow_flight,
            sprinting: g.sprinting,
            sneaking: g.sneaking,
            fall_flying: g.fall_flying,
            sleeping: g.sleeping,
            shoulders: g.shoulders,
            living_flags: g.living_flags,
            stuck: g.stuck,
            bed: g.bed,
            sleep_timer: g.sleep_timer,
            vehicle: g.vehicle,
            vehicle_order: g.vehicle_order,
            vehicle_good: g.vehicle_good,
            spawn: g.spawn,
            respawn_elsewhere: g.respawn_elsewhere,
            last_death: g.last_death,
            health: g.health,
            absorption: g.absorption,
            food: g.food,
            saturation: g.saturation,
            exhaustion: g.exhaustion,
            food_timer: g.food_timer,
            fire_ticks: g.fire_ticks,
            air: g.air,
            ticks_frozen: g.ticks_frozen,
            fall_distance: g.fall_distance,
            xp_level: g.xp_level,
            xp_progress: g.xp_progress,
            xp_total: g.xp_total,
            xp_seed: g.xp_seed,
            inventory,
            armor,
            offhand,
            carried,
            ender_items,
            selected: g.selected,
            craft_grid,
            craft_result,
            effects: Arc::new(g.effects),
            effects_tick_count: g.effects_tick_count,
            effects_changes: g.effects_changes,
            shield_cooldown: g.shield_cooldown,
            cooldowns: Arc::new(g.cooldowns),
            recipe_book,
            advancements,
            stats,
            seen_credits: g.seen_credits,
            post_effects,
            attachments,
            saved,
            hook: g.hook,
            motion,
        });
    }
    (out, online)
}

#[derive(Clone)]
struct CowLevelRecord {
    chunk_changes: Vec<((i32, i32), Option<Arc<Chunk>>)>,
    be_changes: Vec<((i32, i32, i32), Option<Arc<BlockEntity>>)>,
    block_names: Arc<FxHashMap<(i32, i32, i32), Tag>>,
    be_attachments: Arc<Vec<((i32, i32, i32), Attachments)>>,
    world_attachments: Arc<Attachments>,
    chest_openers: Arc<Vec<((i32, i32, i32), (i32, f64))>>,
    border: Arc<WorldBorder>,
    shulker_anims: Arc<Vec<([i32; 3], horizon_client::block_entity_anim::Shulker)>>,
    gateway_anims: Arc<Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)>>,
    fangs: Arc<Vec<super::super::fangs::Fangs>>,
    ominous_spawners: Arc<Vec<(u32, Tag)>>,
    portals_entities: Arc<HashMap<u32, horizon_client::nether_portal::PortalState>>,
    lectern_pulses: Arc<Vec<((i32, i32, i32), i32)>>,
    lid_openers: Arc<HashMap<(i32, i32, i32), i32>>,
    inhabited_changes: Vec<((i32, i32), Option<i64>)>,
    end_clock: i64,
    random: LegacyRandom,
    forced_chunks: Arc<HashSet<(i32, i32)>>,
    chunk_tick_changes: Vec<((i32, i32), Option<Arc<(ChunkTicks, ChunkTicks)>>)>,
    random_tick_value: i32,
    comparator_outputs: Arc<HashMap<BlockPos, i32>>,
    torch_toggles: Arc<Vec<(BlockPos, i64)>>,
    moving_pistons: Arc<Vec<(BlockPos, MovingPiston)>>,
    piston_pushes: Arc<Vec<(BlockPos, MovingPiston, f32)>>,
    block_events: Arc<Vec<BlockEventData>>,
    hoppers: Arc<HashMap<(i32, i32, i32), super::super::machines::HopperState>>,
    mob_changes: Vec<(u32, Option<Arc<super::super::Mob>>)>,
    mob_order_changed: Option<Arc<Vec<u32>>>,
    dropped: Arc<horizon_client::join_seq::JoinList<super::super::ItemEntity>>,
    orbs: Arc<horizon_client::join_seq::JoinList<super::super::ExperienceOrb>>,
    projectiles:
        Arc<horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>>,
    boats: Arc<horizon_client::join_seq::JoinList<crate::game::boats::Boat>>,
    carts: Arc<horizon_client::join_seq::JoinList<crate::game::minecarts::Minecart>>,
    tnts: Arc<horizon_client::join_seq::JoinList<crate::game::tnt::PrimedTnt>>,
    falling: Arc<horizon_client::join_seq::JoinList<super::super::FallingBlock>>,
    paintings: Arc<Vec<horizon_client::entities::Painting>>,
    item_frames: Arc<Vec<horizon_client::entities::ItemFrame>>,
    armor_stands: Arc<horizon_client::join_seq::JoinList<horizon_client::entities::ArmorStand>>,
    cushions: Arc<Vec<horizon_client::entities::Cushion>>,
    others: Arc<Vec<super::super::commands::OtherEntity>>,
    crystals: Arc<Vec<super::super::dragon::Crystal>>,
    dragon: Option<Arc<DragonSnapshot>>,
    tridents: Arc<Vec<TridentSnapshot>>,
    rockets: Arc<Vec<RocketSnapshot>>,
    breath_clouds: Arc<Vec<BreathSnapshot>>,
    thrown_potions: Arc<ThrownPotionsSnapshot>,
    knot_ids: Arc<HashMap<[i32; 3], u32>>,
    persist_uuid_changes: Vec<(u32, Option<[i32; 4]>)>,
    persist_raw_changes: Vec<(u32, Option<Arc<Tag>>)>,
    persist_passenger_slots: Arc<HashMap<u32, Vec<super::super::persist::PassengerSlot>>>,
    raids_mem: Option<Arc<Raids>>,
    last_hurt_by_player: Arc<HashMap<u32, snapshots::PlayerCredit>>,
    love_cause: Arc<HashMap<u32, Option<u32>>>,
}

#[derive(Clone)]
struct ServerTickRecord {
    anchor_ids: Arc<HashSet<u128>>,
    policy: RollbackPolicy,
    game_time: i64,
    day_time: i64,
    weather: Weather,
    health_rules: HealthRules,
    rules: Arc<GameRules>,
    border: Arc<WorldBorder>,
    bossbars: Arc<Tag>,
    sculk_tracker: WardenSpawnTracker,
    sculk_darkness: (f32, f32),
    fight_tag: Arc<Option<Tag>>,
    trader_tag: Arc<Option<Tag>>,
    rand_sequences: Arc<horizon_client::random_sequences::RandomSequences>,
    difficulty: u8,
    difficulty_locked: bool,
    clock_rate: f32,
    clock_frozen: bool,
    time_rate: f32,
    time_partial: f32,
    time_paused: bool,
    command_clocks: Arc<BTreeMap<String, (i64, super::super::chat::WorldClock)>>,
    world_spawn: Option<[i32; 3]>,
    world_spawn_angle: [f32; 2],
    next_entity: u32,
    ticked_entities_through: u32,
    ordered_announced: horizon_client::join_seq::JoinSeq,
    cat_tick: i32,
    phantom_tick: i32,
    player_extra: Arc<Option<Tag>>,
    shoulder_time: Arc<HashMap<[i32; 4], i64>>,
    fangs: Arc<Vec<super::super::fangs::Fangs>>,
    ominous_spawners: Arc<Vec<(u32, Tag)>>,
    portals_entities: Arc<HashMap<u32, horizon_client::nether_portal::PortalState>>,
    end_gateway_cooldowns: Arc<HashMap<u32, i32>>,
    lectern_pulses: Arc<Vec<((i32, i32, i32), i32)>>,
    player_beds: Arc<Vec<(Dim, [i32; 3])>>,
    sleep_seen: (i64, i64),
    lead_killers: Arc<HashMap<u32, (u128, Dim)>>,
    lid_openers: Arc<HashMap<(i32, i32, i32), i32>>,
    entity_attachments: Arc<FxHashMap<u32, Attachments>>,
    player_attachments: Arc<horizon_world::attachments::Attachments>,
    guest_attachments: Arc<HashMap<u128, Attachments>>,
    scheduled_events: Arc<Vec<super::super::functions::Scheduled>>,
    scoreboard: Arc<Scoreboard>,
    command_storage: Arc<CommandStorage>,
    stopwatches_elapsed: Arc<BTreeMap<String, i64>>,
    cmd_post_effects: Arc<Vec<String>>,
    guests: Vec<CowGuestRecord>,
    levels: Vec<(Dim, CowLevelRecord)>,
    mob_players: Arc<FxHashMap<u32, u32>>,
    client_using: Option<(usize, u32)>,
    client_use_duration: i32,
    client_crossbow_sounds: [bool; 2],
}

struct ServerSegment {
    seg_id: u64,
    branch_id: u32,
    parent_seg_id: u64,
    is_keyframe: bool,
    start_tick: i64,
    end_tick: i64,
    sealed_mob_patches: Option<RrtlBlob>,
    dim_table: Vec<Dim>,
    header_chunks: HashMap<Dim, Arc<FxHashMap<(i32, i32), Arc<Chunk>>>>,
    header_chunk_ticks: HashMap<Dim, Arc<HashMap<(i32, i32), Arc<(ChunkTicks, ChunkTicks)>>>>,
    header_block_entities: HashMap<Dim, Arc<HashMap<(i32, i32, i32), Arc<BlockEntity>>>>,
    header_mobs: HashMap<Dim, Vec<Arc<super::super::Mob>>>,
    header_persist_raw: HashMap<Dim, Arc<HashMap<u32, Arc<Tag>>>>,
    header_persist_uuids: HashMap<Dim, Arc<HashMap<u32, [i32; 4]>>>,
    header_inhabited: HashMap<Dim, Arc<FxHashMap<(i32, i32), i64>>>,
    ticks: Vec<ServerTickRecord>,
}

impl ServerSegment {
    fn seal_mobs_to_rrtl(&mut self, known_by_dim: &mut HashMap<Dim, HashSet<u32>>) {
        if self.sealed_mob_patches.is_some() {
            return;
        }
        if self.is_keyframe {
            known_by_dim.clear();
            for (&dim, list) in &self.header_mobs {
                let set = list.iter().map(|m| m.id).collect();
                known_by_dim.insert(dim, set);
            }
        }
        let mut dim_table: Vec<Dim> = Vec::new();
        let mut batches: Vec<(u16, u16, Vec<MobCompactPatch>)> = Vec::new();
        for (t_idx, rec) in self.ticks.iter_mut().enumerate() {
            for (dim, lrec) in &mut rec.levels {
                let d_idx = match dim_table.iter().position(|d| d == dim) {
                    Some(i) => i as u16,
                    None => {
                        let i = dim_table.len() as u16;
                        dim_table.push(*dim);
                        i
                    }
                };
                let known = known_by_dim.entry(*dim).or_default();
                let mut kept_changes = Vec::new();
                let mut tick_patches = Vec::new();
                for (id, opt) in std::mem::take(&mut lrec.mob_changes) {
                    match opt {
                        None => {
                            known.remove(&id);
                            kept_changes.push((id, None));
                        }
                        Some(m) => {
                            if known.insert(id) {
                                kept_changes.push((id, Some(m)));
                            } else {
                                tick_patches.push(MobCompactPatch::from_mob(&m));
                            }
                        }
                    }
                }
                lrec.mob_changes = kept_changes;
                if !tick_patches.is_empty() {
                    batches.push((t_idx as u16, d_idx, tick_patches));
                }
            }
        }
        self.dim_table = dim_table;
        self.sealed_mob_patches = Some(encode_mob_patch_batches_rrtl(&batches));
    }
}

#[derive(Default)]
struct CowLevelPrev {
    chunk_touch_cursor: Option<u64>,
    chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
    chunks_dirty_since_hdr: bool,
    chunks_hdr_arc: Option<Arc<FxHashMap<(i32, i32), Arc<Chunk>>>>,
    chunk_ticks: HashMap<(i32, i32), Arc<(ChunkTicks, ChunkTicks)>>,
    ticks_dirty_since_hdr: bool,
    ticks_hdr_arc: Option<Arc<HashMap<(i32, i32), Arc<(ChunkTicks, ChunkTicks)>>>>,
    block_entities: HashMap<(i32, i32, i32), Arc<BlockEntity>>,
    be_encoded_tags: FxHashMap<(i32, i32, i32), Tag>,
    be_dirty_since_hdr: bool,
    be_hdr_arc: Option<Arc<HashMap<(i32, i32, i32), Arc<BlockEntity>>>>,
    world_revision: u64,
    block_names: Option<Arc<FxHashMap<(i32, i32, i32), Tag>>>,
    be_attachments: Option<Arc<Vec<((i32, i32, i32), Attachments)>>>,
    world_attachments: Option<Arc<Attachments>>,
    border_tag: Option<Tag>,
    border: Option<Arc<WorldBorder>>,
    inhabited: FxHashMap<(i32, i32), i64>,
    inhabited_dirty_since_hdr: bool,
    inhabited_hdr_arc: Option<Arc<FxHashMap<(i32, i32), i64>>>,
    forced_chunks: Option<Arc<HashSet<(i32, i32)>>>,
    mobs: FxHashMap<u32, Arc<super::super::Mob>>,
    mob_order: Vec<u32>,
    dropped_stamp: Option<horizon_client::join_seq::ListStamp>,
    dropped: Option<Arc<horizon_client::join_seq::JoinList<super::super::ItemEntity>>>,
    orbs_stamp: Option<horizon_client::join_seq::ListStamp>,
    orbs: Option<Arc<horizon_client::join_seq::JoinList<super::super::ExperienceOrb>>>,
    tnts_stamp: Option<horizon_client::join_seq::ListStamp>,
    tnts: Option<Arc<horizon_client::join_seq::JoinList<crate::game::tnt::PrimedTnt>>>,
    proj_stamp: Option<horizon_client::join_seq::ListStamp>,
    projectiles:
        Option<Arc<horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>>>,
    boats_stamp: Option<horizon_client::join_seq::ListStamp>,
    boats: Option<Arc<horizon_client::join_seq::JoinList<crate::game::boats::Boat>>>,
    carts_stamp: Option<horizon_client::join_seq::ListStamp>,
    carts:
        Option<Arc<horizon_client::join_seq::JoinList<crate::game::minecarts::Minecart>>>,
    falling_stamp: Option<horizon_client::join_seq::ListStamp>,
    falling: Option<Arc<horizon_client::join_seq::JoinList<super::super::FallingBlock>>>,
    stands_stamp: Option<horizon_client::join_seq::ListStamp>,
    armor_stands: Option<Arc<horizon_client::join_seq::JoinList<horizon_client::entities::ArmorStand>>>,
    knot_ids: Option<Arc<HashMap<[i32; 3], u32>>>,
    persist_uuids: HashMap<u32, [i32; 4]>,
    persist_uuids_dirty: bool,
    persist_uuids_hdr_arc: Option<Arc<HashMap<u32, [i32; 4]>>>,
    persist_raw: HashMap<u32, Arc<Tag>>,
    persist_raw_dirty: bool,
    persist_raw_hdr_arc: Option<Arc<HashMap<u32, Arc<Tag>>>>,
    raids_mem: Option<Arc<Raids>>,
}

#[derive(Default)]
struct CowGlobalPrev {
    anchor_ids: Option<Arc<HashSet<u128>>>,
    border_tag: Option<Tag>,
    border: Option<Arc<WorldBorder>>,
    bossbars: Option<Arc<Tag>>,
    fight_tag: Option<Arc<Option<Tag>>>,
    trader_disk_loaded: bool,
    trader_tag: Option<Arc<Option<Tag>>>,
    scoreboard_tag: Option<Tag>,
    scoreboard: Option<Arc<Scoreboard>>,
    rand_seq_tag: Option<Tag>,
    rand_sequences: Option<Arc<horizon_client::random_sequences::RandomSequences>>,
    command_storage: Option<Arc<CommandStorage>>,
    stopwatches_elapsed: Option<Arc<BTreeMap<String, i64>>>,
    player_extra: Option<Arc<Option<Tag>>>,
    shoulder_time: Option<Arc<HashMap<[i32; 4], i64>>>,
    end_gateway_cooldowns: Option<Arc<HashMap<u32, i32>>>,
    player_beds: Option<Arc<Vec<(Dim, [i32; 3])>>>,
    lead_killers: Option<Arc<HashMap<u32, (u128, Dim)>>>,
    cmd_post_effects: Option<Arc<Vec<String>>>,
    mob_players: Option<Arc<FxHashMap<u32, u32>>>,
    player_attachments: Option<Arc<horizon_world::attachments::Attachments>>,
    guests: HashMap<u128, CowGuestPrev>,
    levels: HashMap<Dim, CowLevelPrev>,
}

fn empty_proj(
) -> Arc<horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>> {
    static E: OnceLock<
        Arc<horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>>,
    > = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_boats() -> Arc<horizon_client::join_seq::JoinList<crate::game::boats::Boat>> {
    static E: OnceLock<
        Arc<horizon_client::join_seq::JoinList<crate::game::boats::Boat>>,
    > = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_carts(
) -> Arc<horizon_client::join_seq::JoinList<crate::game::minecarts::Minecart>> {
    static E: OnceLock<
        Arc<horizon_client::join_seq::JoinList<crate::game::minecarts::Minecart>>,
    > = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_falling() -> Arc<horizon_client::join_seq::JoinList<super::super::FallingBlock>> {
    static E: OnceLock<Arc<horizon_client::join_seq::JoinList<super::super::FallingBlock>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_others(
) -> Arc<Vec<super::super::commands::OtherEntity>> {
    static E: OnceLock<
        Arc<Vec<super::super::commands::OtherEntity>>,
    > = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_fangs() -> Arc<Vec<super::super::fangs::Fangs>> {
    static E: OnceLock<
        Arc<Vec<super::super::fangs::Fangs>>,
    > = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Default::default())))
}

fn empty_tridents() -> Arc<Vec<TridentSnapshot>> {
    static E: OnceLock<Arc<Vec<TridentSnapshot>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_rockets() -> Arc<Vec<RocketSnapshot>> {
    static E: OnceLock<Arc<Vec<RocketSnapshot>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_breath() -> Arc<Vec<BreathSnapshot>> {
    static E: OnceLock<Arc<Vec<BreathSnapshot>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_thrown_potions() -> Arc<ThrownPotionsSnapshot> {
    static E: OnceLock<Arc<ThrownPotionsSnapshot>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(ThrownPotionsSnapshot::default())))
}

fn empty_ominous() -> Arc<Vec<(u32, Tag)>> {
    static E: OnceLock<Arc<Vec<(u32, Tag)>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_block_events() -> Arc<Vec<BlockEventData>> {
    static E: OnceLock<Arc<Vec<BlockEventData>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_moving_pistons() -> Arc<Vec<(BlockPos, MovingPiston)>> {
    static E: OnceLock<Arc<Vec<(BlockPos, MovingPiston)>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_piston_pushes() -> Arc<Vec<(BlockPos, MovingPiston, f32)>> {
    static E: OnceLock<Arc<Vec<(BlockPos, MovingPiston, f32)>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_torch_toggles() -> Arc<Vec<(BlockPos, i64)>> {
    static E: OnceLock<Arc<Vec<(BlockPos, i64)>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_comparators() -> Arc<HashMap<BlockPos, i32>> {
    static E: OnceLock<Arc<HashMap<BlockPos, i32>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_hoppers() -> Arc<HashMap<(i32, i32, i32), super::super::machines::HopperState>> {
    static E: OnceLock<Arc<HashMap<(i32, i32, i32), super::super::machines::HopperState>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_raids() -> Arc<Raids> {
    static E: OnceLock<Arc<Raids>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Raids::default())))
}

fn empty_chest_openers() -> Arc<Vec<((i32, i32, i32), (i32, f64))>> {
    static E: OnceLock<Arc<Vec<((i32, i32, i32), (i32, f64))>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_shulker_anims() -> Arc<Vec<([i32; 3], horizon_client::block_entity_anim::Shulker)>> {
    static E: OnceLock<Arc<Vec<([i32; 3], horizon_client::block_entity_anim::Shulker)>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_gateway_anims() -> Arc<Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)>> {
    static E: OnceLock<Arc<Vec<([i32; 3], horizon_client::block_entity_anim::EndGateway)>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_portals_entities() -> Arc<HashMap<u32, horizon_client::nether_portal::PortalState>> {
    static E: OnceLock<Arc<HashMap<u32, horizon_client::nether_portal::PortalState>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_lectern_pulses() -> Arc<Vec<((i32, i32, i32), i32)>> {
    static E: OnceLock<Arc<Vec<((i32, i32, i32), i32)>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_lid_openers() -> Arc<HashMap<(i32, i32, i32), i32>> {
    static E: OnceLock<Arc<HashMap<(i32, i32, i32), i32>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_passenger_slots() -> Arc<HashMap<u32, Vec<super::super::persist::PassengerSlot>>> {
    static E: OnceLock<Arc<HashMap<u32, Vec<super::super::persist::PassengerSlot>>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_hurt_by_player() -> Arc<HashMap<u32, snapshots::PlayerCredit>> {
    static E: OnceLock<Arc<HashMap<u32, snapshots::PlayerCredit>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_love_cause() -> Arc<HashMap<u32, Option<u32>>> {
    static E: OnceLock<Arc<HashMap<u32, Option<u32>>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn empty_command_clocks() -> Arc<BTreeMap<String, (i64, super::super::chat::WorldClock)>> {
    static E: OnceLock<Arc<BTreeMap<String, (i64, super::super::chat::WorldClock)>>> =
        OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(BTreeMap::new())))
}

fn empty_scheduled() -> Arc<Vec<super::super::functions::Scheduled>> {
    static E: OnceLock<Arc<Vec<super::super::functions::Scheduled>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(Vec::new())))
}

fn empty_entity_attachments() -> Arc<FxHashMap<u32, Attachments>> {
    static E: OnceLock<Arc<FxHashMap<u32, Attachments>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(FxHashMap::default())))
}

fn empty_guest_attachments() -> Arc<HashMap<u128, Attachments>> {
    static E: OnceLock<Arc<HashMap<u128, Attachments>>> = OnceLock::new();
    Arc::clone(E.get_or_init(|| Arc::new(HashMap::new())))
}

fn diff_chunks_via_touch(
    world: &horizon_client::world::World,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<((i32, i32), Option<Arc<Chunk>>)> {
    let mut changes = Vec::new();
    let touched_opt: Option<Vec<(i32, i32)>> = prev
        .chunk_touch_cursor
        .and_then(|c| {
            let mut keys = Vec::new();
            for (_, d) in world.chunks.deltas_since(c)? {
                match d {
                    horizon_client::chunk_map::ChunkMembershipDelta::Added(k)
                    | horizon_client::chunk_map::ChunkMembershipDelta::Removed(k) => {
                        keys.push(k);
                    }
                    // A reset rebuilds the whole map: answer nothing so the
                    // caller falls back to a full scan, as it did before.
                    horizon_client::chunk_map::ChunkMembershipDelta::Reset => return None,
                }
            }
            Some(keys)
        });
    if let Some(keys) = touched_opt {
        let mut seen = HashSet::with_capacity(keys.len());
        for pos in keys {
            if !seen.insert(pos) {
                continue;
            }
            match world.chunks.get(&pos) {
                Some(live_chunk) => {
                    let same = prev.chunks.get(&pos).is_some_and(|p| Arc::ptr_eq(p, live_chunk));
                    if !same {
                        let c = Arc::clone(live_chunk);
                        prev.chunks.insert(pos, Arc::clone(&c));
                        prev.chunks_dirty_since_hdr = true;
                        if !force_full {
                            changes.push((pos, Some(c)));
                        }
                    }
                }
                None => {
                    if prev.chunks.remove(&pos).is_some() {
                        prev.chunks_dirty_since_hdr = true;
                        if !force_full {
                            changes.push((pos, None));
                        }
                    }
                }
            }
        }
    } else {
        for (&pos, live_chunk) in world.chunks.iter() {
            let same = prev.chunks.get(&pos).is_some_and(|p| Arc::ptr_eq(p, live_chunk));
            if !same {
                let c = Arc::clone(live_chunk);
                prev.chunks.insert(pos, Arc::clone(&c));
                prev.chunks_dirty_since_hdr = true;
                if !force_full {
                    changes.push((pos, Some(c)));
                }
            }
        }
        let mut removed = Vec::new();
        for &pos in prev.chunks.keys() {
            if !world.chunks.contains_key(&pos) {
                removed.push(pos);
            }
        }
        for pos in removed {
            prev.chunks.remove(&pos);
            prev.chunks_dirty_since_hdr = true;
            if !force_full {
                changes.push((pos, None));
            }
        }
    }
    prev.chunk_touch_cursor = Some(world.chunks.membership_revision());
    changes
}

fn diff_chunk_ticks_cow(
    live_chunks: &FxHashMap<(i32, i32), Arc<Chunk>>,
    block_ticks: &Ticks,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<((i32, i32), Option<Arc<(ChunkTicks, ChunkTicks)>>)> {
    let mut changes = Vec::new();
    for &(cx, cz) in live_chunks.keys() {
        let cpos = ChunkPos::new(cx, cz);
        let b = block_ticks.blocks.chunk(cpos);
        let f = block_ticks.fluids.chunk(cpos);
        let non_empty =
            b.is_some_and(|t| t.count() > 0) || f.is_some_and(|t| t.count() > 0);
        if non_empty {
            let unchanged = prev
                .chunk_ticks
                .get(&(cx, cz))
                .is_some_and(|p| chunk_ticks_eq(b, &p.0) && chunk_ticks_eq(f, &p.1));
            if !unchanged {
                let arc = Arc::new((
                    b.cloned().unwrap_or_default(),
                    f.cloned().unwrap_or_default(),
                ));
                prev.chunk_ticks.insert((cx, cz), Arc::clone(&arc));
                prev.ticks_dirty_since_hdr = true;
                if !force_full {
                    changes.push(((cx, cz), Some(arc)));
                }
            }
        } else if prev.chunk_ticks.remove(&(cx, cz)).is_some() {
            prev.ticks_dirty_since_hdr = true;
            if !force_full {
                changes.push(((cx, cz), None));
            }
        }
    }
    let mut unloaded_keys = Vec::new();
    for &k in prev.chunk_ticks.keys() {
        if !live_chunks.contains_key(&k) {
            unloaded_keys.push(k);
        }
    }
    for k in unloaded_keys {
        prev.chunk_ticks.remove(&k);
        prev.ticks_dirty_since_hdr = true;
        if !force_full {
            changes.push((k, None));
        }
    }
    changes
}

fn diff_mobs_cow(
    live_mobs: &horizon_client::join_seq::JoinList<super::super::Mob>,
    prev_mobs: &mut FxHashMap<u32, Arc<super::super::Mob>>,
    prev_order: &mut Vec<u32>,
    force_full: bool,
) -> (Vec<(u32, Option<Arc<super::super::Mob>>)>, Option<Arc<Vec<u32>>>) {
    let mut changes = Vec::new();
    let mut new_order = Vec::with_capacity(live_mobs.len());
    let mut seen = HashSet::with_capacity(live_mobs.len());
    for m in live_mobs.iter() {
        seen.insert(m.id);
        new_order.push(m.id);
        let unchanged = prev_mobs.get(&m.id).is_some_and(|p| mob_unchanged(m, p));
        if !unchanged {
            let arc = Arc::new(m.clone());
            prev_mobs.insert(m.id, Arc::clone(&arc));
            if !force_full {
                changes.push((m.id, Some(arc)));
            }
        }
    }
    let mut removed_ids = Vec::new();
    for &id in prev_mobs.keys() {
        if !seen.contains(&id) {
            removed_ids.push(id);
        }
    }
    for id in removed_ids {
        prev_mobs.remove(&id);
        if !force_full {
            changes.push((id, None));
        }
    }
    let order_changed = if !force_full && *prev_order != new_order {
        *prev_order = new_order;
        Some(Arc::new(prev_order.clone()))
    } else {
        if *prev_order != new_order {
            *prev_order = new_order;
        }
        None
    };
    (changes, order_changed)
}

fn diff_block_entities_native_cow(
    game: &Game<'_>,
    world: &horizon_client::world::World,
    hoppers: &HashMap<(i32, i32, i32), super::super::machines::HopperState>,
    lid_openers: &HashMap<(i32, i32, i32), i32>,
    chunk_changes: &[((i32, i32), Option<Arc<Chunk>>)],
    player_chunks: &[(i32, i32)],
    any_menu_open: bool,
    is_active_dim: bool,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<((i32, i32, i32), Option<Arc<BlockEntity>>)> {
    let mut changes = Vec::new();

    if prev.block_entities.is_empty() && !world.block_entities.is_empty() {
        for (&pos, be) in world.block_entities.iter() {
            let arc = Arc::new(be.clone());
            prev.block_entities.insert(pos, Arc::clone(&arc));
            prev.be_dirty_since_hdr = true;
            if !force_full {
                changes.push((pos, Some(arc)));
            }
        }
        return changes;
    }

    let mut candidates: HashSet<(i32, i32, i32)> = HashSet::new();

    if prev.block_entities.len() != world.block_entities.len() || !chunk_changes.is_empty() {
        let mut removed_pos = Vec::new();
        for &pos in prev.block_entities.keys() {
            if !(*world.block_entities).contains_key(&pos) {
                removed_pos.push(pos);
            }
        }
        for pos in removed_pos {
            prev.block_entities.remove(&pos);
            prev.be_encoded_tags.remove(&pos);
            prev.be_dirty_since_hdr = true;
            if !force_full {
                changes.push((pos, None));
            }
        }
        for &(cpos, _) in chunk_changes {
            for (&pos, _) in world.block_entities.boxes().filter(|(p, _)| (p.0 >> 4, p.2 >> 4) == cpos) {
                candidates.insert(pos);
            }
        }
        if prev.block_entities.len() != world.block_entities.len() {
            for &pos in world.block_entities.keys() {
                if !prev.block_entities.contains_key(&pos) {
                    candidates.insert(pos);
                }
            }
        }
    }

    for &cpos in world.modified.iter() {
        for (&pos, _) in world.block_entities.boxes().filter(|(p, _)| (p.0 >> 4, p.2 >> 4) == cpos) {
            candidates.insert(pos);
        }
    }
    for &pos in hoppers.keys() {
        candidates.insert(pos);
    }
    for &pos in lid_openers.keys() {
        candidates.insert(pos);
    }
    for &pos in world.chest_openers.keys() {
        candidates.insert(pos);
    }
    if any_menu_open {
        for &(px, pz) in player_chunks {
            for dz in -2..=2 {
                for dx in -2..=2 {
                    for (&pos, _) in world.block_entities.boxes().filter(|(p, _)| (p.0 >> 4, p.2 >> 4) == (px + dx, pz + dz)) {
                        candidates.insert(pos);
                    }
                }
            }
        }
    }

    // 1.21.7: ticker_slots() needs &mut World, which this diff does not have;
    // scan the block entities read-only instead (a superset of the ticking ones
    // is safe for candidate collection: extras are just compared and dropped).
    // block_ticking_at lives behind the private game.tickets, so use the game's
    // own block_ticking_area() closure (what the block-entity tick uses); it also
    // excludes chunks whose entities are still pending.
    let block_ticking = game.block_ticking_area();
    for (pos, _) in world.block_entities.boxes() {
        let state = world.block(pos.0, pos.1, pos.2).0;
        if world.block_entities.ticking(state) != horizon_client::block_entities::Ticking::Yes {
            continue;
        }
        if world.block_entities.is_asleep(pos) {
            continue;
        }
        if is_active_dim && !block_ticking(pos.0, pos.2) {
            continue;
        }
        candidates.insert(*pos);
    }

    let facts = game.res.facts();
    for pos in candidates {
        let Some(be) = world.block_entities.get(&pos) else {
            if prev.block_entities.remove(&pos).is_some() {
                prev.be_encoded_tags.remove(&pos);
                prev.be_dirty_since_hdr = true;
                if !force_full {
                    changes.push((pos, None));
                }
            }
            continue;
        };
        let is_new = !prev.block_entities.contains_key(&pos);
        let block_name = &facts.get(world.block(pos.0, pos.1, pos.2)).name;
        let encoded = encode_block_entity(pos, be, block_name.as_ref());
        let unchanged = !is_new
            && prev
                .be_encoded_tags
                .get(&pos)
                .is_some_and(|old_tag| *old_tag == encoded);
        if !unchanged {
            prev.be_encoded_tags.insert(pos, encoded);
            let arc = Arc::new(be.clone());
            prev.block_entities.insert(pos, Arc::clone(&arc));
            prev.be_dirty_since_hdr = true;
            if !force_full {
                changes.push((pos, Some(arc)));
            }
        }
    }

    changes
}

fn diff_persist_raw_cow(
    live: &HashMap<u32, Tag>,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<(u32, Option<Arc<Tag>>)> {
    let mut changes = Vec::new();
    let mut removed = Vec::new();
    for &id in prev.persist_raw.keys() {
        if !live.contains_key(&id) {
            removed.push(id);
        }
    }
    for id in removed {
        prev.persist_raw.remove(&id);
        prev.persist_raw_dirty = true;
        if !force_full {
            changes.push((id, None));
        }
    }
    for (&id, tag) in live.iter() {
        let same = prev.persist_raw.get(&id).is_some_and(|p| **p == *tag);
        if !same {
            let arc = Arc::new(tag.clone());
            prev.persist_raw.insert(id, Arc::clone(&arc));
            prev.persist_raw_dirty = true;
            if !force_full {
                changes.push((id, Some(arc)));
            }
        }
    }
    changes
}

fn diff_persist_uuids_cow(
    live: &HashMap<u32, [i32; 4]>,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<(u32, Option<[i32; 4]>)> {
    let mut changes = Vec::new();
    let mut removed = Vec::new();
    for &id in prev.persist_uuids.keys() {
        if !live.contains_key(&id) {
            removed.push(id);
        }
    }
    for id in removed {
        prev.persist_uuids.remove(&id);
        prev.persist_uuids_dirty = true;
        if !force_full {
            changes.push((id, None));
        }
    }
    for (&id, &u) in live.iter() {
        if prev.persist_uuids.get(&id).copied() != Some(u) {
            prev.persist_uuids.insert(id, u);
            prev.persist_uuids_dirty = true;
            if !force_full {
                changes.push((id, Some(u)));
            }
        }
    }
    changes
}

fn diff_inhabited_cow(
    live: &FxHashMap<(i32, i32), i64>,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> Vec<((i32, i32), Option<i64>)> {
    let mut changes = Vec::new();
    let mut removed = Vec::new();
    for &k in prev.inhabited.keys() {
        if !live.contains_key(&k) {
            removed.push(k);
        }
    }
    for k in removed {
        prev.inhabited.remove(&k);
        prev.inhabited_dirty_since_hdr = true;
        if !force_full {
            changes.push((k, None));
        }
    }
    for (&k, &v) in live.iter() {
        if prev.inhabited.get(&k).copied() != Some(v) {
            prev.inhabited.insert(k, v);
            prev.inhabited_dirty_since_hdr = true;
            if !force_full {
                changes.push((k, Some(v)));
            }
        }
    }
    changes
}

fn collect_dim_player_chunks(game: &Game<'_>, dim: Dim) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let dim_id = dim.id();
    if let Some(host) = &game.lan {
        for g in host.hub.guests.iter() {
            if g.placed && g.dimension == dim_id {
                out.push((
                    g.position[0].floor() as i32 >> 4,
                    g.position[2].floor() as i32 >> 4,
                ));
            }
        }
    }
    if out.is_empty()
        && game.dim == dim
        && let Some(p) = &game.player
    {
        out.push((
            p.position.x.floor() as i32 >> 4,
            p.position.z.floor() as i32 >> 4,
        ));
    }
    out
}

fn capture_cow_level_direct(
    game: &Game<'_>,
    dim: Dim,
    world: &horizon_client::world::World,
    prev: &mut CowLevelPrev,
    any_menu_open: bool,
    force_full: bool,
) -> CowLevelRecord {
    let m_chunks_0 = StatmMem::current();
    let live_chunks = &*world.chunks;
    let chunk_changes = diff_chunks_via_touch(world, prev, force_full);
    let m_chunks_1 = StatmMem::current();
    record_mem_cow_chunks(
        game.world.game_time,
        m_chunks_0,
        m_chunks_1,
        live_chunks.len(),
        chunk_changes.len(),
    );

    let player_chunks = collect_dim_player_chunks(game, dim);

    let m_be_0 = StatmMem::current();
    let be_changes = diff_block_entities_native_cow(
        game,
        world,
        &game.hoppers,
        &game.lid_openers,
        &chunk_changes,
        &player_chunks,
        any_menu_open,
        true,
        prev,
        force_full,
    );
    let m_be_1 = StatmMem::current();
    record_mem_cow_be(
        game.world.game_time,
        m_be_0,
        m_be_1,
        be_changes.len(),
        !be_changes.is_empty(),
    );

    let block_names = if !force_full
        && prev.world_revision == world.revision
        && let Some(p) = &prev.block_names
        && p.len() == world.block_names.len()
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(world.block_names.clone());
        prev.block_names = Some(Arc::clone(&arc));
        arc
    };

    let be_attachments = if !force_full
        && chunk_changes.is_empty()
        && be_changes.is_empty()
        && let Some(p) = &prev.be_attachments
    {
        Arc::clone(p)
    } else {
        let mut atts = Vec::new();
        for &(cx, cz) in live_chunks.keys() {
            atts.extend(world.block_entities.chunk_attachments(cx, cz));
        }
        let arc = Arc::new(atts);
        prev.be_attachments = Some(Arc::clone(&arc));
        arc
    };

    let world_attachments = if !force_full
        && prev.world_revision == world.revision
        && let Some(p) = &prev.world_attachments
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(world.attachments.clone());
        prev.world_attachments = Some(Arc::clone(&arc));
        arc
    };
    prev.world_revision = world.revision;

    let b_tag = game.border.pack();
    let border = if !force_full
        && prev.border_tag.as_ref() == Some(&b_tag)
        && let Some(p) = &prev.border
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(game.border.clone());
        prev.border_tag = Some(b_tag);
        prev.border = Some(Arc::clone(&arc));
        arc
    };

    let inhabited_changes = diff_inhabited_cow(&world.inhabited, prev, force_full);

    let forced_chunks = if !force_full
        && let Some(p) = &prev.forced_chunks
        && **p == game.streaming.forced
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(game.streaming.forced.clone());
        prev.forced_chunks = Some(Arc::clone(&arc));
        arc
    };

    macro_rules! cow_stamped {
        ($field:ident, $stamp_field:ident, $live:expr) => {{
            let st = $live.stamp();
            if !force_full && prev.$stamp_field == Some(st) && prev.$field.is_some() {
                Arc::clone(prev.$field.as_ref().unwrap())
            } else {
                let arc = Arc::new($live.clone());
                prev.$stamp_field = Some(st);
                prev.$field = Some(Arc::clone(&arc));
                arc
            }
        }};
    }

    macro_rules! cow_stamped_or_empty {
        ($field:ident, $stamp_field:ident, $live:expr, $empty_fn:expr) => {{
            if $live.is_empty() {
                prev.$stamp_field = Some($live.stamp());
                prev.$field = None;
                $empty_fn()
            } else {
                let st = $live.stamp();
                if !force_full && prev.$stamp_field == Some(st) && prev.$field.is_some() {
                    Arc::clone(prev.$field.as_ref().unwrap())
                } else {
                    let arc = Arc::new($live.clone());
                    prev.$stamp_field = Some(st);
                    prev.$field = Some(Arc::clone(&arc));
                    arc
                }
            }
        }};
    }

    let m_mobs_0 = StatmMem::current();
    let (mob_changes, mob_order_changed) =
        diff_mobs_cow(&game.mobs, &mut prev.mobs, &mut prev.mob_order, force_full);
    let m_mobs_1 = StatmMem::current();
    record_mem_cow_mobs(game.world.game_time, m_mobs_0, m_mobs_1, mob_changes.len());

    let dropped = cow_stamped!(dropped, dropped_stamp, game.dropped);
    let orbs = cow_stamped!(orbs, orbs_stamp, game.orbs);
    let tnts = cow_stamped!(tnts, tnts_stamp, game.tnts);
    // 1.21.7: these lists are plain Vecs with no change stamp, so the COW
    // cannot share them across snapshots; re-clone (they are small).
    let paintings = Arc::new(game.paintings.clone());
    let item_frames = Arc::new(game.item_frames.clone());
    let armor_stands = cow_stamped!(armor_stands, stands_stamp, game.armor_stands);
    let cushions = Arc::new(game.cushions.clone());
    let crystals = Arc::new(game.crystals.clone());

    let projectiles = cow_stamped_or_empty!(
        projectiles,
        proj_stamp,
        game.creatures.projectiles,
        empty_proj
    );
    let boats = cow_stamped_or_empty!(boats, boats_stamp, game.boats, empty_boats);
    let carts = cow_stamped_or_empty!(carts, carts_stamp, game.carts, empty_carts);
    let falling = cow_stamped_or_empty!(falling, falling_stamp, game.falling, empty_falling);

    let others = if game.others.is_empty() {
        empty_others()
    } else {
        Arc::new(game.others.clone())
    };
    let fangs = if game.fangs.list.is_empty() {
        empty_fangs()
    } else {
        Arc::new(game.fangs.list.clone())
    };

    let tridents = if game.tridents.is_empty() {
        empty_tridents()
    } else {
        let registry = game.pack.assets.registry;
        Arc::new(
            game.tridents
                .iter()
                .map(|t| {
                    let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
                    let raw = game.persist.raw.get(&t.id);
                    TridentSnapshot {
                        join: t.join,
                        id: t.id,
                        nbt: t.to_nbt(uuid, registry, raw),
                        previous: t.previous,
                        in_ground_time: t.in_ground_time,
                        no_physics: t.no_physics,
                        owner: t.owner,
                        guest: t.guest,
                    }
                })
                .collect(),
        )
    };

    let rockets = if game.rockets.is_empty() {
        empty_rockets()
    } else {
        Arc::new(
            game.rockets
                .iter()
                .map(|r| {
                    let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
                    let raw = game.persist.raw.get(&r.id);
                    RocketSnapshot {
                        id: r.id,
                        nbt: r.to_nbt(uuid, None, raw),
                        attached: r.attached,
                        guest: r.guest,
                        owner: r.owner,
                        attached_to: r.attached_to,
                    }
                })
                .collect(),
        )
    };

    let breath_clouds = if game.breath_clouds.is_empty() {
        empty_breath()
    } else {
        Arc::new(
            game.breath_clouds
                .iter()
                .map(|c| {
                    let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
                    let raw = game.persist.raw.get(&c.id);
                    BreathSnapshot {
                        id: c.id,
                        nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                        at: c.at,
                        radius: c.radius,
                        age: c.age,
                        duration: c.duration,
                        from_dragon: c.from_dragon,
                        potion_none: c.potion.is_none(),
                        victims: c.victims.clone(),
                    }
                })
                .collect(),
        )
    };

    let thrown_potions = if game.potions.thrown.is_empty() {
        empty_thrown_potions()
    } else {
        Arc::new(game.potions.rreturn_capture_thrown())
    };

    let ominous_spawners = if game.ominous_spawners.is_empty() {
        empty_ominous()
    } else {
        Arc::new(
            game.ominous_spawners
                .iter()
                .map(|s| {
                    (
                        s.id,
                        horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                            &s.item,
                            Vec3::new(s.position[0], s.position[1], s.position[2]),
                            s.spawn_item_after,
                            s.uuid,
                            s.raw.as_deref(),
                        ),
                    )
                })
                .collect(),
        )
    };

    let m_ticks_0 = StatmMem::current();
    let chunk_tick_changes = diff_chunk_ticks_cow(live_chunks, &game.block_ticks, prev, force_full);
    let m_ticks_1 = StatmMem::current();
    record_mem_cow_ticks(
        game.world.game_time,
        m_ticks_0,
        m_ticks_1,
        chunk_tick_changes.len(),
    );

    let block_events = if game.block_ticks.block_events.is_empty() {
        empty_block_events()
    } else {
        Arc::new(game.block_ticks.block_events.clone())
    };
    let moving_pistons = if game.block_ticks.moving_pistons.is_empty() {
        empty_moving_pistons()
    } else {
        Arc::new(game.block_ticks.moving_pistons.clone())
    };
    let piston_pushes = if game.block_ticks.piston_pushes.is_empty() {
        empty_piston_pushes()
    } else {
        Arc::new(game.block_ticks.piston_pushes.clone())
    };
    let torch_toggles = if game.block_ticks.torch_toggles.is_empty() {
        empty_torch_toggles()
    } else {
        Arc::new(game.block_ticks.torch_toggles.clone())
    };
    let comparator_outputs = if game.block_ticks.comparator_outputs.is_empty() {
        empty_comparators()
    } else {
        Arc::new(game.block_ticks.comparator_outputs.clone())
    };
    let hoppers = if game.hoppers.is_empty() {
        empty_hoppers()
    } else {
        Arc::new(game.hoppers.clone())
    };

    let knot_ids = if !force_full
        && let Some(p) = &prev.knot_ids
        && **p == game.knot_ids
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(game.knot_ids.clone());
        prev.knot_ids = Some(Arc::clone(&arc));
        arc
    };

    let m_raw_0 = StatmMem::current();
    let persist_uuid_changes = diff_persist_uuids_cow(&game.persist.uuids, prev, force_full);
    let persist_raw_changes = diff_persist_raw_cow(&game.persist.raw, prev, force_full);
    let m_raw_1 = StatmMem::current();
    record_mem_cow_persist(
        game.world.game_time,
        m_raw_0,
        m_raw_1,
        persist_raw_changes.len(),
    );

    let raids_mem = if game.raiding.raids.map.is_empty() {
        Some(empty_raids())
    } else {
        let arc = Arc::new(game.raiding.raids.clone());
        prev.raids_mem = Some(Arc::clone(&arc));
        Some(arc)
    };

    let chest_openers = if world.chest_openers.is_empty() {
        empty_chest_openers()
    } else {
        Arc::new(world.chest_openers.iter().map(|(&k, &v)| (k, v)).collect())
    };
    let shulker_anims = if game.be_anims.shulkers.is_empty() {
        empty_shulker_anims()
    } else {
        Arc::new(
            game.be_anims
                .shulkers
                .iter()
                .map(|(&k, v)| (k, v.clone()))
                .collect(),
        )
    };
    let gateway_anims = if game.be_anims.gateway_servers.is_empty() {
        empty_gateway_anims()
    } else {
        Arc::new(
            game.be_anims
                .gateway_servers
                .iter()
                .map(|(&k, &v)| (k, v))
                .collect(),
        )
    };
    let portals_entities = if game.portals.entities.is_empty() {
        empty_portals_entities()
    } else {
        Arc::new(game.portals.entities.clone())
    };
    let lectern_pulses = if game.lectern_pulses.is_empty() {
        empty_lectern_pulses()
    } else {
        Arc::new(game.lectern_pulses.clone())
    };
    let lid_openers = if game.lid_openers.is_empty() {
        empty_lid_openers()
    } else {
        Arc::new(game.lid_openers.clone())
    };
    let persist_passenger_slots = if game.persist.passenger_slots.is_empty() {
        empty_passenger_slots()
    } else {
        Arc::new(game.persist.passenger_slots.clone())
    };
    let last_hurt_by_player = if game.last_hurt_by_player.is_empty() {
        empty_hurt_by_player()
    } else {
        Arc::new(snapshots::hurt_by_player_from_game(game))
    };
    let love_cause = if game.love_cause.is_empty() {
        empty_love_cause()
    } else {
        Arc::new(game.love_cause.clone())
    };

    CowLevelRecord {
        chunk_changes,
        be_changes,
        block_names,
        be_attachments,
        world_attachments,
        chest_openers,
        border,
        shulker_anims,
        gateway_anims,
        fangs,
        ominous_spawners,
        portals_entities,
        lectern_pulses,
        lid_openers,
        inhabited_changes,
        end_clock: world.end_clock,
        random: world.random.clone(),
        forced_chunks,
        chunk_tick_changes,
        random_tick_value: game.block_ticks.random_tick_value,
        comparator_outputs,
        torch_toggles,
        moving_pistons,
        piston_pushes,
        block_events,
        hoppers,
        mob_changes,
        mob_order_changed,
        dropped,
        orbs,
        projectiles,
        boats,
        carts,
        tnts,
        falling,
        paintings,
        item_frames,
        armor_stands,
        cushions,
        others,
        crystals,
        dragon: game
            .dragon
            .as_ref()
            .map(DragonSnapshot::from_live)
            .map(Arc::new),
        tridents,
        rockets,
        breath_clouds,
        thrown_potions,
        knot_ids,
        persist_uuid_changes,
        persist_raw_changes,
        persist_passenger_slots,
        raids_mem,
        last_hurt_by_player,
        love_cause,
    }
}

fn capture_cow_parked_direct(
    game: &Game<'_>,
    dim: Dim,
    parked: &crate::game::levels::Parked,
    prev: &mut CowLevelPrev,
    force_full: bool,
) -> CowLevelRecord {
    let world = &parked.world;
    let live_chunks = &*world.chunks;
    let chunk_changes = diff_chunks_via_touch(world, prev, force_full);

    let player_chunks = collect_dim_player_chunks(game, dim);
    let be_changes = diff_block_entities_native_cow(
        game,
        world,
        &parked.hoppers,
        &parked.lid_openers,
        &chunk_changes,
        &player_chunks,
        false,
        false,
        prev,
        force_full,
    );

    let block_names = if !force_full
        && prev.world_revision == world.revision
        && let Some(p) = &prev.block_names
        && p.len() == world.block_names.len()
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(world.block_names.clone());
        prev.block_names = Some(Arc::clone(&arc));
        arc
    };

    let be_attachments = if !force_full
        && chunk_changes.is_empty()
        && be_changes.is_empty()
        && let Some(p) = &prev.be_attachments
    {
        Arc::clone(p)
    } else {
        let mut atts = Vec::new();
        for &(cx, cz) in live_chunks.keys() {
            atts.extend(world.block_entities.chunk_attachments(cx, cz));
        }
        let arc = Arc::new(atts);
        prev.be_attachments = Some(Arc::clone(&arc));
        arc
    };

    let world_attachments = if !force_full
        && prev.world_revision == world.revision
        && let Some(p) = &prev.world_attachments
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(world.attachments.clone());
        prev.world_attachments = Some(Arc::clone(&arc));
        arc
    };
    prev.world_revision = world.revision;

    let b_tag = parked.border.pack();
    let border = if !force_full
        && prev.border_tag.as_ref() == Some(&b_tag)
        && let Some(p) = &prev.border
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(parked.border.clone());
        prev.border_tag = Some(b_tag);
        prev.border = Some(Arc::clone(&arc));
        arc
    };

    let inhabited_changes = diff_inhabited_cow(&world.inhabited, prev, force_full);

    let forced_chunks = if !force_full
        && let Some(p) = &prev.forced_chunks
        && **p == parked.streaming.forced
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(parked.streaming.forced.clone());
        prev.forced_chunks = Some(Arc::clone(&arc));
        arc
    };

    macro_rules! cow_stamped {
        ($field:ident, $stamp_field:ident, $live:expr) => {{
            let st = $live.stamp();
            if !force_full && prev.$stamp_field == Some(st) && prev.$field.is_some() {
                Arc::clone(prev.$field.as_ref().unwrap())
            } else {
                let arc = Arc::new($live.clone());
                prev.$stamp_field = Some(st);
                prev.$field = Some(Arc::clone(&arc));
                arc
            }
        }};
    }

    macro_rules! cow_stamped_or_empty {
        ($field:ident, $stamp_field:ident, $live:expr, $empty_fn:expr) => {{
            if $live.is_empty() {
                prev.$stamp_field = Some($live.stamp());
                prev.$field = None;
                $empty_fn()
            } else {
                let st = $live.stamp();
                if !force_full && prev.$stamp_field == Some(st) && prev.$field.is_some() {
                    Arc::clone(prev.$field.as_ref().unwrap())
                } else {
                    let arc = Arc::new($live.clone());
                    prev.$stamp_field = Some(st);
                    prev.$field = Some(Arc::clone(&arc));
                    arc
                }
            }
        }};
    }

    let (mob_changes, mob_order_changed) =
        diff_mobs_cow(&parked.mobs, &mut prev.mobs, &mut prev.mob_order, force_full);
    let dropped = cow_stamped!(dropped, dropped_stamp, parked.dropped);
    let orbs = cow_stamped!(orbs, orbs_stamp, parked.orbs);
    let tnts = cow_stamped!(tnts, tnts_stamp, parked.tnts);
    // 1.21.7: these lists are plain Vecs with no change stamp (see above).
    let paintings = Arc::new(parked.paintings.clone());
    let item_frames = Arc::new(parked.item_frames.clone());
    let armor_stands = cow_stamped!(armor_stands, stands_stamp, parked.armor_stands);
    let cushions = Arc::new(parked.cushions.clone());
    let crystals = Arc::new(parked.crystals.clone());

    let projectiles = cow_stamped_or_empty!(
        projectiles,
        proj_stamp,
        parked.projectiles,
        empty_proj
    );
    let boats = cow_stamped_or_empty!(boats, boats_stamp, parked.boats, empty_boats);
    let carts = cow_stamped_or_empty!(carts, carts_stamp, parked.carts, empty_carts);
    let falling = cow_stamped_or_empty!(falling, falling_stamp, parked.falling, empty_falling);

    let others = if parked.others.is_empty() {
        empty_others()
    } else {
        Arc::new(parked.others.clone())
    };
    let fangs = if parked.fangs.list.is_empty() {
        empty_fangs()
    } else {
        Arc::new(parked.fangs.list.clone())
    };

    let tridents = if parked.tridents.is_empty() {
        empty_tridents()
    } else {
        let registry = game.pack.assets.registry;
        Arc::new(
            parked
                .tridents
                .iter()
                .map(|t| {
                    let uuid = parked.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
                    let raw = parked.persist.raw.get(&t.id);
                    TridentSnapshot {
                        join: t.join,
                        id: t.id,
                        nbt: t.to_nbt(uuid, registry, raw),
                        previous: t.previous,
                        in_ground_time: t.in_ground_time,
                        no_physics: t.no_physics,
                        owner: t.owner,
                        guest: t.guest,
                    }
                })
                .collect(),
        )
    };
    let rockets = if parked.rockets.is_empty() {
        empty_rockets()
    } else {
        Arc::new(
            parked
                .rockets
                .iter()
                .map(|r| {
                    let uuid = parked.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
                    let raw = parked.persist.raw.get(&r.id);
                    RocketSnapshot {
                        id: r.id,
                        nbt: r.to_nbt(uuid, None, raw),
                        attached: r.attached,
                        guest: r.guest,
                        owner: r.owner,
                        attached_to: r.attached_to,
                    }
                })
                .collect(),
        )
    };
    let breath_clouds = if parked.breath_clouds.is_empty() {
        empty_breath()
    } else {
        Arc::new(
            parked
                .breath_clouds
                .iter()
                .map(|c| {
                    let uuid = parked.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
                    let raw = parked.persist.raw.get(&c.id);
                    BreathSnapshot {
                        id: c.id,
                        nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                        at: c.at,
                        radius: c.radius,
                        age: c.age,
                        duration: c.duration,
                        from_dragon: c.from_dragon,
                        potion_none: c.potion.is_none(),
                        victims: c.victims.clone(),
                    }
                })
                .collect(),
        )
    };
    let thrown_potions = empty_thrown_potions();
    let ominous_spawners = if parked.ominous_spawners.is_empty() {
        empty_ominous()
    } else {
        Arc::new(
            parked
                .ominous_spawners
                .iter()
                .map(|s| {
                    (
                        s.id,
                        horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                            &s.item,
                            Vec3::new(s.position[0], s.position[1], s.position[2]),
                            s.spawn_item_after,
                            s.uuid,
                            s.raw.as_deref(),
                        ),
                    )
                })
                .collect(),
        )
    };

    let chunk_tick_changes = diff_chunk_ticks_cow(live_chunks, &parked.block_ticks, prev, force_full);

    let block_events = if parked.block_ticks.block_events.is_empty() {
        empty_block_events()
    } else {
        Arc::new(parked.block_ticks.block_events.clone())
    };
    let moving_pistons = if parked.block_ticks.moving_pistons.is_empty() {
        empty_moving_pistons()
    } else {
        Arc::new(parked.block_ticks.moving_pistons.clone())
    };
    let piston_pushes = if parked.block_ticks.piston_pushes.is_empty() {
        empty_piston_pushes()
    } else {
        Arc::new(parked.block_ticks.piston_pushes.clone())
    };
    let torch_toggles = if parked.block_ticks.torch_toggles.is_empty() {
        empty_torch_toggles()
    } else {
        Arc::new(parked.block_ticks.torch_toggles.clone())
    };
    let comparator_outputs = if parked.block_ticks.comparator_outputs.is_empty() {
        empty_comparators()
    } else {
        Arc::new(parked.block_ticks.comparator_outputs.clone())
    };
    let hoppers = if parked.hoppers.is_empty() {
        empty_hoppers()
    } else {
        Arc::new(parked.hoppers.clone())
    };

    let knot_ids = if !force_full
        && let Some(p) = &prev.knot_ids
        && **p == parked.knot_ids
    {
        Arc::clone(p)
    } else {
        let arc = Arc::new(parked.knot_ids.clone());
        prev.knot_ids = Some(Arc::clone(&arc));
        arc
    };

    let persist_uuid_changes = diff_persist_uuids_cow(&parked.persist.uuids, prev, force_full);
    let persist_raw_changes = diff_persist_raw_cow(&parked.persist.raw, prev, force_full);

    let raids_mem = if parked.raiding.raids.map.is_empty() {
        Some(empty_raids())
    } else {
        let arc = Arc::new(parked.raiding.raids.clone());
        prev.raids_mem = Some(Arc::clone(&arc));
        Some(arc)
    };

    let chest_openers = if world.chest_openers.is_empty() {
        empty_chest_openers()
    } else {
        Arc::new(world.chest_openers.iter().map(|(&k, &v)| (k, v)).collect())
    };
    let shulker_anims = if parked.anims.shulkers.is_empty() {
        empty_shulker_anims()
    } else {
        Arc::new(
            parked
                .anims
                .shulkers
                .iter()
                .map(|(&k, v)| (k, v.clone()))
                .collect(),
        )
    };
    let gateway_anims = if parked.anims.gateway_servers.is_empty() {
        empty_gateway_anims()
    } else {
        Arc::new(
            parked
                .anims
                .gateway_servers
                .iter()
                .map(|(&k, &v)| (k, v))
                .collect(),
        )
    };
    let portals_entities = if parked.portal_states.is_empty() {
        empty_portals_entities()
    } else {
        Arc::new(parked.portal_states.clone())
    };
    let lectern_pulses = if parked.lectern_pulses.is_empty() {
        empty_lectern_pulses()
    } else {
        Arc::new(parked.lectern_pulses.clone())
    };
    let lid_openers = if parked.lid_openers.is_empty() {
        empty_lid_openers()
    } else {
        Arc::new(parked.lid_openers.clone())
    };
    let persist_passenger_slots = if parked.persist.passenger_slots.is_empty() {
        empty_passenger_slots()
    } else {
        Arc::new(parked.persist.passenger_slots.clone())
    };

    CowLevelRecord {
        chunk_changes,
        be_changes,
        block_names,
        be_attachments,
        world_attachments,
        chest_openers,
        border,
        shulker_anims,
        gateway_anims,
        fangs,
        ominous_spawners,
        portals_entities,
        lectern_pulses,
        lid_openers,
        inhabited_changes,
        end_clock: world.end_clock,
        random: world.random.clone(),
        forced_chunks,
        chunk_tick_changes,
        random_tick_value: parked.block_ticks.random_tick_value,
        comparator_outputs,
        torch_toggles,
        moving_pistons,
        piston_pushes,
        block_events,
        hoppers,
        mob_changes,
        mob_order_changed,
        dropped,
        orbs,
        projectiles,
        boats,
        carts,
        tnts,
        falling,
        paintings,
        item_frames,
        armor_stands,
        cushions,
        others,
        crystals,
        dragon: parked
            .dragon
            .as_ref()
            .map(DragonSnapshot::from_live)
            .map(Arc::new),
        tridents,
        rockets,
        breath_clouds,
        thrown_potions,
        knot_ids,
        persist_uuid_changes,
        persist_raw_changes,
        persist_passenger_slots,
        raids_mem,
        last_hurt_by_player: empty_hurt_by_player(),
        love_cause: empty_love_cause(),
    }
}

fn snapshot_level_headers(
    prev: &mut CowLevelPrev,
) -> (
    Arc<FxHashMap<(i32, i32), Arc<Chunk>>>,
    Arc<HashMap<(i32, i32), Arc<(ChunkTicks, ChunkTicks)>>>,
    Arc<HashMap<(i32, i32, i32), Arc<BlockEntity>>>,
    Vec<Arc<super::super::Mob>>,
    Arc<HashMap<u32, Arc<Tag>>>,
    Arc<HashMap<u32, [i32; 4]>>,
    Arc<FxHashMap<(i32, i32), i64>>,
) {
    let h_chunks = if !prev.chunks_dirty_since_hdr
        && let Some(a) = &prev.chunks_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.chunks.clone());
        prev.chunks_hdr_arc = Some(Arc::clone(&a));
        prev.chunks_dirty_since_hdr = false;
        a
    };
    let h_ticks = if !prev.ticks_dirty_since_hdr
        && let Some(a) = &prev.ticks_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.chunk_ticks.clone());
        prev.ticks_hdr_arc = Some(Arc::clone(&a));
        prev.ticks_dirty_since_hdr = false;
        a
    };
    let h_be = if !prev.be_dirty_since_hdr
        && let Some(a) = &prev.be_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.block_entities.clone());
        prev.be_hdr_arc = Some(Arc::clone(&a));
        prev.be_dirty_since_hdr = false;
        a
    };
    let h_mobs: Vec<Arc<super::super::Mob>> = prev
        .mob_order
        .iter()
        .filter_map(|id| prev.mobs.get(id).map(Arc::clone))
        .collect();
    let h_raw = if !prev.persist_raw_dirty
        && let Some(a) = &prev.persist_raw_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.persist_raw.clone());
        prev.persist_raw_hdr_arc = Some(Arc::clone(&a));
        prev.persist_raw_dirty = false;
        a
    };
    let h_uuids = if !prev.persist_uuids_dirty
        && let Some(a) = &prev.persist_uuids_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.persist_uuids.clone());
        prev.persist_uuids_hdr_arc = Some(Arc::clone(&a));
        prev.persist_uuids_dirty = false;
        a
    };
    let h_inh = if !prev.inhabited_dirty_since_hdr
        && let Some(a) = &prev.inhabited_hdr_arc
    {
        Arc::clone(a)
    } else {
        let a = Arc::new(prev.inhabited.clone());
        prev.inhabited_hdr_arc = Some(Arc::clone(&a));
        prev.inhabited_dirty_since_hdr = false;
        a
    };
    (h_chunks, h_ticks, h_be, h_mobs, h_raw, h_uuids, h_inh)
}

pub struct ServerScrubJournal {
    segments: VecDeque<ServerSegment>,
    total_ticks: usize,
    max_ticks: usize,
    next_seg_id: u64,
    segs_since_keyframe: usize,
    force_new_keyframe_segment: bool,
    seal_known_mobs: HashMap<Dim, HashSet<u32>>,
    last_recorded_tick: Option<i64>,
    cow_prev: CowGlobalPrev,
    pub unloaded: UnloadedChunkJournal,
}

impl Default for ServerScrubJournal {
    fn default() -> Self {
        Self {
            segments: VecDeque::with_capacity(240),
            total_ticks: 0,
            max_ticks: MAX_SERVER_SCRUB_TICKS,
            next_seg_id: 1,
            segs_since_keyframe: 0,
            force_new_keyframe_segment: true,
            seal_known_mobs: HashMap::new(),
            last_recorded_tick: None,
            cow_prev: CowGlobalPrev::default(),
            unloaded: UnloadedChunkJournal::default(),
        }
    }
}

impl ServerScrubJournal {
    fn update_rrtl_stats_and_spill(&mut self) {
        let mut ram = 0usize;
        let mut disk = 0usize;
        let mut raw = 0usize;
        let mut sealed = 0usize;
        for seg in &self.segments {
            if let Some(blob) = &seg.sealed_mob_patches {
                sealed += 1;
                ram += blob.ram_bytes();
                disk += blob.disk_bytes();
                raw += blob.raw_bytes();
            }
        }
        if ram > MAX_RRTL_SERVER_RAM_BYTES {
            let keep_hot = self.segments.len().saturating_sub(HOT_MOB_SEGMENTS + 2);
            for i in 0..keep_hot {
                if ram <= MAX_RRTL_SERVER_RAM_BYTES {
                    break;
                }
                let seg = &mut self.segments[i];
                if let Some(blob) = seg.sealed_mob_patches.as_mut() {
                    let before_ram = blob.ram_bytes();
                    if before_ram > 0
                        && rrtl_spill_server_blob(
                            seg.seg_id,
                            seg.branch_id,
                            seg.parent_seg_id,
                            seg.start_tick,
                            seg.end_tick,
                            blob,
                        )
                    {
                        ram = ram.saturating_sub(before_ram);
                        disk += blob.disk_bytes();
                    }
                }
            }
        }
        rrtl_update_server_stats(ram, disk, raw, sealed);
    }

    fn record_tick_inner(&mut self, game: &Game<'_>) {
        let t_start = std::time::Instant::now();
        let now = game.world.game_time;
        if self.last_recorded_tick == Some(now) {
            return;
        }
        rrtl_configure_world(&game.world_root, game.level.seed);
        if let Some(last) = self.last_recorded_tick
            && now < last
        {
            self.truncate_after_inner(now - 1);
        }

        let _m_tick_start = record_mem_server_tick_start(now);

        let t0 = std::time::Instant::now();
        let m_unl_0 = StatmMem::current();
        self.unloaded.observe_game(game, now);
        let m_unl_1 = StatmMem::current();
        let t_unloaded = t0.elapsed();
        let unl_baselines = self.unloaded.baselines.len();
        let unl_history = self
            .unloaded
            .history
            .values()
            .map(|v| v.len())
            .sum::<usize>();
        record_mem_unloaded(now, m_unl_0, m_unl_1, unl_baselines, unl_history);

        let start_new_segment = self.force_new_keyframe_segment
            || self
                .segments
                .back()
                .is_none_or(|seg| seg.ticks.len() >= SERVER_SEGMENT_TICKS);
        let is_keyframe_seg = start_new_segment
            && (self.force_new_keyframe_segment
                || self.segments.is_empty()
                || self.segs_since_keyframe >= HEADER_KEYFRAME_STRIDE);
        if start_new_segment {
            self.force_new_keyframe_segment = false;
        }

        let any_menu_open = game.container.is_some()
            || game
                .lan
                .as_ref()
                .is_some_and(|h| h.hub.guests.iter().any(|g| g.menu.is_some()));

        let t_globals_start = std::time::Instant::now();
        let m_glob_0 = StatmMem::current();
        let (guests_cow, online) =
            cow_capture_guests(game, &mut self.cow_prev.guests, start_new_segment);
        let (anchor_set, policy) = with_state(|st| {
            let anchors: HashSet<u128> =
                resolve_anchors(&st.anchor, &online, now, None).into_iter().collect();
            (anchors, st.policy)
        });

        let anchor_ids = if !start_new_segment
            && let Some(p) = &self.cow_prev.anchor_ids
            && **p == anchor_set
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(anchor_set);
            self.cow_prev.anchor_ids = Some(Arc::clone(&arc));
            arc
        };

        let gb_tag = game.border.pack();
        let border = if !start_new_segment
            && self.cow_prev.border_tag.as_ref() == Some(&gb_tag)
            && let Some(p) = &self.cow_prev.border
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.border.clone());
            self.cow_prev.border_tag = Some(gb_tag);
            self.cow_prev.border = Some(Arc::clone(&arc));
            arc
        };

        let bb_tag = game.bosses.bars.pack();
        let bossbars = if !start_new_segment
            && let Some(p) = &self.cow_prev.bossbars
            && **p == bb_tag
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(bb_tag);
            self.cow_prev.bossbars = Some(Arc::clone(&arc));
            arc
        };

        let f_tag = Some(game.fight.rreturn_pack());
        let fight_tag = if !start_new_segment
            && let Some(p) = &self.cow_prev.fight_tag
            && **p == f_tag
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(f_tag);
            self.cow_prev.fight_tag = Some(Arc::clone(&arc));
            arc
        };

        if !self.cow_prev.trader_disk_loaded {
            self.cow_prev.trader_disk_loaded = true;
            let disk_tag = read_dat(&trader_dat_path(&game.world_root));
            self.cow_prev.trader_tag = Some(Arc::new(disk_tag));
        }
        let trader_tag = if let Some(live_tag) = read_dat(&trader_dat_path(&game.world_root)) {
            let live_opt = Some(live_tag);
            if !start_new_segment
                && let Some(p) = &self.cow_prev.trader_tag
                && **p == live_opt
            {
                Arc::clone(p)
            } else {
                let arc = Arc::new(live_opt);
                self.cow_prev.trader_tag = Some(Arc::clone(&arc));
                arc
            }
        } else if let Some(p) = &self.cow_prev.trader_tag {
            Arc::clone(p)
        } else {
            let arc = Arc::new(None);
            self.cow_prev.trader_tag = Some(Arc::clone(&arc));
            arc
        };

        let sb_tag = game.score.board.pack();
        let scoreboard = if !start_new_segment
            && self.cow_prev.scoreboard_tag.as_ref() == Some(&sb_tag)
            && let Some(p) = &self.cow_prev.scoreboard
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.score.board.clone());
            self.cow_prev.scoreboard_tag = Some(sb_tag);
            self.cow_prev.scoreboard = Some(Arc::clone(&arc));
            arc
        };

        let rs_tag = game.rand_sequences.to_nbt();
        let rand_sequences = if !start_new_segment
            && self.cow_prev.rand_seq_tag.as_ref() == Some(&rs_tag)
            && let Some(p) = &self.cow_prev.rand_sequences
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.rand_sequences.clone());
            self.cow_prev.rand_seq_tag = Some(rs_tag);
            self.cow_prev.rand_sequences = Some(Arc::clone(&arc));
            arc
        };

        let command_storage = if !start_new_segment
            && let Some(p) = &self.cow_prev.command_storage
            && **p == game.score.storage
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.score.storage.clone());
            self.cow_prev.command_storage = Some(Arc::clone(&arc));
            arc
        };

        let sw_map = snapshot_stopwatches_elapsed(&game.score.stopwatches);
        let stopwatches_elapsed = if !start_new_segment
            && let Some(p) = &self.cow_prev.stopwatches_elapsed
            && **p == sw_map
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(sw_map);
            self.cow_prev.stopwatches_elapsed = Some(Arc::clone(&arc));
            arc
        };

        let player_extra = if !start_new_segment
            && let Some(p) = &self.cow_prev.player_extra
            && **p == game.level.player_extra
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.level.player_extra.clone());
            self.cow_prev.player_extra = Some(Arc::clone(&arc));
            arc
        };

        let shoulder_time = if !start_new_segment
            && let Some(p) = &self.cow_prev.shoulder_time
            && **p == game.creatures.shoulder_time
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.creatures.shoulder_time.clone());
            self.cow_prev.shoulder_time = Some(Arc::clone(&arc));
            arc
        };

        let gw_cd = game.end.rreturn_gateway_cooldowns();
        let end_gateway_cooldowns = if !start_new_segment
            && let Some(p) = &self.cow_prev.end_gateway_cooldowns
            && **p == gw_cd
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(gw_cd);
            self.cow_prev.end_gateway_cooldowns = Some(Arc::clone(&arc));
            arc
        };

        let player_beds = if !start_new_segment
            && let Some(p) = &self.cow_prev.player_beds
            && **p == game.player_beds
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.player_beds.clone());
            self.cow_prev.player_beds = Some(Arc::clone(&arc));
            arc
        };

        let lead_killers = if !start_new_segment
            && let Some(p) = &self.cow_prev.lead_killers
            && **p == game.lead_killers
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.lead_killers.clone());
            self.cow_prev.lead_killers = Some(Arc::clone(&arc));
            arc
        };

        let cmd_post_effects = if !start_new_segment
            && let Some(p) = &self.cow_prev.cmd_post_effects
            && **p == game.cmds.post_effects
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.cmds.post_effects.clone());
            self.cow_prev.cmd_post_effects = Some(Arc::clone(&arc));
            arc
        };

        let mp_map = game
            .lan
            .as_ref()
            .map(|h| h.mob_players.clone())
            .unwrap_or_default();
        let mob_players = if !start_new_segment
            && let Some(p) = &self.cow_prev.mob_players
            && **p == mp_map
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(mp_map);
            self.cow_prev.mob_players = Some(Arc::clone(&arc));
            arc
        };

        let player_attachments = if !start_new_segment
            && let Some(p) = &self.cow_prev.player_attachments
        {
            Arc::clone(p)
        } else {
            let arc = Arc::new(game.player_attachments.clone());
            self.cow_prev.player_attachments = Some(Arc::clone(&arc));
            arc
        };

        let t_globals = t_globals_start.elapsed();
        let m_glob_1 = StatmMem::current();
        record_mem_globals(
            now,
            m_glob_0,
            m_glob_1,
            guests_cow.len(),
            game.persist.raw.len(),
        );

        let mut header_chunks = HashMap::new();
        let mut header_chunk_ticks = HashMap::new();
        let mut header_block_entities = HashMap::new();
        let mut header_mobs = HashMap::new();
        let mut header_persist_raw = HashMap::new();
        let mut header_persist_uuids = HashMap::new();
        let mut header_inhabited = HashMap::new();
        let mut cow_levels = Vec::with_capacity(1 + game.levels.parked.len());

        let t_cow_0 = std::time::Instant::now();
        {
            let active_prev = self.cow_prev.levels.entry(game.dim).or_default();
            let active_cow = capture_cow_level_direct(
                game,
                game.dim,
                &game.world,
                active_prev,
                any_menu_open,
                is_keyframe_seg,
            );
            if is_keyframe_seg {
                let (hc, ht, hbe, hm, hraw, hu, hinh) = snapshot_level_headers(active_prev);
                header_chunks.insert(game.dim, hc);
                header_chunk_ticks.insert(game.dim, ht);
                header_block_entities.insert(game.dim, hbe);
                header_mobs.insert(game.dim, hm);
                header_persist_raw.insert(game.dim, hraw);
                header_persist_uuids.insert(game.dim, hu);
                header_inhabited.insert(game.dim, hinh);
            }
            cow_levels.push((game.dim, active_cow));
        }

        for (&dim, parked) in &game.levels.parked {
            let p_prev = self.cow_prev.levels.entry(dim).or_default();
            let p_cow = capture_cow_parked_direct(game, dim, parked, p_prev, is_keyframe_seg);
            if is_keyframe_seg {
                let (hc, ht, hbe, hm, hraw, hu, hinh) = snapshot_level_headers(p_prev);
                header_chunks.insert(dim, hc);
                header_chunk_ticks.insert(dim, ht);
                header_block_entities.insert(dim, hbe);
                header_mobs.insert(dim, hm);
                header_persist_raw.insert(dim, hraw);
                header_persist_uuids.insert(dim, hu);
                header_inhabited.insert(dim, hinh);
            }
            cow_levels.push((dim, p_cow));
        }
        let t_cow = t_cow_0.elapsed();

        let fangs = if game.fangs.list.is_empty() {
            empty_fangs()
        } else {
            Arc::new(game.fangs.list.clone())
        };
        let ominous_spawners = if game.ominous_spawners.is_empty() {
            empty_ominous()
        } else {
            Arc::new(
                game.ominous_spawners
                    .iter()
                    .map(|s| {
                        (
                            s.id,
                            horizon_client::entity_nbt::ominous_item_spawner_to_nbt(
                                &s.item,
                                Vec3::new(s.position[0], s.position[1], s.position[2]),
                                s.spawn_item_after,
                                s.uuid,
                                s.raw.as_deref(),
                            ),
                        )
                    })
                    .collect(),
            )
        };
        let command_clocks = if game.ui.command_clocks.is_empty() {
            empty_command_clocks()
        } else {
            Arc::new(game.ui.command_clocks.clone())
        };
        let portals_entities = if game.portals.entities.is_empty() {
            empty_portals_entities()
        } else {
            Arc::new(game.portals.entities.clone())
        };
        let lectern_pulses = if game.lectern_pulses.is_empty() {
            empty_lectern_pulses()
        } else {
            Arc::new(game.lectern_pulses.clone())
        };
        let lid_openers = if game.lid_openers.is_empty() {
            empty_lid_openers()
        } else {
            Arc::new(game.lid_openers.clone())
        };
        let entity_attachments = if game.entity_attachments.is_empty() {
            empty_entity_attachments()
        } else {
            Arc::new(entity_attachments_by_id(game))
        };
        let guest_attachments = match &game.lan {
            Some(host)
                if host
                    .hub
                    .guests
                    .iter()
                    .any(|g| !g.attachments.to_nbt().is_empty()) =>
            {
                Arc::new(
                    host.hub
                        .guests
                        .iter()
                        .map(|g| (g.uuid, g.attachments.clone()))
                        .collect(),
                )
            }
            _ => empty_guest_attachments(),
        };
        let scheduled_events = if game.fns.schedule.is_empty() {
            empty_scheduled()
        } else {
            Arc::new(game.fns.schedule.clone())
        };

        let record = ServerTickRecord {
            anchor_ids,
            policy,
            game_time: now,
            day_time: game.world.day_time,
            weather: game.world.weather,
            health_rules: game.world.health_rules,
            rules: Arc::new(game.ui.rules.clone()),
            border,
            bossbars,
            sculk_tracker: game.sculk.tracker,
            sculk_darkness: game.sculk.darkness,
            fight_tag,
            trader_tag,
            rand_sequences,
            difficulty: game.ui.difficulty,
            difficulty_locked: game.level.difficulty_locked,
            clock_rate: game.clock.rate(),
            clock_frozen: game.clock.frozen(),
            time_rate: game.ui.clock.rate,
            time_partial: game.ui.clock.partial,
            time_paused: game.ui.clock.paused,
            command_clocks,
            world_spawn: game.level.world_spawn,
            world_spawn_angle: game.level.world_spawn_angle,
            next_entity: game.next_entity,
            ticked_entities_through: game.ticked_entities_through,
            ordered_announced: game.ordered.announced,
            cat_tick: game.creatures.cat_tick,
            phantom_tick: game.stats.rreturn_phantom_tick(),
            player_extra,
            shoulder_time,
            fangs,
            ominous_spawners,
            portals_entities,
            end_gateway_cooldowns,
            lectern_pulses,
            player_beds,
            sleep_seen: game.sleep_seen,
            lead_killers,
            lid_openers,
            entity_attachments,
            player_attachments,
            guest_attachments,
            scheduled_events,
            scoreboard,
            command_storage,
            stopwatches_elapsed,
            cmd_post_effects,
            guests: guests_cow,
            levels: cow_levels,
            mob_players,
            client_using: game.using,
            client_use_duration: game.use_duration,
            client_crossbow_sounds: game.crossbow_sounds,
        };

        if start_new_segment {
            let seg_id = self.next_seg_id;
            self.next_seg_id += 1;
            let parent_seg_id = self.segments.back().map_or(0, |s| s.seg_id);
            let branch_id = rrtl_active_branch();
            if is_keyframe_seg {
                self.segs_since_keyframe = 1;
            } else {
                self.segs_since_keyframe += 1;
            }
            let mut ticks = Vec::with_capacity(SERVER_SEGMENT_TICKS);
            ticks.push(record);
            self.segments.push_back(ServerSegment {
                seg_id,
                branch_id,
                parent_seg_id,
                is_keyframe: is_keyframe_seg,
                start_tick: now,
                end_tick: now,
                sealed_mob_patches: None,
                dim_table: Vec::new(),
                header_chunks,
                header_chunk_ticks,
                header_block_entities,
                header_mobs,
                header_persist_raw,
                header_persist_uuids,
                header_inhabited,
                ticks,
            });
            if self.segments.len() > HOT_MOB_SEGMENTS {
                let idx = self.segments.len() - HOT_MOB_SEGMENTS - 1;
                let mut known = std::mem::take(&mut self.seal_known_mobs);
                self.segments[idx].seal_mobs_to_rrtl(&mut known);
                self.seal_known_mobs = known;
                self.update_rrtl_stats_and_spill();
                horizon_threads::release_free_memory();
            }
        } else if let Some(seg) = self.segments.back_mut() {
            seg.end_tick = now;
            seg.ticks.push(record);
        }

        self.total_ticks += 1;
        while self.total_ticks > self.max_ticks {
            let next_kf = (1..self.segments.len()).find(|&i| self.segments[i].is_keyframe);
            let Some(drop_count) = next_kf else {
                break;
            };
            for _ in 0..drop_count {
                if let Some(evicted) = self.segments.pop_front() {
                    self.total_ticks = self.total_ticks.saturating_sub(evicted.ticks.len());
                }
            }
            if let Some(oldest) = self.segments.front() {
                self.unloaded.evict_before(oldest.start_tick);
            }
        }
        self.last_recorded_tick = Some(now);
        let total_elapsed = t_start.elapsed();
        record_server_tick_perf(
            total_elapsed.as_micros() as u64,
            t_unloaded.as_micros() as u64,
            0,
            t_globals.as_micros() as u64,
            t_cow.as_micros() as u64,
        );
        let m_end = StatmMem::current();
        record_mem_server_tick_end(now, m_end);
    }

    fn materialize_tick(&self, target_tick: i64) -> Option<Arc<TimelineSnapshot>> {
        if self.segments.is_empty() {
            return None;
        }
        let seg_idx = match self
            .segments
            .binary_search_by_key(&target_tick, |s| s.start_tick)
        {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => i - 1,
        };
        let mut kf_idx = seg_idx;
        while kf_idx > 0 && !self.segments[kf_idx].is_keyframe {
            kf_idx -= 1;
        }
        let kf_seg = &self.segments[kf_idx];
        let target_seg = &self.segments[seg_idx];
        let tick_idx = match target_seg
            .ticks
            .binary_search_by_key(&target_tick, |r| r.game_time)
        {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => (i - 1).min(target_seg.ticks.len() - 1),
        };

        let mut reconstructed_chunks: HashMap<Dim, FxHashMap<(i32, i32), Arc<Chunk>>> = kf_seg
            .header_chunks
            .iter()
            .map(|(&d, m)| (d, (**m).clone()))
            .collect();
        let mut reconstructed_ticks: HashMap<
            Dim,
            HashMap<(i32, i32), Arc<(ChunkTicks, ChunkTicks)>>,
        > = kf_seg
            .header_chunk_ticks
            .iter()
            .map(|(&d, m)| (d, (**m).clone()))
            .collect();
        let mut reconstructed_bes: HashMap<Dim, HashMap<(i32, i32, i32), Arc<BlockEntity>>> =
            kf_seg
                .header_block_entities
                .iter()
                .map(|(&d, m)| (d, (**m).clone()))
                .collect();
        let mut reconstructed_raw: HashMap<Dim, HashMap<u32, Arc<Tag>>> = kf_seg
            .header_persist_raw
            .iter()
            .map(|(&d, m)| (d, (**m).clone()))
            .collect();
        let mut reconstructed_uuids: HashMap<Dim, HashMap<u32, [i32; 4]>> = kf_seg
            .header_persist_uuids
            .iter()
            .map(|(&d, m)| (d, (**m).clone()))
            .collect();
        let mut reconstructed_inhabited: HashMap<Dim, FxHashMap<(i32, i32), i64>> = kf_seg
            .header_inhabited
            .iter()
            .map(|(&d, m)| (d, (**m).clone()))
            .collect();

        let mut reconstructed_mobs: HashMap<Dim, FxHashMap<u32, Arc<super::super::Mob>>> =
            HashMap::new();
        let mut reconstructed_mob_order: HashMap<Dim, Vec<u32>> = HashMap::new();
        for (&dim, list) in &kf_seg.header_mobs {
            let mut map = FxHashMap::default();
            let mut order = Vec::with_capacity(list.len());
            for m in list {
                order.push(m.id);
                map.insert(m.id, Arc::clone(m));
            }
            reconstructed_mobs.insert(dim, map);
            reconstructed_mob_order.insert(dim, order);
        }

        for cur_seg_idx in kf_idx..=seg_idx {
            let s = &self.segments[cur_seg_idx];
            let end_ti = if cur_seg_idx == seg_idx {
                tick_idx
            } else {
                s.ticks.len().saturating_sub(1)
            };
            let mut decoded_patches: HashMap<(usize, Dim), Vec<MobCompactPatch>> = HashMap::new();
            if let Some(blob) = &s.sealed_mob_patches
                && let Some(batches) = decode_mob_patch_batches_rrtl(blob)
            {
                for (t_idx, d_idx, list) in batches {
                    let ti = t_idx as usize;
                    if ti <= end_ti
                        && let Some(&dim) = s.dim_table.get(d_idx as usize)
                    {
                        decoded_patches.insert((ti, dim), list);
                    }
                }
            }
            for (ti, rec) in s.ticks[..=end_ti].iter().enumerate() {
                for (dim, lrec) in &rec.levels {
                    let c_map = reconstructed_chunks.entry(*dim).or_default();
                    for (pos, opt_chunk) in &lrec.chunk_changes {
                        match opt_chunk {
                            Some(c) => {
                                c_map.insert(*pos, Arc::clone(c));
                            }
                            None => {
                                c_map.remove(pos);
                            }
                        }
                    }
                    let t_map = reconstructed_ticks.entry(*dim).or_default();
                    for (pos, opt_t) in &lrec.chunk_tick_changes {
                        match opt_t {
                            Some(t) => {
                                t_map.insert(*pos, Arc::clone(t));
                            }
                            None => {
                                t_map.remove(pos);
                            }
                        }
                    }
                    let be_map = reconstructed_bes.entry(*dim).or_default();
                    for (pos, opt_be) in &lrec.be_changes {
                        match opt_be {
                            Some(be) => {
                                be_map.insert(*pos, Arc::clone(be));
                            }
                            None => {
                                be_map.remove(pos);
                            }
                        }
                    }
                    let raw_map = reconstructed_raw.entry(*dim).or_default();
                    for (id, opt_tag) in &lrec.persist_raw_changes {
                        match opt_tag {
                            Some(t) => {
                                raw_map.insert(*id, Arc::clone(t));
                            }
                            None => {
                                raw_map.remove(id);
                            }
                        }
                    }
                    let uuid_map = reconstructed_uuids.entry(*dim).or_default();
                    for &(id, opt_u) in &lrec.persist_uuid_changes {
                        match opt_u {
                            Some(u) => {
                                uuid_map.insert(id, u);
                            }
                            None => {
                                uuid_map.remove(&id);
                            }
                        }
                    }
                    let inh_map = reconstructed_inhabited.entry(*dim).or_default();
                    for &(k, opt_v) in &lrec.inhabited_changes {
                        match opt_v {
                            Some(v) => {
                                inh_map.insert(k, v);
                            }
                            None => {
                                inh_map.remove(&k);
                            }
                        }
                    }
                    let m_map = reconstructed_mobs.entry(*dim).or_default();
                    for (id, opt_m) in &lrec.mob_changes {
                        match opt_m {
                            Some(m) => {
                                m_map.insert(*id, Arc::clone(m));
                            }
                            None => {
                                m_map.remove(id);
                            }
                        }
                    }
                    if let Some(patches) = decoded_patches.get(&(ti, *dim)) {
                        for patch in patches {
                            if let Some(m_arc) = m_map.get_mut(&patch.id) {
                                patch.apply_to(Arc::make_mut(m_arc));
                            }
                        }
                    }
                    if let Some(ord) = &lrec.mob_order_changed {
                        reconstructed_mob_order.insert(*dim, (**ord).clone());
                    }
                }
            }
        }

        let rec = &target_seg.ticks[tick_idx];
        let mut levels = HashMap::with_capacity(rec.levels.len());
        for (dim, lrec) in &rec.levels {
            let chunks = reconstructed_chunks.remove(dim).unwrap_or_default();
            let chunk_ticks: HashMap<(i32, i32), (ChunkTicks, ChunkTicks)> = reconstructed_ticks
                .remove(dim)
                .unwrap_or_default()
                .into_iter()
                .map(|(k, v)| (k, (*v).clone()))
                .collect();
            let block_entities: HashMap<(i32, i32, i32), BlockEntity> = reconstructed_bes
                .remove(dim)
                .unwrap_or_default()
                .into_iter()
                .map(|(k, v)| (k, (*v).clone()))
                .collect();
            let persist_raw: HashMap<u32, Tag> = reconstructed_raw
                .remove(dim)
                .unwrap_or_default()
                .into_iter()
                .map(|(k, v)| (k, (*v).clone()))
                .collect();
            let persist_uuids = reconstructed_uuids.remove(dim).unwrap_or_default();
            let inhabited = reconstructed_inhabited.remove(dim).unwrap_or_default();

            let mut mobs = horizon_client::join_seq::JoinList::default();
            let mut m_map = reconstructed_mobs.remove(dim).unwrap_or_default();
            let order = reconstructed_mob_order.remove(dim).unwrap_or_default();
            for id in order {
                if let Some(m_arc) = m_map.remove(&id) {
                    mobs.push((*m_arc).clone());
                }
            }
            for (_, m_arc) in m_map {
                mobs.push((*m_arc).clone());
            }

            levels.insert(
                *dim,
                LevelSnapshot {
                    chunks,
                    block_entities,
                    block_names: (*lrec.block_names).clone(),
                    be_attachments: (*lrec.be_attachments).clone(),
                    world_attachments: (*lrec.world_attachments).clone(),
                    chest_openers: (*lrec.chest_openers).clone(),
                    border: (*lrec.border).clone(),
                    shulker_anims: (*lrec.shulker_anims).clone(),
                    gateway_anims: (*lrec.gateway_anims).clone(),
                    fangs: (*lrec.fangs).clone(),
                    ominous_spawners: (*lrec.ominous_spawners).clone(),
                    portals_entities: (*lrec.portals_entities).clone(),
                    lectern_pulses: (*lrec.lectern_pulses).clone(),
                    lid_openers: (*lrec.lid_openers).clone(),
                    inhabited,
                    end_clock: lrec.end_clock,
                    random: lrec.random.clone(),
                    forced_chunks: (*lrec.forced_chunks).clone(),
                    chunk_ticks,
                    random_tick_value: lrec.random_tick_value,
                    comparator_outputs: (*lrec.comparator_outputs).clone(),
                    torch_toggles: (*lrec.torch_toggles).clone(),
                    moving_pistons: (*lrec.moving_pistons).clone(),
                    piston_pushes: (*lrec.piston_pushes).clone(),
                    block_events: (*lrec.block_events).clone(),
                    hoppers: (*lrec.hoppers).clone(),
                    mobs,
                    dropped: (*lrec.dropped).clone(),
                    orbs: (*lrec.orbs).clone(),
                    projectiles: (*lrec.projectiles).clone(),
                    boats: (*lrec.boats).clone(),
                    carts: (*lrec.carts).clone(),
                    tnts: (*lrec.tnts).clone(),
                    falling: (*lrec.falling).clone(),
                    paintings: (*lrec.paintings).clone(),
                    item_frames: (*lrec.item_frames).clone(),
                    armor_stands: (*lrec.armor_stands).clone(),
                    cushions: (*lrec.cushions).clone(),
                    others: (*lrec.others).clone(),
                    crystals: (*lrec.crystals).clone(),
                    dragon: lrec.dragon.as_deref().cloned(),
                    tridents: (*lrec.tridents).clone(),
                    rockets: (*lrec.rockets).clone(),
                    breath_clouds: (*lrec.breath_clouds).clone(),
                    thrown_potions: (*lrec.thrown_potions).clone(),
                    knot_ids: (*lrec.knot_ids).clone(),
                    persist_uuids,
                    persist_raw,
                    persist_passenger_slots: (*lrec.persist_passenger_slots).clone(),
                    raids_dat: None,
                    raids_mem: lrec.raids_mem.as_deref().cloned(),
                    last_hurt_by_player: (*lrec.last_hurt_by_player).clone(),
                    love_cause: (*lrec.love_cause).clone(),
                },
            );
        }

        let guests: HashMap<u128, GuestSnapshot> = rec
            .guests
            .iter()
            .map(|g| (g.uuid, g.to_guest_snapshot(rec.game_time)))
            .collect();

        Some(Arc::new(TimelineSnapshot {
            anchor_ids: (*rec.anchor_ids).clone(),
            policy: rec.policy,
            game_time: rec.game_time,
            day_time: rec.day_time,
            weather: rec.weather,
            health_rules: rec.health_rules,
            rules: (*rec.rules).clone(),
            border: (*rec.border).clone(),
            bossbars: (*rec.bossbars).clone(),
            sculk_tracker: rec.sculk_tracker,
            sculk_darkness: rec.sculk_darkness,
            dragon_fight_dat: None,
            fight_tag: (*rec.fight_tag).clone(),
            trader_dat: None,
            trader_tag: (*rec.trader_tag).clone(),
            rand_sequences: (*rec.rand_sequences).clone(),
            region_files: HashSet::new(),
            difficulty: rec.difficulty,
            difficulty_locked: rec.difficulty_locked,
            clock_rate: rec.clock_rate,
            clock_frozen: rec.clock_frozen,
            time_rate: rec.time_rate,
            time_partial: rec.time_partial,
            time_paused: rec.time_paused,
            command_clocks: (*rec.command_clocks).clone(),
            world_spawn: rec.world_spawn,
            world_spawn_angle: rec.world_spawn_angle,
            next_entity: rec.next_entity,
            ticked_entities_through: rec.ticked_entities_through,
            ordered_announced: rec.ordered_announced,
            cat_tick: rec.cat_tick,
            phantom_tick: rec.phantom_tick,
            player_extra: (*rec.player_extra).clone(),
            shoulder_time: (*rec.shoulder_time).clone(),
            fangs: (*rec.fangs).clone(),
            ominous_spawners: (*rec.ominous_spawners).clone(),
            portals_entities: (*rec.portals_entities).clone(),
            end_gateway_cooldowns: (*rec.end_gateway_cooldowns).clone(),
            lectern_pulses: (*rec.lectern_pulses).clone(),
            player_beds: (*rec.player_beds).clone(),
            sleep_seen: rec.sleep_seen,
            lead_killers: (*rec.lead_killers).clone(),
            lid_openers: (*rec.lid_openers).clone(),
            entity_attachments: (*rec.entity_attachments).clone(),
            player_attachments: (*rec.player_attachments).clone(),
            guest_attachments: (*rec.guest_attachments).clone(),
            scheduled_events: (*rec.scheduled_events).clone(),
            scoreboard: (*rec.scoreboard).clone(),
            command_storage: Some((*rec.command_storage).clone()),
            stopwatches_elapsed: Some((*rec.stopwatches_elapsed).clone()),
            sound_seed_state: None,
            cmd_post_effects: (*rec.cmd_post_effects).clone(),
            guests,
            offline_player_data: HashMap::new(),
            levels,
            mob_players: (*rec.mob_players).clone(),
            disk_restored: true,
            client_using: rec.client_using,
            client_use_duration: rec.client_use_duration,
            client_use_ticks_set: false,
            client_crossbow_sounds: rec.client_crossbow_sounds,
        }))
    }

    fn truncate_after_inner(&mut self, max_tick: i64) {
        let mut truncated_any = false;
        while let Some(back) = self.segments.back_mut() {
            if back.start_tick > max_tick {
                let removed = self.segments.pop_back().unwrap();
                self.total_ticks = self.total_ticks.saturating_sub(removed.ticks.len());
                truncated_any = true;
            } else {
                let before = back.ticks.len();
                back.ticks.retain(|r| r.game_time <= max_tick);
                let dropped = before - back.ticks.len();
                self.total_ticks = self.total_ticks.saturating_sub(dropped);
                if dropped > 0 {
                    truncated_any = true;
                }
                if back.ticks.is_empty() {
                    self.segments.pop_back();
                } else {
                    back.end_tick = back.ticks.last().unwrap().game_time;
                }
                break;
            }
        }
        if truncated_any {
            let _ = rrtl_begin_branch(max_tick);
        }
        self.force_new_keyframe_segment = true;
        self.segs_since_keyframe = 0;
        self.seal_known_mobs.clear();
        self.unloaded.truncate_after(max_tick);
        self.cow_prev = CowGlobalPrev::default();
        self.last_recorded_tick = self.segments.back().map(|s| s.end_tick);
        self.update_rrtl_stats_and_spill();
        horizon_threads::release_free_memory();
    }

    fn time_range(&self) -> Option<(i64, i64)> {
        let first = self.segments.front()?.start_tick;
        let last = self.segments.back()?.end_tick;
        Some((first, last))
    }

    fn clear_inner(&mut self) {
        self.segments.clear();
        self.total_ticks = 0;
        self.next_seg_id = 1;
        self.segs_since_keyframe = 0;
        self.force_new_keyframe_segment = true;
        self.seal_known_mobs.clear();
        self.last_recorded_tick = None;
        self.cow_prev = CowGlobalPrev::default();
        self.unloaded.clear();
        rrtl_clear_all();
        horizon_threads::release_free_memory();
    }
}

thread_local! {
    static SERVER_JOURNAL: RefCell<ServerScrubJournal> = RefCell::new(ServerScrubJournal::default());
}

static SERVER_MIN_TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);
static SERVER_MAX_TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);

pub fn update_cached_server_range(range: Option<(i64, i64)>) {
    if let Some((min, max)) = range {
        SERVER_MIN_TICK.store(min, std::sync::atomic::Ordering::Release);
        SERVER_MAX_TICK.store(max, std::sync::atomic::Ordering::Release);
    } else {
        SERVER_MIN_TICK.store(-1, std::sync::atomic::Ordering::Release);
        SERVER_MAX_TICK.store(-1, std::sync::atomic::Ordering::Release);
    }
}

pub fn cached_server_scrub_time_range() -> Option<(i64, i64)> {
    let min = SERVER_MIN_TICK.load(std::sync::atomic::Ordering::Acquire);
    let max = SERVER_MAX_TICK.load(std::sync::atomic::Ordering::Acquire);
    if min >= 0 && max >= min {
        Some((min, max))
    } else {
        None
    }
}

pub fn record_server_tick(game: &Game<'_>) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    if !game.clock.runs_normally() {
        return;
    }
    SERVER_JOURNAL.with(|cell| {
        let mut j = cell.borrow_mut();
        j.record_tick_inner(game);
        update_cached_server_range(j.time_range());
    });
}

pub fn handle_server_chunk_unload(game: &mut Game<'_>, dimension: &str, chunk: [i32; 2]) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    let dim = Dim::from_id(dimension);
    let now = game.world.game_time;
    SERVER_JOURNAL.with(|cell| {
        cell.borrow_mut()
            .unloaded
            .on_chunk_unloaded(game, dim, chunk[0], chunk[1], now);
    });
}

pub fn materialize_server_scrub(
    game: &Game<'_>,
    target_tick: i64,
) -> Option<(Arc<TimelineSnapshot>, Vec<UnloadedChunkRestore>, Vec<PathBuf>)> {
    SERVER_JOURNAL.with(|cell| {
        let mut j = cell.borrow_mut();
        let snap = j.materialize_tick(target_tick)?;
        let (touched_unloaded, future_region_files) =
            j.unloaded.build_unloaded_restores(game, snap.game_time);
        Some((snap, touched_unloaded, future_region_files))
    })
}

pub fn get_server_snapshot_for_tick(target_tick: i64) -> Option<Arc<TimelineSnapshot>> {
    SERVER_JOURNAL.with(|cell| cell.borrow().materialize_tick(target_tick))
}

pub fn truncate_server_scrub_after(max_tick: i64) {
    SERVER_JOURNAL.with(|cell| {
        let mut j = cell.borrow_mut();
        j.truncate_after_inner(max_tick);
        update_cached_server_range(j.time_range());
    });
}

pub fn server_scrub_time_range() -> Option<(i64, i64)> {
    SERVER_JOURNAL.with(|cell| cell.borrow().time_range())
}

pub fn clear_server_scrub() {
    SERVER_JOURNAL.with(|cell| {
        let mut j = cell.borrow_mut();
        j.clear_inner();
        update_cached_server_range(None);
    });
}


#[derive(Clone, Copy, Debug)]
pub struct InterpolatedMobPose {
    pub pos: [f64; 3],
    pub yaw: f32,
    pub body_yaw: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub limb_position: f32,
    pub limb_speed: f32,
    pub attack_anim: f32,
    pub swell: f32,
    pub health: f32,
    pub alive: bool,
    pub hurt_time: i32,
    pub death_time: i32,
    pub sheared: bool,
    pub color: u8,
    pub size: i32,
}

#[inline]
pub fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[inline]
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn wrap_degrees(deg: f32) -> f32 {
    let mut d = deg % 360.0;
    if d >= 180.0 {
        d -= 360.0;
    }
    if d < -180.0 {
        d += 360.0;
    }
    d
}

#[inline]
pub fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    a + wrap_degrees(b - a) * t
}

pub fn interpolate_mob_pose(
    left: &MobPoseRecord,
    right: &MobPoseRecord,
    alpha: f32,
) -> InterpolatedMobPose {
    let a64 = f64::from(alpha);
    let pick_right = alpha > 0.5;
    InterpolatedMobPose {
        pos: [
            lerp_f64(left.pos[0], right.pos[0], a64),
            lerp_f64(left.pos[1], right.pos[1], a64),
            lerp_f64(left.pos[2], right.pos[2], a64),
        ],
        yaw: lerp_angle(left.yaw, right.yaw, alpha),
        body_yaw: lerp_angle(left.body_yaw, right.body_yaw, alpha),
        head_yaw: lerp_angle(left.head_yaw, right.head_yaw, alpha),
        head_pitch: lerp_f32(left.head_pitch, right.head_pitch, alpha),
        limb_position: lerp_f32(left.limb_position, right.limb_position, alpha),
        limb_speed: lerp_f32(left.limb_speed, right.limb_speed, alpha),
        attack_anim: lerp_f32(left.attack_anim, right.attack_anim, alpha),
        swell: lerp_f32(left.swell, right.swell, alpha),
        health: lerp_f32(left.health, right.health, alpha),
        alive: if pick_right { right.alive } else { left.alive },
        hurt_time: if pick_right {
            right.hurt_time
        } else {
            left.hurt_time
        },
        death_time: if pick_right {
            right.death_time
        } else {
            left.death_time
        },
        sheared: if pick_right {
            right.sheared
        } else {
            left.sheared
        },
        color: if pick_right { right.color } else { left.color },
        size: if pick_right { right.size } else { left.size },
    }
}

fn interpolate_entity_poses(
    left: &[EntityPoseRecord],
    right: &[EntityPoseRecord],
    alpha: f32,
) -> FxHashMap<u32, EntityPoseRecord> {
    let a64 = f64::from(alpha);
    let mut right_map: FxHashMap<u32, &EntityPoseRecord> = FxHashMap::default();
    for r in right {
        right_map.insert(r.id, r);
    }
    let mut out = FxHashMap::default();
    for l in left {
        if let Some(r) = right_map.get(&l.id) {
            out.insert(
                l.id,
                EntityPoseRecord {
                    id: l.id,
                    pos: [
                        lerp_f64(l.pos[0], r.pos[0], a64),
                        lerp_f64(l.pos[1], r.pos[1], a64),
                        lerp_f64(l.pos[2], r.pos[2], a64),
                    ],
                    vel: [
                        lerp_f64(l.vel[0], r.vel[0], a64),
                        lerp_f64(l.vel[1], r.vel[1], a64),
                        lerp_f64(l.vel[2], r.vel[2], a64),
                    ],
                    yaw: lerp_angle(l.yaw, r.yaw, alpha),
                    pitch: lerp_f32(l.pitch, r.pitch, alpha),
                    extra_i32: lerp_f32(l.extra_i32 as f32, r.extra_i32 as f32, alpha).round()
                        as i32,
                },
            );
        } else if alpha <= 0.5 {
            out.insert(l.id, *l);
        }
    }
    if alpha > 0.5 {
        for r in right {
            out.entry(r.id).or_insert(*r);
        }
    }
    out
}

fn interpolate_thrown_potions(
    left: &[(u32, [f64; 3], [f64; 3], u32)],
    right: &[(u32, [f64; 3], [f64; 3], u32)],
    alpha: f32,
) -> Vec<(u32, [f64; 3], u32)> {
    let a64 = f64::from(alpha);
    let mut right_map: FxHashMap<u32, ([f64; 3], u32)> = FxHashMap::default();
    for &(id, pos, _, age) in right {
        right_map.insert(id, (pos, age));
    }
    let mut out = Vec::with_capacity(left.len().max(right.len()));
    let mut seen = HashSet::new();
    for &(id, lpos, _, lage) in left {
        if let Some(&(rpos, rage)) = right_map.get(&id) {
            seen.insert(id);
            out.push((
                id,
                [
                    lerp_f64(lpos[0], rpos[0], a64),
                    lerp_f64(lpos[1], rpos[1], a64),
                    lerp_f64(lpos[2], rpos[2], a64),
                ],
                if alpha > 0.5 { rage } else { lage },
            ));
        } else if alpha <= 0.5 {
            seen.insert(id);
            out.push((id, lpos, lage));
        }
    }
    if alpha > 0.5 {
        for &(id, rpos, _, rage) in right {
            if !seen.contains(&id) {
                out.push((id, rpos, rage));
            }
        }
    }
    out
}

pub fn apply_interpolated_poses_to_game(game: &mut Game<'_>, target_time: f64) {
    let Some((
        left_frame,
        right_frame,
        alpha,
        left_particles,
        right_particles,
        left_mobs,
        right_mobs,
    )) = with_scrub_ring(|ring| {
        let (l, r, a) = ring.find_frame_pair(target_time)?;
        let lp = ring.resolve_particles(&l.particles);
        let rp = ring.resolve_particles(&r.particles);
        let lm = ring.resolve_mobs(&l.mobs);
        let rm = ring.resolve_mobs(&r.mobs);
        Some((l.clone(), r.clone(), a, lp, rp, lm, rm))
    })
    else {
        return;
    };

    let a64 = f64::from(alpha);
    let chosen_frame = if alpha > 0.5 {
        &right_frame
    } else {
        &left_frame
    };

    if chosen_frame.dim != game.dim {
        let target_chunks =
            with_scrub_ring(|ring| ring.dim_snapshots.get(&chosen_frame.dim).cloned());
        if let Some(chunks) = target_chunks {
            game.dim = chosen_frame.dim;
            game.world.chunks = Default::default();
            let num_sections = game.world.layout().sections() as i32;
            for ((cx, cz), chunk) in chunks {
                game.world.chunks.insert((cx, cz), chunk);
                for s in 0..num_sections {
                    game.world.dirty_sections.insert((cx, s, cz));
                }
            }
            game.world.revision = game.world.revision.wrapping_add(1);
        }
    }


    game.world.day_time = left_frame.day_time;

    let l_rain = left_frame.weather.rain_level.1;
    let r_rain = right_frame.weather.rain_level.1;
    let l_thunder = left_frame.weather.thunder_level.1;
    let r_thunder = right_frame.weather.thunder_level.1;
    game.world.weather = left_frame.weather;
    game.world.weather.rain_level = (l_rain, r_rain);
    game.world.weather.thunder_level = (l_thunder, r_thunder);

    game.border = (*chosen_frame.border).clone();
    game.boss_overlay = chosen_frame.boss_overlay.clone();
    game.sculk.darkness = (
        lerp_f32(left_frame.sculk_darkness.0, right_frame.sculk_darkness.0, alpha),
        lerp_f32(left_frame.sculk_darkness.1, right_frame.sculk_darkness.1, alpha),
    );
    game.flash = chosen_frame.flash;

    let mut be_anims = (*left_frame.be_anims).clone();
    for (&pos, right_lid) in &right_frame.be_anims.chests {
        let entry = be_anims.chests.entry(pos).or_insert(ChestLid::default());
        entry.o_openness = entry.openness;
        entry.openness = right_lid.openness;
        entry.should_be_open = right_lid.should_be_open;
    }
    for (&pos, right_shulker) in &right_frame.be_anims.shulkers {
        if let Some(left_shulker) = be_anims.shulkers.get_mut(&pos) {
            left_shulker.progress_old = left_shulker.progress;
            left_shulker.progress = right_shulker.progress;
            left_shulker.status = right_shulker.status;
        }
    }
    for (&pos, right_book) in &right_frame.be_anims.books {
        if let Some(left_book) = be_anims.books.get_mut(&pos) {
            left_book.o_open = left_book.open;
            left_book.open = right_book.open;
            left_book.o_flip = left_book.flip;
            left_book.flip = right_book.flip;
            left_book.o_rot = left_book.rot;
            left_book.rot = right_book.rot;
        }
    }
    let preserved_kinds = std::mem::take(&mut game.be_anims.kinds);
    game.be_anims = be_anims;
    game.be_anims.kinds = preserved_kinds;

    let mut right_spawners = FxHashMap::default();
    for sp in &right_frame.spawner_spins {
        right_spawners.insert(sp.pos, *sp);
    }
    for lsp in &left_frame.spawner_spins {
        if let Some(BlockEntity::Spawner(sp)) =
            game.world
                .block_entities
                .get_mut(&(lsp.pos[0], lsp.pos[1], lsp.pos[2]))
        {
            sp.o_spin = lsp.spin;
            sp.spin = right_spawners
                .get(&lsp.pos)
                .map_or(lsp.spin, |rsp| rsp.spin);
            sp.client_delay = lsp.client_delay;
        }
    }

    game.world.moving_pistons = left_frame.moving_pistons.clone();

    let interp_p_pos = [
        lerp_f64(left_frame.player_pos[0], right_frame.player_pos[0], a64),
        lerp_f64(left_frame.player_pos[1], right_frame.player_pos[1], a64),
        lerp_f64(left_frame.player_pos[2], right_frame.player_pos[2], a64),
    ];
    let interp_p_yaw = lerp_angle(left_frame.player_yaw, right_frame.player_yaw, alpha);
    let interp_p_pitch = lerp_f32(left_frame.player_pitch, right_frame.player_pitch, alpha);

    let interp_fov = lerp_f32(left_frame.fov_modifier, right_frame.fov_modifier, alpha);
    if interp_fov > 0.05 {
        game.view.fov_modifier = interp_fov;
        game.view.old_fov_modifier = interp_fov;
    }

    let interp_walk = lerp_f32(
        left_frame.avatar_walk_dist,
        right_frame.avatar_walk_dist,
        alpha,
    );
    let interp_bob = lerp_f32(left_frame.avatar_bob, right_frame.avatar_bob, alpha);
    game.avatar.walk_dist = interp_walk;
    game.avatar.walk_dist_o = interp_walk;
    game.avatar.bob = interp_bob;
    game.avatar.bob_o = interp_bob;

    game.selected = chosen_frame.player_selected;
    game.inventory = (*chosen_frame.player_inventory).clone();
    game.armor = (*chosen_frame.player_armor).clone();
    game.offhand = (*chosen_frame.player_offhand).clone();
    game.using = chosen_frame.player_using;
    game.use_duration = chosen_frame.player_use_duration;

    if let Some(p) = game.player.as_mut() {
        p.position.x = interp_p_pos[0];
        p.position.y = interp_p_pos[1];
        p.position.z = interp_p_pos[2];
        p.old_position = p.position;
        p.velocity = Default::default();
        p.yaw = interp_p_yaw;
        p.head_yaw = interp_p_yaw;
        p.pitch = interp_p_pitch;
        p.teleported = true;
        p.sprinting = chosen_frame.player_sprinting;
        p.local_crouching = chosen_frame.player_sneaking;
        p.fall_flying = chosen_frame.player_fall_flying;
        p.fire_ticks = chosen_frame.player_fire_ticks;
        p.air = chosen_frame.player_air;
        p.ticks_frozen = chosen_frame.player_ticks_frozen;
        let _ = p.set_health(chosen_frame.player_health.max(1.0), false);
        let _ = p.internal_set_absorption(chosen_frame.player_absorption);
        p.health.food.food = chosen_frame.player_food;
        p.health.hurt_animation_time = chosen_frame.player_hurt_time;
        p.health.hurt_dir = chosen_frame.player_hurt_dir;
        game.previous_position = p.position;
    }
    game.yaw = interp_p_yaw;
    game.pitch = interp_p_pitch;
    game.snap_player_model_pitch();

    let mut right_mobs_by_id: FxHashMap<u32, &MobPoseRecord> = FxHashMap::default();
    for m in &right_mobs {
        right_mobs_by_id.insert(m.id, m);
    }

    let mut interpolated_mobs: FxHashMap<u32, InterpolatedMobPose> = FxHashMap::default();
    for left_mob in &left_mobs {
        if let Some(right_mob) = right_mobs_by_id.get(&left_mob.id) {
            interpolated_mobs.insert(left_mob.id, interpolate_mob_pose(left_mob, right_mob, alpha));
        } else if alpha <= 0.5 {
            interpolated_mobs.insert(
                left_mob.id,
                InterpolatedMobPose {
                    pos: left_mob.pos,
                    yaw: left_mob.yaw,
                    body_yaw: left_mob.body_yaw,
                    head_yaw: left_mob.head_yaw,
                    head_pitch: left_mob.head_pitch,
                    limb_position: left_mob.limb_position,
                    limb_speed: left_mob.limb_speed,
                    attack_anim: left_mob.attack_anim,
                    swell: left_mob.swell,
                    health: left_mob.health,
                    alive: left_mob.alive,
                    hurt_time: left_mob.hurt_time,
                    death_time: left_mob.death_time,
                    sheared: left_mob.sheared,
                    color: left_mob.color,
                    size: left_mob.size,
                },
            );
        }
    }
    if alpha > 0.5 {
        for rm in &right_mobs {
            interpolated_mobs.entry(rm.id).or_insert(InterpolatedMobPose {
                pos: rm.pos,
                yaw: rm.yaw,
                body_yaw: rm.body_yaw,
                head_yaw: rm.head_yaw,
                head_pitch: rm.head_pitch,
                limb_position: rm.limb_position,
                limb_speed: rm.limb_speed,
                attack_anim: rm.attack_anim,
                swell: rm.swell,
                health: rm.health,
                alive: rm.alive,
                hurt_time: rm.hurt_time,
                death_time: rm.death_time,
                sheared: rm.sheared,
                color: rm.color,
                size: rm.size,
            });
        }
    }

    let mut present_mobs = HashSet::new();
    game.mobs.retain_mut(|live_mob| {
        if let Some(pose) = interpolated_mobs.get(&live_mob.id) {
            present_mobs.insert(live_mob.id);
            apply_mob_pose(live_mob, pose);
            true
        } else {
            false
        }
    });
    with_scrub_ring(|ring| {
        for (&id, pose) in &interpolated_mobs {
            if !present_mobs.contains(&id)
                && let Some(template) = ring.entity_pool.mobs.get(&id)
            {
                let mut resurrected = template.clone();
                resurrected.removed = false;
                apply_mob_pose(&mut resurrected, pose);
                game.mobs.push(resurrected);
            }
        }
    });

    let interp_items = interpolate_entity_poses(&left_frame.items, &right_frame.items, alpha);
    let mut present_items = HashSet::new();
    game.dropped.retain_mut(|item| {
        if let Some(pose) = interp_items.get(&item.id) {
            present_items.insert(item.id);
            item.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
            item.previous = item.position;
            item.velocity = Vec3::ZERO;
            item.ticks = pose.extra_i32.max(0) as u32;
            true
        } else {
            false
        }
    });
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_items {
            if !present_items.contains(&id)
                && let Some(template) = ring.entity_pool.dropped.get(&id)
            {
                let mut d = template.clone();
                d.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                d.previous = d.position;
                d.velocity = Vec3::ZERO;
                d.ticks = pose.extra_i32.max(0) as u32;
                game.dropped.push(d);
            }
        }
    });

    let interp_orbs = interpolate_entity_poses(&left_frame.orbs, &right_frame.orbs, alpha);
    let mut present_orbs = HashSet::new();
    game.orbs.retain_mut(|orb| {
        if let Some(pose) = interp_orbs.get(&orb.id) {
            present_orbs.insert(orb.id);
            orb.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
            orb.previous = orb.position;
            orb.velocity = Vec3::ZERO;
            orb.ticks = pose.extra_i32.max(0) as u32;
            true
        } else {
            false
        }
    });
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_orbs {
            if !present_orbs.contains(&id)
                && let Some(template) = ring.entity_pool.orbs.get(&id)
            {
                let mut o = template.clone();
                o.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                o.previous = o.position;
                o.velocity = Vec3::ZERO;
                o.ticks = pose.extra_i32.max(0) as u32;
                game.orbs.push(o);
            }
        }
    });

    let interp_tnts = interpolate_entity_poses(&left_frame.tnts, &right_frame.tnts, alpha);
    let mut present_tnts = HashSet::new();
    game.tnts.retain_mut(|tnt| {
        if let Some(pose) = interp_tnts.get(&tnt.id) {
            present_tnts.insert(tnt.id);
            tnt.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
            tnt.previous = tnt.position;
            tnt.velocity = Vec3::ZERO;
            tnt.fuse = pose.extra_i32;
            true
        } else {
            false
        }
    });
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_tnts {
            if !present_tnts.contains(&id)
                && let Some(template) = ring.entity_pool.tnts.get(&id)
            {
                let mut t = template.clone();
                t.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                t.previous = t.position;
                t.velocity = Vec3::ZERO;
                t.fuse = pose.extra_i32;
                game.tnts.push(t);
            }
        }
    });

    let interp_falling =
        interpolate_entity_poses(&left_frame.falling, &right_frame.falling, alpha);
    game.falling.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_falling {
            if let Some(template) = ring.entity_pool.falling.get(&id) {
                let mut f = template.clone();
                f.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                f.previous = f.position;
                f.velocity = Vec3::ZERO;
                f.age = pose.extra_i32;
                game.falling.push(f);
            }
        }
    });

    let interp_boats = interpolate_entity_poses(&left_frame.boats, &right_frame.boats, alpha);
    game.boats.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_boats {
            if let Some(template) = ring.entity_pool.boats.get(&id) {
                let mut b = template.clone();
                b.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                b.previous = b.position;
                b.velocity = Vec3::ZERO;
                b.yaw = pose.yaw;
                b.previous_yaw = pose.yaw;
                b.hurt_time = pose.extra_i32;
                game.boats.push(b);
            }
        }
    });

    let interp_carts = interpolate_entity_poses(&left_frame.carts, &right_frame.carts, alpha);
    game.carts.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_carts {
            if let Some(template) = ring.entity_pool.carts.get(&id) {
                let mut c = template.clone();
                c.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                c.previous = c.position;
                c.velocity = Vec3::ZERO;
                c.yaw = pose.yaw;
                c.previous_yaw = pose.yaw;
                c.pitch = pose.pitch;
                c.previous_pitch = pose.pitch;
                c.hurt_time = pose.extra_i32;
                game.carts.push(c);
            }
        }
    });

    let interp_proj =
        interpolate_entity_poses(&left_frame.projectiles, &right_frame.projectiles, alpha);
    game.creatures.projectiles.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_proj {
            if let Some(template) = ring.entity_pool.projectiles.get(&id) {
                let mut p = template.clone();
                p.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                p.previous = p.position;
                p.velocity = Vec3::ZERO;
                p.yaw = pose.yaw;
                p.previous_yaw = pose.yaw;
                p.pitch = pose.pitch;
                p.previous_pitch = pose.pitch;
                p.age = pose.extra_i32.max(0) as u32;
                game.creatures.projectiles.push(p);
            }
        }
    });

    let interp_tridents =
        interpolate_entity_poses(&left_frame.tridents, &right_frame.tridents, alpha);
    let registry = game.pack.assets.registry;
    game.tridents.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_tridents {
            if let Some(ts) = ring.entity_pool.tridents.get(&id)
                && let Some(n) = horizon_client::entity_nbt::trident_from_nbt(&ts.nbt)
            {
                let mut tr =
                    crate::game::trident::ThrownTrident::from_nbt(n, &ts.nbt, registry);
                tr.id = id;
                tr.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                tr.previous = tr.position;
                tr.velocity = Vec3::ZERO;
                tr.yaw = pose.yaw;
                tr.pitch = pose.pitch;
                tr.in_ground_time = pose.extra_i32 as u32;
                game.tridents.push(tr);
            }
        }
    });

    let interp_rockets =
        interpolate_entity_poses(&left_frame.rockets, &right_frame.rockets, alpha);
    game.rockets.clear();
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_rockets {
            if let Some(rs) = ring.entity_pool.rockets.get(&id)
                && let Some(rn) =
                    horizon_client::entity_nbt::firework_rocket_from_nbt(&rs.nbt, None)
            {
                let mut r = crate::game::fireworks::Rocket::from_nbt(rn);
                r.id = id;
                r.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                r.previous = r.position;
                r.velocity = Vec3::ZERO;
                r.rotation = [pose.yaw, pose.pitch];
                r.life = pose.extra_i32;
                game.rockets.push(r);
            }
        }
    });

    let interp_crystals =
        interpolate_entity_poses(&left_frame.crystals, &right_frame.crystals, alpha);
    let mut present_crystals = HashSet::new();
    game.crystals.retain_mut(|c| {
        if let Some(pose) = interp_crystals.get(&c.id) {
            present_crystals.insert(c.id);
            c.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
            true
        } else {
            false
        }
    });
    with_scrub_ring(|ring| {
        for (&id, pose) in &interp_crystals {
            if !present_crystals.contains(&id)
                && let Some(template) = ring.entity_pool.crystals.get(&id)
            {
                let mut c = template.clone();
                c.position = Vec3::new(pose.pos[0], pose.pos[1], pose.pos[2]);
                game.crystals.push(c);
            }
        }
    });

    game.paintings.clear();
    for p in chosen_frame.paintings.iter() {
        game.paintings.push(p.clone());
    }

    game.item_frames.clear();
    for f in chosen_frame.item_frames.iter() {
        game.item_frames.push(f.clone());
    }

    game.armor_stands.clear();
    let mut right_stands: FxHashMap<u32, &horizon_client::entities::ArmorStand> =
        FxHashMap::default();
    for rs in right_frame.armor_stands.iter() {
        right_stands.insert(rs.id, rs);
    }
    for ls in left_frame.armor_stands.iter() {
        let mut s = ls.clone();
        if let Some(rs) = right_stands.get(&ls.id) {
            s.position = Vec3::new(
                lerp_f64(ls.position.x, rs.position.x, a64),
                lerp_f64(ls.position.y, rs.position.y, a64),
                lerp_f64(ls.position.z, rs.position.z, a64),
            );
            s.previous = s.position;
            s.yaw = lerp_angle(ls.yaw, rs.yaw, alpha);
            s.previous_yaw = s.yaw;
            if alpha > 0.5 {
                s.equipment = rs.equipment.clone();
                s.pose = rs.pose;
            }
        } else {
            s.previous = s.position;
            s.previous_yaw = s.yaw;
        }
        game.armor_stands.push(s);
    }

    game.cushions.clear();
    for c in chosen_frame.cushions.iter() {
        game.cushions.push(c.clone());
    }

    game.others.clear();
    for o in chosen_frame.others.iter() {
        game.others.push(o.clone());
    }

    if let Some(d_snap) = &chosen_frame.dragon {
        if let Some(d) = d_snap.to_live(game.level.seed) {
            game.dragon.replace(d);
        }
    } else {
        game.dragon = None;
    }

    game.breath_clouds.clear();
    for bs in chosen_frame.breath_clouds.iter() {
        if let Some((_, mut cloud)) = super::super::potions::potion_cloud_from_nbt(&bs.nbt) {
            cloud.id = bs.id;
            cloud.from_dragon = bs.from_dragon;
            cloud.victims = bs.victims.clone();
            game.breath_clouds.push(cloud);
        } else if bs.from_dragon || bs.potion_none {
            game.breath_clouds.push(super::super::dragon::Breath {
                id: bs.id,
                at: bs.at,
                radius: bs.radius,
                age: bs.age,
                duration: bs.duration,
                from_dragon: bs.from_dragon,
                victims: bs.victims.clone(),
                potion: None,
            });
        }
    }

    game.fangs.list.clear();
    for f in chosen_frame.fangs.iter() {
        game.fangs.list.push(f.clone());
    }

    let potion_poses = interpolate_thrown_potions(
        &left_frame.thrown_potions,
        &right_frame.thrown_potions,
        alpha,
    );
    with_scrub_ring(|ring| {
        game.potions
            .rreturn_apply_thrown_preview(&ring.entity_pool.thrown_potions, &potion_poses);
    });

    match (&left_frame.hook, &right_frame.hook) {
        (Some(lh), Some(rh)) if lh.id == rh.id => {
            let hpos = [
                lerp_f64(lh.pos[0], rh.pos[0], a64),
                lerp_f64(lh.pos[1], rh.pos[1], a64),
                lerp_f64(lh.pos[2], rh.pos[2], a64),
            ];
            game.rreturn_restore_hook_full(
                lh.id,
                hpos,
                hpos,
                [0.0; 3],
                0,
                if alpha > 0.5 { rh.nibble } else { lh.nibble },
                0,
                0,
                0.0,
                true,
                if alpha > 0.5 { rh.bobbing } else { lh.bobbing },
            );
        }
        (Some(lh), _) if alpha <= 0.5 => {
            game.rreturn_restore_hook_full(
                lh.id,
                lh.pos,
                lh.pos,
                [0.0; 3],
                0,
                lh.nibble,
                0,
                0,
                0.0,
                true,
                lh.bobbing,
            );
        }
        (_, Some(rh)) if alpha > 0.5 => {
            game.rreturn_restore_hook_full(
                rh.id,
                rh.pos,
                rh.pos,
                [0.0; 3],
                0,
                rh.nibble,
                0,
                0,
                0.0,
                true,
                rh.bobbing,
            );
        }
        _ => {
            game.hook = None;
        }
    }

    if let Some(r) = game.remote.as_mut() {
        r.stepped.clear();
        r.lerps.clear();
        r.cart_lerps.clear();
        r.head_lerps.clear();
    }

    game.destroying.clear();
    for bp in &chosen_frame.break_progress {
        game.destroying
            .insert(bp.breaker, (bp.pos, bp.stage, chosen_frame.game_time));
    }

    let chosen_swing = &chosen_frame.arm_swing;
    if chosen_swing.swinging {
        let anim = lerp_f32(
            left_frame.arm_swing.animation,
            right_frame.arm_swing.animation,
            alpha,
        );
        game.swing.current = Some(horizon_client::first_person::SwingDescription {
            hand: if chosen_swing.hand == 1 {
                horizon_client::first_person::Hand::Off
            } else {
                horizon_client::first_person::Hand::Main
            },
            animation: horizon_client::first_person::SwingAnimation::DEFAULT,
            duration_ticks: chosen_swing.duration.max(1),
        });
        game.swing.animation = anim;
        game.swing.old_animation = anim;
        game.swing.ticks = ((1.0 - anim) * chosen_swing.duration as f32).round() as i32;
    } else {
        game.swing.current = None;
        game.swing.animation = 0.0;
        game.swing.old_animation = 0.0;
        game.swing.ticks = 0;
    }
    game.heights.main = lerp_f32(
        left_frame.arm_swing.height_main,
        right_frame.arm_swing.height_main,
        alpha,
    );
    game.heights.old_main = game.heights.main;
    game.heights.off = lerp_f32(
        left_frame.arm_swing.height_off,
        right_frame.arm_swing.height_off,
        alpha,
    );
    game.heights.old_off = game.heights.off;

    let interpolated_particles =
        interpolate_lossless_particles(&left_particles, &right_particles, alpha);
    game.particles.clear();
    for p in interpolated_particles {
        game.particles.push(p);
    }
    // 1.21.7: re-trigger the apparition by resetting its countdown.
    if !chosen_frame.elder_guardians.is_empty() {
        game.creatures.elder_apparition = super::super::mob_blocks::APPARITION_TICKS;
    }
    let world = &game.world;
    let facts = game.res.facts();
    let collision = game.res.collision();
    let player_vel = game
        .player
        .as_ref()
        .map(|p| ([p.position.x, p.position.y, p.position.z], p.velocity.y));
    let level = horizon_client::particles::ParticleLevel {
        world,
        facts,
        collision,
        player: player_vel,
    };
    game.particles.tick(&level);
    game.particles.sounds.clear();
}

fn apply_mob_pose(live_mob: &mut super::super::Mob, pose: &InterpolatedMobPose) {
    live_mob.position.x = pose.pos[0];
    live_mob.position.y = pose.pos[1];
    live_mob.position.z = pose.pos[2];
    live_mob.previous.x = pose.pos[0];
    live_mob.previous.y = pose.pos[1];
    live_mob.previous.z = pose.pos[2];
    live_mob.velocity = Default::default();
    live_mob.extra.previous_velocity = Default::default();

    live_mob.yaw = pose.yaw;
    live_mob.previous_yaw = pose.yaw;

    live_mob.body_yaw = pose.body_yaw;
    live_mob.previous_body_yaw = pose.body_yaw;

    live_mob.head_yaw = pose.head_yaw;
    live_mob.previous_head_yaw = pose.head_yaw;

    live_mob.head_pitch = pose.head_pitch;
    live_mob.previous_head_pitch = pose.head_pitch;

    live_mob.limb_position = pose.limb_position;
    live_mob.limb_speed = pose.limb_speed;
    live_mob.previous_limb_speed = pose.limb_speed;

    live_mob.swell = pose.swell.round() as i32;
    live_mob.previous_swell = live_mob.swell;

    live_mob.anim.attack_anim = pose.attack_anim;
    live_mob.anim.attack_anim_o = pose.attack_anim;

    live_mob.health = pose.health;
    live_mob.hurt_time = pose.hurt_time;
    live_mob.death_time = pose.death_time;
    live_mob.extra.sheared = pose.sheared;
    live_mob.extra.color = pose.color;
    live_mob.extra.size = pose.size;
}

pub fn interpolate_lossless_particles(
    left_states: &[ParticleTickState],
    right_states: &[ParticleTickState],
    alpha: f32,
) -> Vec<Particle> {
    if left_states.is_empty() && right_states.is_empty() {
        return Vec::new();
    }
    let a64 = f64::from(alpha);
    let mut right_map: FxHashMap<u32, &ParticleTickState> = FxHashMap::default();
    for r in right_states {
        right_map.insert(r.id, r);
    }

    with_scrub_ring(|ring| {
        let mut out = Vec::with_capacity(left_states.len().max(right_states.len()));
        let mut seen = HashSet::with_capacity(left_states.len());

        for l in left_states {
            let Some(template) = ring.particle_templates.get(l.template_id as usize) else {
                continue;
            };
            seen.insert(l.id);
            let mut p = template.clone();
            if let Some(r) = right_map.get(&l.id) {
                let pos = [
                    lerp_f64(l.pos[0], r.pos[0], a64),
                    lerp_f64(l.pos[1], r.pos[1], a64),
                    lerp_f64(l.pos[2], r.pos[2], a64),
                ];
                p.position = pos;
                p.previous = pos;
                p.velocity = [
                    lerp_f64(l.vel[0], r.vel[0], a64),
                    lerp_f64(l.vel[1], r.vel[1], a64),
                    lerp_f64(l.vel[2], r.vel[2], a64),
                ];
                p.size = lerp_f32(l.size, r.size, alpha);
                p.rgba = [
                    lerp_f32(l.rgba[0], r.rgba[0], alpha),
                    lerp_f32(l.rgba[1], r.rgba[1], alpha),
                    lerp_f32(l.rgba[2], r.rgba[2], alpha),
                    lerp_f32(l.rgba[3], r.rgba[3], alpha),
                ];
                p.age = if alpha > 0.5 { r.age } else { l.age };
                out.push(p);
            } else {
                let pos = [
                    l.pos[0] + l.vel[0] * a64,
                    l.pos[1] + l.vel[1] * a64,
                    l.pos[2] + l.vel[2] * a64,
                ];
                p.position = pos;
                p.previous = pos;
                p.size = l.size;
                p.rgba = [
                    l.rgba[0],
                    l.rgba[1],
                    l.rgba[2],
                    (l.rgba[3] * (1.0 - alpha)).clamp(0.0, 1.0),
                ];
                p.age = l.age;
                if p.rgba[3] > 0.01 {
                    out.push(p);
                }
            }
        }

        for r in right_states {
            if seen.contains(&r.id) {
                continue;
            }
            let Some(template) = ring.particle_templates.get(r.template_id as usize) else {
                continue;
            };
            let mut p = template.clone();
            let back = 1.0 - a64;
            let pos = [
                r.pos[0] - r.vel[0] * back,
                r.pos[1] - r.vel[1] * back,
                r.pos[2] - r.vel[2] * back,
            ];
            p.position = pos;
            p.previous = pos;
            p.size = r.size;
            p.rgba = [
                r.rgba[0],
                r.rgba[1],
                r.rgba[2],
                (r.rgba[3] * alpha).clamp(0.0, 1.0),
            ];
            p.age = r.age;
            if p.rgba[3] > 0.01 {
                out.push(p);
            }
        }

        out
    })
}

fn mark_section_dirty_3x3(game: &mut Game<'_>, cx: i32, s_idx: usize, cz: i32) {
    let num_sections = game.world.layout().sections() as i32;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let s = s_idx as i32 + dy;
                if (0..num_sections).contains(&s) {
                    game.world.dirty_sections.insert((cx + dx, s, cz + dz));
                }
            }
        }
    }
}

pub fn apply_block_rewind_to_game(game: &mut Game<'_>, from_tick: i64, to_tick: i64) {
    if from_tick == to_tick {
        return;
    }

    let current_dim = game.dim;
    let mut coalesced_blocks: FxHashMap<(i32, i32, i32), u32> = FxHashMap::default();
    let mut section_swaps: FxHashMap<(i32, i32, usize), Arc<horizon_client::chunk::Section>> =
        FxHashMap::default();
    let mut biome_swaps: FxHashMap<(i32, i32, usize), Arc<horizon_client::chunk::Section>> =
        FxHashMap::default();

    with_scrub_ring(|ring| {
        if ring.frames.is_empty() {
            return;
        }
        if to_tick < from_tick {
            for frame in ring.frames.iter().rev() {
                if frame.game_time <= to_tick {
                    break;
                }
                if frame.game_time <= from_tick && frame.dim == current_dim {
                    for swap in frame.section_swaps.iter().rev() {
                        section_swaps
                            .insert((swap.cx, swap.cz, swap.s_idx), Arc::clone(&swap.old_section));
                    }
                    for b in frame.biome_deltas.iter().rev() {
                        biome_swaps.insert((b.cx, b.cz, b.s_idx), Arc::clone(&b.old_section));
                    }
                    for delta in frame.block_deltas.iter().rev() {
                        coalesced_blocks.insert((delta.x, delta.y, delta.z), delta.old_state);
                    }
                }
            }
        } else {
            for frame in ring.frames.iter() {
                if frame.game_time > to_tick {
                    break;
                }
                if frame.game_time > from_tick && frame.dim == current_dim {
                    for swap in frame.section_swaps.iter() {
                        section_swaps
                            .insert((swap.cx, swap.cz, swap.s_idx), Arc::clone(&swap.new_section));
                    }
                    for b in frame.biome_deltas.iter() {
                        biome_swaps.insert((b.cx, b.cz, b.s_idx), Arc::clone(&b.new_section));
                    }
                    for delta in frame.block_deltas.iter() {
                        coalesced_blocks.insert((delta.x, delta.y, delta.z), delta.new_state);
                    }
                }
            }
        }
    });

    if !section_swaps.is_empty() {
        for ((cx, cz, s_idx), target_sec) in section_swaps {
            if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)).cloned() {
                let mut chunk = (*live_chunk).clone();
                if let Some(sec_slot) = chunk.sections.get_mut(s_idx) {
                    *sec_slot = target_sec;
                }
                game.world.chunks.insert((cx, cz), Arc::new(chunk));
                mark_section_dirty_3x3(game, cx, s_idx, cz);
            }
        }
        game.world.revision = game.world.revision.wrapping_add(1);
    }

    for ((x, y, z), state_id) in coalesced_blocks {
        let _ = game.world.set(x, y, z, BlockStateId(state_id));
    }

    if !biome_swaps.is_empty() {
        for ((cx, cz, s_idx), target_sec) in biome_swaps {
            if let Some(live_chunk) = game.world.chunks.get(&(cx, cz)).cloned() {
                let mut chunk = (*live_chunk).clone();
                if let Some(sec_arc) = chunk.sections.get_mut(s_idx) {
                    Arc::make_mut(sec_arc).biomes = target_sec.biomes.clone();
                }
                game.world.chunks.insert((cx, cz), Arc::new(chunk));
                mark_section_dirty_3x3(game, cx, s_idx, cz);
            }
        }
        game.world.revision = game.world.revision.wrapping_add(1);
    }
}

pub fn apply_timeline_sounds_to_game(
    game: &mut Game<'_>,
    from_tick: i64,
    to_tick: i64,
    jog_accel: f64,
) {
    if from_tick == to_tick {
        return;
    }

    let mut sounds_to_play = Vec::new();
    with_scrub_ring(|ring| {
        if ring.frames.is_empty() {
            return;
        }
        if to_tick < from_tick {
            for frame in ring.frames.iter().rev() {
                if frame.game_time <= to_tick {
                    break;
                }
                if frame.game_time <= from_tick {
                    for s in frame.sounds.iter().rev() {
                        sounds_to_play.push((s.clone(), true));
                    }
                }
            }
        } else {
            for frame in ring.frames.iter() {
                if frame.game_time > to_tick {
                    break;
                }
                if frame.game_time > from_tick {
                    for s in frame.sounds.iter() {
                        sounds_to_play.push((s.clone(), false));
                    }
                }
            }
        }
    });

    if !sounds_to_play.is_empty() {
        play_scrub_sounds(game, sounds_to_play, to_tick, jog_accel);
    }
}


pub struct AnchorClientState {
    pub dim: Dim,
    pub chunks: FxHashMap<(i32, i32), Arc<Chunk>>,
    pub day_time: i64,
    pub weather: Weather,
    pub border: WorldBorder,
    pub boss_overlay: BossOverlay,
    pub sculk_darkness: (f32, f32),
    pub flash: u32,
    pub be_anims: BlockEntityAnims,
    pub moving_pistons: Vec<([i32; 3], horizon_world::piston_shape::MovingPistonState)>,
    pub mobs: horizon_client::join_seq::JoinList<Mob>,
    pub dropped: horizon_client::join_seq::JoinList<ItemEntity>,
    pub orbs: horizon_client::join_seq::JoinList<ExperienceOrb>,
    pub tnts: horizon_client::join_seq::JoinList<PrimedTnt>,
    pub falling: horizon_client::join_seq::JoinList<FallingBlock>,
    pub boats: horizon_client::join_seq::JoinList<Boat>,
    pub carts: horizon_client::join_seq::JoinList<Minecart>,
    pub projectiles:
        horizon_client::join_seq::JoinList<horizon_client::projectiles::Projectile>,
    pub crystals: Vec<Crystal>,
    pub paintings: Vec<Painting>,
    pub item_frames: Vec<ItemFrame>,
    pub armor_stands: horizon_client::join_seq::JoinList<ArmorStand>,
    pub cushions: Vec<Cushion>,
    pub others: Vec<OtherEntity>,
    pub dragon: Option<DragonSnapshot>,
    pub tridents: Vec<TridentSnapshot>,
    pub rockets: Vec<RocketSnapshot>,
    pub breath_clouds: Vec<BreathSnapshot>,
    pub fangs: Vec<super::super::fangs::Fangs>,
    pub thrown_potions: ThrownPotionsSnapshot,
    pub particles: Vec<horizon_client::particles::Particle>,
    pub elder_guardians: Vec<i32>,
    pub player: Option<horizon_client::motion::PlayerMotion>,
    pub yaw: f32,
    pub pitch: f32,
    pub selected: usize,
    pub inventory: Vec<Option<ItemStack>>,
    pub armor: [Option<ItemStack>; 4],
    pub offhand: Option<ItemStack>,
    pub using: Option<(usize, u32)>,
    pub use_duration: i32,
    pub fov_modifier: f32,
    pub walk_dist: f32,
    pub bob: f32,
}

thread_local! {
    static ANCHOR_STATE: RefCell<Option<AnchorClientState>> = const { RefCell::new(None) };
}

fn capture_anchor_client_state(game: &mut Game<'_>) -> AnchorClientState {
    let registry = game.pack.assets.registry;
    let tridents = game
        .tridents
        .iter()
        .map(|t| {
            let uuid = game.persist.uuids.get(&t.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&t.id);
            TridentSnapshot {
                join: t.join,
                id: t.id,
                nbt: t.to_nbt(uuid, registry, raw),
                previous: t.previous,
                in_ground_time: t.in_ground_time,
                no_physics: t.no_physics,
                owner: t.owner,
                guest: t.guest,
            }
        })
        .collect();
    let rockets = game
        .rockets
        .iter()
        .map(|r| {
            let uuid = game.persist.uuids.get(&r.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&r.id);
            RocketSnapshot {
                id: r.id,
                nbt: r.to_nbt(uuid, None, raw),
                attached: r.attached,
                guest: r.guest,
                owner: r.owner,
                attached_to: r.attached_to,
            }
        })
        .collect();
    let breath_clouds = game
        .breath_clouds
        .iter()
        .map(|c| {
            let uuid = game.persist.uuids.get(&c.id).copied().unwrap_or([0; 4]);
            let raw = game.persist.raw.get(&c.id);
            BreathSnapshot {
                id: c.id,
                nbt: super::super::potions::potion_cloud_to_nbt(c, uuid, raw),
                at: c.at,
                radius: c.radius,
                age: c.age,
                duration: c.duration,
                from_dragon: c.from_dragon,
                potion_none: c.potion.is_none(),
                victims: c.victims.clone(),
            }
        })
        .collect();
    AnchorClientState {
        dim: game.dim,
        chunks: (&*game.world.chunks).clone(),
        day_time: game.world.day_time,
        weather: game.world.weather,
        border: game.border.clone(),
        boss_overlay: game.boss_overlay.clone(),
        sculk_darkness: game.sculk.darkness,
        flash: game.flash,
        be_anims: game.be_anims.clone(),
        moving_pistons: game.world.moving_pistons.clone(),
        mobs: game.mobs.clone(),
        dropped: game.dropped.clone(),
        orbs: game.orbs.clone(),
        tnts: game.tnts.clone(),
        falling: game.falling.clone(),
        boats: game.boats.clone(),
        carts: game.carts.clone(),
        projectiles: game.creatures.projectiles.clone(),
        crystals: game.crystals.clone(),
        paintings: game.paintings.clone(),
        item_frames: game.item_frames.clone(),
        armor_stands: game.armor_stands.clone(),
        cushions: game.cushions.clone(),
        others: game.others.clone(),
        dragon: game.dragon.as_ref().map(DragonSnapshot::from_live),
        tridents,
        rockets,
        breath_clouds,
        fangs: game.fangs.list.clone(),
        thrown_potions: game.potions.rreturn_capture_thrown(),
        particles: game.particles.live().iter().cloned().collect(),
        elder_guardians: if game.creatures.elder_apparition > 0 {
            vec![game.creatures.elder_apparition]
        } else {
            Vec::new()
        },
        player: game.player.clone(),
        yaw: game.yaw,
        pitch: game.pitch,
        selected: game.selected,
        inventory: game.inventory.clone(),
        armor: game.armor.clone(),
        offhand: game.offhand.clone(),
        using: game.using,
        use_duration: game.use_duration,
        fov_modifier: game.view.fov_modifier,
        walk_dist: game.avatar.walk_dist,
        bob: game.avatar.bob,
    }
}

fn restore_anchor_client_state(game: &mut Game<'_>, anchor: AnchorClientState) {
    if game.dim != anchor.dim {
        game.dim = anchor.dim;
        game.world.chunks = Default::default();
        let num_sections = game.world.layout().sections() as i32;
        for ((cx, cz), chunk) in anchor.chunks {
            game.world.chunks.insert((cx, cz), chunk);
            for s in 0..num_sections {
                game.world.dirty_sections.insert((cx, s, cz));
            }
        }
        game.world.revision = game.world.revision.wrapping_add(1);
    }
    game.world.day_time = anchor.day_time;
    game.world.weather = anchor.weather;
    game.border = anchor.border;
    game.boss_overlay = anchor.boss_overlay;
    game.sculk.darkness = anchor.sculk_darkness;
    game.flash = anchor.flash;
    let kinds = std::mem::take(&mut game.be_anims.kinds);
    game.be_anims = anchor.be_anims;
    if game.be_anims.kinds.is_empty() {
        game.be_anims.kinds = kinds;
    }
    game.world.moving_pistons = anchor.moving_pistons;
    game.mobs = anchor.mobs;
    game.dropped = anchor.dropped;
    game.orbs = anchor.orbs;
    game.tnts = anchor.tnts;
    game.falling = anchor.falling;
    game.boats = anchor.boats;
    game.carts = anchor.carts;
    game.creatures.projectiles = anchor.projectiles;
    game.crystals = anchor.crystals;
    game.paintings = anchor.paintings;
    game.item_frames = anchor.item_frames;
    game.armor_stands = anchor.armor_stands;
    game.cushions = anchor.cushions;
    game.others = anchor.others;
    if let Some(d) = anchor.dragon.and_then(|ds| ds.to_live(game.level.seed)) {
        game.dragon.replace(d);
    } else {
        game.dragon = None;
    }
    let registry = game.pack.assets.registry;
    game.tridents.clear();
    for ts in &anchor.tridents {
        if let Some(n) = horizon_client::entity_nbt::trident_from_nbt(&ts.nbt) {
            let mut t = crate::game::trident::ThrownTrident::from_nbt(n, &ts.nbt, registry);
            t.id = ts.id;
            t.previous = ts.previous;
            t.in_ground_time = ts.in_ground_time;
            t.no_physics = ts.no_physics;
            t.owner = ts.owner;
            t.guest = ts.guest;
            game.tridents.push(t);
        }
    }
    game.rockets.clear();
    for rs in &anchor.rockets {
        if let Some(rn) = horizon_client::entity_nbt::firework_rocket_from_nbt(&rs.nbt, None) {
            let mut r = crate::game::fireworks::Rocket::from_nbt(rn);
            r.id = rs.id;
            r.attached = rs.attached;
            r.guest = rs.guest;
            r.owner = rs.owner;
            r.attached_to = rs.attached_to;
            game.rockets.push(r);
        }
    }
    game.breath_clouds.clear();
    for bs in &anchor.breath_clouds {
        if let Some((_, mut cloud)) = super::super::potions::potion_cloud_from_nbt(&bs.nbt) {
            cloud.id = bs.id;
            cloud.from_dragon = bs.from_dragon;
            cloud.victims = bs.victims.clone();
            game.breath_clouds.push(cloud);
        } else if bs.from_dragon || bs.potion_none {
            game.breath_clouds.push(super::super::dragon::Breath {
                id: bs.id,
                at: bs.at,
                radius: bs.radius,
                age: bs.age,
                duration: bs.duration,
                from_dragon: bs.from_dragon,
                victims: bs.victims.clone(),
                potion: None,
            });
        }
    }
    game.fangs.list = anchor.fangs;
    game.potions.rreturn_restore_thrown(&anchor.thrown_potions);
    game.particles.clear();
    for p in anchor.particles {
        game.particles.push(p);
    }
    // 1.21.7: re-trigger the apparition by resetting its countdown.
    if !anchor.elder_guardians.is_empty() {
        game.creatures.elder_apparition = super::super::mob_blocks::APPARITION_TICKS;
    }
    let level = horizon_client::particles::ParticleLevel {
        world: &game.world,
        facts: game.res.facts(),
        collision: game.res.collision(),
        player: anchor
            .player
            .as_ref()
            .map(|p| ([p.position.x, p.position.y, p.position.z], p.velocity.y)),
    };
    game.particles.tick(&level);
    game.particles.sounds.clear();
    game.player = anchor.player;
    game.yaw = anchor.yaw;
    game.pitch = anchor.pitch;
    game.selected = anchor.selected;
    game.inventory = anchor.inventory;
    game.armor = anchor.armor;
    game.offhand = anchor.offhand;
    game.using = anchor.using;
    game.use_duration = anchor.use_duration;
    game.view.fov_modifier = anchor.fov_modifier;
    game.view.old_fov_modifier = anchor.fov_modifier;
    game.avatar.walk_dist = anchor.walk_dist;
    game.avatar.walk_dist_o = anchor.walk_dist;
    game.avatar.bob = anchor.bob;
    game.avatar.bob_o = anchor.bob;
    game.snap_player_model_pitch();
}

pub struct ScrubSession {
    pub active: bool,
    pub anchor_tick: i64,
    pub min_tick: i64,
    pub current_time: f64,
    pub target_time: f64,
    pub last_scroll_time: Option<Instant>,
    pub jog_accel: f64,
    pub start_time: Option<Instant>,
    pub applied_block_tick: i64,
    pub was_frozen_before_scrub: bool,
    pub server_was_frozen_before_scrub: bool,
}

impl Default for ScrubSession {
    fn default() -> Self {
        Self {
            active: false,
            anchor_tick: 0,
            min_tick: 0,
            current_time: 0.0,
            target_time: 0.0,
            last_scroll_time: None,
            jog_accel: 1.0,
            start_time: None,
            applied_block_tick: 0,
            was_frozen_before_scrub: false,
            server_was_frozen_before_scrub: false,
        }
    }
}

static SESSION: OnceLock<Mutex<ScrubSession>> = OnceLock::new();
static SCRUB_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn session_lock() -> &'static Mutex<ScrubSession> {
    SESSION.get_or_init(|| Mutex::new(ScrubSession::default()))
}

pub fn is_scrubbing() -> bool {
    SCRUB_ACTIVE.load(std::sync::atomic::Ordering::Acquire)
}

pub fn snap_scrub_time_to_target() {
    if let Ok(mut s) = session_lock().lock() {
        s.current_time = s.target_time;
    }
}

pub fn is_held_scrub(min_ms: u128) -> bool {
    let s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };
    if !s.active {
        return false;
    }
    s.start_time
        .map(|t| t.elapsed().as_millis() >= min_ms)
        .unwrap_or(false)
}

pub fn get_scrub_info() -> Option<(f64, i64, i64)> {
    let s = session_lock().lock().ok()?;
    if !s.active {
        return None;
    }
    Some((s.current_time, s.min_tick, s.anchor_tick))
}

pub fn step_scrub_ticks(ticks: f64) {
    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    if !s.active {
        return;
    }
    s.target_time = (s.target_time + ticks).clamp(s.min_tick as f64, s.anchor_tick as f64);
}

pub fn start_scrub(game: &mut Game<'_>) {
    if !with_state(|st| st.scrub_enabled) {
        mod_chat(game, &tr("command.rreturn.scrub.disabled"));
        return;
    }
    if !has_level_4_permission(game, None) {
        mod_chat(game, &tr("command.rreturn.no_permission"));
        return;
    }
    if game.remote.is_some() && game.integrated.is_none() {
        mod_chat(game, &tr("command.rreturn.no_permission"));
        return;
    }
    let server_range = if let Some(server) = &game.integrated {
        server.call(|_| server_scrub_time_range()).flatten()
    } else {
        server_scrub_time_range()
    };

    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    if s.active {
        return;
    }

    let now_tick = game.world.game_time;
    let client_range = with_scrub_ring(|r| r.time_range());

    let (min_tick, max_tick) = match (client_range, server_range) {
        (Some((cmin, cmax)), Some((smin, smax))) => (cmin.max(smin), cmax.max(smax)),
        (Some(cr), None) => cr,
        (None, Some(sr)) => sr,
        (None, None) => (now_tick, now_tick),
    };

    s.active = true;
    s.anchor_tick = now_tick.max(max_tick);
    s.min_tick = min_tick.min(s.anchor_tick);
    s.current_time = s.anchor_tick as f64;
    s.target_time = s.current_time;
    s.last_scroll_time = None;
    s.jog_accel = 1.0;
    s.start_time = Some(Instant::now());
    s.applied_block_tick = s.anchor_tick;
    s.was_frozen_before_scrub = game.clock.frozen();
    let was_frozen = s.was_frozen_before_scrub;
    let start_t = s.current_time;
    SCRUB_ACTIVE.store(true, std::sync::atomic::Ordering::Release);
    drop(s);

    let anchor_snapshot = capture_anchor_client_state(game);
    ANCHOR_STATE.with(|cell| {
        *cell.borrow_mut() = Some(anchor_snapshot);
    });

    with_scrub_ring_mut(|r| {
        if r.reference_chunks.is_empty() {
            r.reference_chunks = (&*game.world.chunks).clone();
            r.last_world_revision = game.world.revision;
        }
    });

    game.stop_mining();
    if let Some(c) = game.audio.capture.as_mut() {
        c.clear();
    }
    game.clock.set_frozen(true);

    let srv_frozen = if let Some(server) = &game.integrated {
        server
            .call(|srv| {
                let prev = srv.clock.frozen();
                srv.clock.set_frozen(true);
                if let Some(host) = srv.lan.as_ref() {
                    let pkt = C::TickingState(play::TickingState {
                        rate: srv.clock.rate(),
                        frozen: true,
                    });
                    host.hub.broadcast_level(&pkt);
                }
                prev
            })
            .unwrap_or(false)
    } else {
        was_frozen
    };
    if let Ok(mut s) = session_lock().lock() {
        s.server_was_frozen_before_scrub = srv_frozen;
    }

    if let Some(r) = game.remote.as_mut() {
        r.stepped.clear();
        r.lerps.clear();
        r.cart_lerps.clear();
        r.head_lerps.clear();
    }

    apply_interpolated_poses_to_game(game, start_t);
}

pub fn on_mouse_scroll(_game: &mut Game<'_>, scroll: [f64; 2], accumulated: [i32; 2]) -> bool {
    if !with_state(|st| st.scrub_enabled) {
        return false;
    }
    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };
    if !s.active {
        return false;
    }

    let wheel_y = if scroll[1].abs() > 1e-4 {
        scroll[1]
    } else if accumulated[1] != 0 {
        f64::from(accumulated[1])
    } else {
        return true;
    };

    let now = Instant::now();
    if let Some(prev) = s.last_scroll_time {
        let dt_ms = now.duration_since(prev).as_millis();
        if dt_ms < 60 {
            s.jog_accel = (s.jog_accel + 0.8).min(20.0);
        } else if dt_ms > 200 {
            s.jog_accel = 1.0;
        }
    } else {
        s.jog_accel = 1.0;
    }
    s.last_scroll_time = Some(now);

    let step = wheel_y * s.jog_accel * 1.5;
    s.target_time = (s.target_time + step).clamp(s.min_tick as f64, s.anchor_tick as f64);
    drop(s);

    true
}

pub fn on_frame_render_pre(game: &mut Game<'_>, _world_partial: f32, _partial: f32) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    if !s.active {
        return;
    }

    let diff = s.target_time - s.current_time;
    if diff.abs() > 1e-3 {
        s.current_time += diff * 0.35;
    } else {
        s.current_time = s.target_time;
    }

    let target_t = s.current_time;
    let old_applied = s.applied_block_tick;
    let new_applied = target_t.round() as i64;
    let accel = s.jog_accel;
    s.applied_block_tick = new_applied;
    drop(s);

    let t_frame_start = std::time::Instant::now();
    apply_interpolated_poses_to_game(game, target_t);
    let mut block_rewind_us = 0;
    if old_applied != new_applied {
        let t_br_0 = std::time::Instant::now();
        apply_block_rewind_to_game(game, old_applied, new_applied);
        block_rewind_us = t_br_0.elapsed().as_micros() as u64;
        apply_timeline_sounds_to_game(game, old_applied, new_applied, accel);
    }
    let total_render_us = t_frame_start.elapsed().as_micros() as u64;
    record_frame_render_perf(
        total_render_us,
        0,
        0,
        0,
        0,
        block_rewind_us,
        0,
    );
}

pub fn commit_scrub(game: &mut Game<'_>) {
    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    if !s.active {
        return;
    }

    let final_tick = s.current_time.round() as i64;
    let anchor = s.anchor_tick;
    let final_time = s.current_time;
    let was_frozen = s.was_frozen_before_scrub;
    let srv_was_frozen = s.server_was_frozen_before_scrub;
    s.active = false;
    SCRUB_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
    s.start_time = None;
    s.jog_accel = 1.0;
    s.applied_block_tick = final_tick;
    drop(s);

    let saved_anchor = ANCHOR_STATE.with(|cell| cell.borrow_mut().take());

    if final_tick < anchor {
        let t_commit_start = std::time::Instant::now();
        apply_interpolated_poses_to_game(game, final_time);

        let (did_rollback, restored_frozen, mat_us, srb_us) = if let Some(server) = &game.integrated {
            server
                .call(move |srv| {
                    let t_mat_0 = std::time::Instant::now();
                    if let Some((snap, touched_unloaded, future_region_files)) =
                        materialize_server_scrub(srv, final_tick)
                    {
                        let mat_us = t_mat_0.elapsed().as_micros() as u64;
                        let t_srb_0 = std::time::Instant::now();
                        let ok = apply_timeline_snapshot_on_server(
                            srv,
                            &snap,
                            RollbackOrigin::ScrubSnapshot {
                                target_tick: final_tick,
                                touched_unloaded,
                                future_region_files,
                            },
                        );
                        let srb_us = t_srb_0.elapsed().as_micros() as u64;
                        if ok {
                            truncate_server_scrub_after(snap.game_time);
                        }
                        let frozen = srv.clock.frozen();
                        if let Some(host) = srv.lan.as_ref() {
                            let pkt = C::TickingState(play::TickingState {
                                rate: srv.clock.rate(),
                                frozen,
                            });
                            host.hub.broadcast_level(&pkt);
                        }
                        (ok, frozen, mat_us, srb_us)
                    } else {
                        srv.clock.set_frozen(srv_was_frozen);
                        (false, srv_was_frozen, 0, 0)
                    }
                })
                .unwrap_or((false, was_frozen, 0, 0))
        } else {
            let t_mat_0 = std::time::Instant::now();
            if let Some((snap, touched_unloaded, future_region_files)) =
                materialize_server_scrub(game, final_tick)
            {
                let mat_us = t_mat_0.elapsed().as_micros() as u64;
                let t_srb_0 = std::time::Instant::now();
                let ok = apply_timeline_snapshot_on_server(
                    game,
                    &snap,
                    RollbackOrigin::ScrubSnapshot {
                        target_tick: final_tick,
                        touched_unloaded,
                        future_region_files,
                    },
                );
                let srb_us = t_srb_0.elapsed().as_micros() as u64;
                if ok {
                    truncate_server_scrub_after(snap.game_time);
                }
                (ok, game.clock.frozen(), mat_us, srb_us)
            } else {
                (false, was_frozen, 0, 0)
            }
        };

        let mut crb_us = 0;
        if did_rollback {
            game.close_container();
            game.screen = super::super::Screen::Playing;
            let t_crb_0 = std::time::Instant::now();
            apply_client_level_rollback(game, "scrub");
            crb_us = t_crb_0.elapsed().as_micros() as u64;
        } else if let Some(anchor_state) = saved_anchor {
            restore_anchor_client_state(game, anchor_state);
        }

        let total_commit_us = t_commit_start.elapsed().as_micros() as u64;
        record_commit_perf(total_commit_us, mat_us, srb_us, crb_us);

        game.clock.set_frozen(restored_frozen);

        with_scrub_ring_mut(|r| {
            r.frames.retain(|f| f.game_time <= final_tick);
            r.checkpoint_markers.retain(|&t| t <= final_tick);
            r.dim_markers.retain(|&(t, _)| t <= final_tick);
            r.damage_markers.retain(|&t| t <= final_tick);
            r.reference_chunks = (&*game.world.chunks).clone();
            r.last_world_revision = game.world.revision;
            r.last_dim = Some(game.dim);
        });
        rrtl_truncate_client_after(final_tick);
        horizon_threads::release_free_memory();

        let dt = (anchor - final_tick) as f64 / 20.0;
        let dt_str = format!("{:.1}", dt);
        mod_chat(game, &tr_args("message.rreturn.scrub.commit", &[&dt_str]));
    } else {
        if let Some(anchor_state) = saved_anchor {
            restore_anchor_client_state(game, anchor_state);
        }
        game.clock.set_frozen(was_frozen);
        if let Some(server) = &game.integrated {
            server.call(move |srv| {
                srv.clock.set_frozen(srv_was_frozen);
                if let Some(host) = srv.lan.as_ref() {
                    let pkt = C::TickingState(play::TickingState {
                        rate: srv.clock.rate(),
                        frozen: srv_was_frozen,
                    });
                    host.hub.broadcast_level(&pkt);
                }
            });
        }
        with_scrub_ring_mut(|r| {
            r.reference_chunks = (&*game.world.chunks).clone();
            r.last_world_revision = game.world.revision;
        });
    }
}

pub fn cancel_scrub(game: &mut Game<'_>) {
    let mut s = match session_lock().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };
    if !s.active {
        return;
    }

    let anchor = s.anchor_tick;
    let applied = s.applied_block_tick;
    let was_frozen = s.was_frozen_before_scrub;
    let srv_was_frozen = s.server_was_frozen_before_scrub;
    s.active = false;
    SCRUB_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
    s.start_time = None;
    s.current_time = anchor as f64;
    s.target_time = anchor as f64;
    s.applied_block_tick = anchor;
    drop(s);


    if applied != anchor {
        apply_block_rewind_to_game(game, applied, anchor);
    }

    let saved_anchor = ANCHOR_STATE.with(|cell| cell.borrow_mut().take());
    if let Some(anchor_state) = saved_anchor {
        restore_anchor_client_state(game, anchor_state);
    } else {
        apply_interpolated_poses_to_game(game, anchor as f64);
    }

    with_scrub_ring_mut(|r| {
        r.reference_chunks = (&*game.world.chunks).clone();
        r.last_world_revision = game.world.revision;
    });

    game.clock.set_frozen(was_frozen);
    if let Some(server) = &game.integrated {
        server.call(move |srv| {
            srv.clock.set_frozen(srv_was_frozen);
            if let Some(host) = srv.lan.as_ref() {
                let pkt = C::TickingState(play::TickingState {
                    rate: srv.clock.rate(),
                    frozen: srv_was_frozen,
                });
                host.hub.broadcast_level(&pkt);
            }
        });
    }
    mod_chat(game, &tr("message.rreturn.scrub.cancel"));
}

pub fn render_hud(game: &Game<'_>, draw: &mut horizon_client::hud::HudBatch) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    let Some((curr, min_t, max_t)) = get_scrub_info() else {
        return;
    };

    let w = draw.width;
    let h = draw.height;
    if w < 100.0 || h < 100.0 {
        return;
    }

    let box_w = 380.0f32;
    let box_h = 46.0f32;
    let x = (w - box_w) * 0.5;
    let y = h - box_h - 40.0;

    game.native_fill(draw, [x, y, box_w, box_h], 0xCC101018);
    game.native_fill(draw, [x, y, box_w, 2.0], 0xFF00D2FF);

    let bar_x = x + 12.0;
    let bar_y = y + 26.0;
    let bar_w = box_w - 24.0;
    let bar_h = 5.0;
    game.native_fill(draw, [bar_x, bar_y, bar_w, bar_h], 0x80303038);

    let total_range = (max_t - min_t).max(1) as f64;

    with_scrub_ring(|ring| {
        for &cp_t in &ring.checkpoint_markers {
            if cp_t >= min_t && cp_t <= max_t {
                let frac = ((cp_t - min_t) as f64 / total_range).clamp(0.0, 1.0) as f32;
                let mx = bar_x + bar_w * frac;
                game.native_fill(draw, [mx - 1.0, bar_y - 3.0, 2.0, bar_h + 6.0], 0xFFFFD700);
            }
        }
        for &(dim_t, dim) in &ring.dim_markers {
            if dim_t >= min_t && dim_t <= max_t {
                let frac = ((dim_t - min_t) as f64 / total_range).clamp(0.0, 1.0) as f32;
                let mx = bar_x + bar_w * frac;
                let color = match dim {
                    Dim::Overworld => 0xFF44DD55,
                    Dim::Nether => 0xFFCC44FF,
                    Dim::End => 0xFFFFFF55,
                };
                game.native_fill(draw, [mx - 1.0, bar_y - 2.0, 2.0, bar_h + 4.0], color);
            }
        }
        for &dmg_t in &ring.damage_markers {
            if dmg_t >= min_t && dmg_t <= max_t {
                let frac = ((dmg_t - min_t) as f64 / total_range).clamp(0.0, 1.0) as f32;
                let mx = bar_x + bar_w * frac;
                game.native_fill(draw, [mx, bar_y - 1.0, 2.0, bar_h + 2.0], 0xFFFF3333);
            }
        }
    });

    let progress = ((curr - min_t as f64) / total_range).clamp(0.0, 1.0) as f32;
    let fill_w = bar_w * progress;
    game.native_fill(draw, [bar_x, bar_y, fill_w, bar_h], 0xFF00E5FF);
    let pip_x = (bar_x + fill_w - 2.0).clamp(bar_x, bar_x + bar_w - 4.0);
    game.native_fill(draw, [pip_x, bar_y - 2.0, 4.0, bar_h + 4.0], 0xFFFFFFFF);

    let delta_ticks = (curr - max_t as f64).round() as i64;
    let delta_sec = (delta_ticks as f64) / 20.0;
    let abs_sec = delta_sec.abs();
    let mins = (abs_sec / 60.0).floor() as i64;
    let secs = abs_sec % 60.0;

    let dim_tag = match game.dim {
        Dim::Overworld => "OW",
        Dim::Nether => "NETHER",
        Dim::End => "END",
    };

    let time_str = format!(
        "{} {:02}:{:04.1}s [{}]",
        if delta_ticks < 0 { "REWIND" } else { "LIVE" },
        mins,
        secs,
        dim_tag
    );
    let hint_str = "[Wheel/A/D] Scrub  [U/Enter] Apply  [Esc] Cancel";

    game.native_text(draw, &time_str, [x + 12.0, y + 8.0], 0xFFFFFFFF, true);
    game.native_text(draw, hint_str, [x + 168.0, y + 8.0], 0xFFAAAAAA, false);
}


#[derive(Default, Clone)]
pub struct SubCounter {
    pub count: u64,
    pub total_us: u64,
    pub max_us: u64,
    pub min_us: u64,
}

impl SubCounter {
    pub fn record(&mut self, us: u64) {
        self.count += 1;
        self.total_us += us;
        self.max_us = self.max_us.max(us);
        if self.min_us == 0 || us < self.min_us {
            self.min_us = us;
        }
    }

    pub fn avg_ms(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            (self.total_us as f64 / self.count as f64) / 1000.0
        }
    }

    pub fn max_ms(&self) -> f64 {
        self.max_us as f64 / 1000.0
    }

    pub fn min_ms(&self) -> f64 {
        self.min_us as f64 / 1000.0
    }
}

#[derive(Default)]
pub struct ServerTickPerf {
    pub total: SubCounter,
    pub unloaded_scan: SubCounter,
    pub raw_capture: SubCounter,
    pub raw_chunks: SubCounter,
    pub raw_mobs: SubCounter,
    pub raw_entities: SubCounter,
    pub globals_pack: SubCounter,
    pub cow_process: SubCounter,
}

#[derive(Default)]
pub struct ClientTickPerf {
    pub total: SubCounter,
    pub deltas: SubCounter,
    pub entity_pool: SubCounter,
    pub poses: SubCounter,
    pub particles: SubCounter,
    pub misc: SubCounter,
}

#[derive(Default)]
pub struct FrameRenderPerf {
    pub total: SubCounter,
    pub frame_lookup: SubCounter,
    pub frame_clone: SubCounter,
    pub mob_lerp: SubCounter,
    pub particles_sim: SubCounter,
    pub block_rewind: SubCounter,
    pub be_anims: SubCounter,
}

#[derive(Default)]
pub struct CommitPerf {
    pub total: SubCounter,
    pub materialize: SubCounter,
    pub server_rollback: SubCounter,
    pub client_rollback: SubCounter,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StatmMem {
    pub vmsize_kb: u64,
    pub vmrss_kb: u64,
}

impl StatmMem {
    pub fn current() -> Self {
        if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
            let mut parts = s.split_ascii_whitespace();
            if let (Some(size_str), Some(rss_str)) = (parts.next(), parts.next()) {
                if let (Ok(pages), Ok(rss)) = (size_str.parse::<u64>(), rss_str.parse::<u64>()) {
                    return StatmMem {
                        vmsize_kb: pages * 4,
                        vmrss_kb: rss * 4,
                    };
                }
            }
        }
        StatmMem::default()
    }

    pub fn delta_rss_kb(&self, before: &StatmMem) -> i64 {
        self.vmrss_kb as i64 - before.vmrss_kb as i64
    }

    pub fn delta_size_kb(&self, before: &StatmMem) -> i64 {
        self.vmsize_kb as i64 - before.vmsize_kb as i64
    }
}

#[derive(Default, Clone)]
pub struct MemBucketAcc {
    pub delta_rss_kb: i64,
    pub delta_size_kb: i64,
    pub count: u64,
}

impl MemBucketAcc {
    pub fn add(&mut self, rss_kb: i64, size_kb: i64) {
        self.delta_rss_kb += rss_kb;
        self.delta_size_kb += size_kb;
        self.count += 1;
    }

    pub fn reset(&mut self) {
        self.delta_rss_kb = 0;
        self.delta_size_kb = 0;
        self.count = 0;
    }

    pub fn mb_rss(&self) -> f64 {
        self.delta_rss_kb as f64 / 1024.0
    }

    pub fn mb_size(&self) -> f64 {
        self.delta_size_kb as f64 / 1024.0
    }
}

#[derive(Default)]
pub struct ScrubMemDiagnostics {
    pub window_ticks: u32,
    pub window_start_tick: i64,
    pub window_start_mem: Option<StatmMem>,
    pub last_server_tick_end_mem: Option<StatmMem>,

    pub outside_rreturn: MemBucketAcc,
    pub server_unloaded: MemBucketAcc,
    pub server_globals: MemBucketAcc,
    pub server_cow_chunks: MemBucketAcc,
    pub server_cow_block_entities: MemBucketAcc,
    pub server_cow_mobs: MemBucketAcc,
    pub server_cow_persist: MemBucketAcc,
    pub server_cow_ticks: MemBucketAcc,
    pub server_cow_other: MemBucketAcc,
    pub client_record_tick: MemBucketAcc,

    pub baselines_count: usize,
    pub history_entries_count: usize,
    pub cow_chunks_total: usize,
    pub cow_chunks_changes: usize,
    pub be_total: usize,
    pub be_cloned_ticks: u32,
    pub mobs_count: usize,
    pub persist_raw_count: usize,
    pub client_frames: usize,
    pub client_particles: usize,
}

pub fn append_diag_log(text: &str) {
    let _ = std::fs::create_dir_all("logs/rreturn");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open("logs/rreturn/rreturn.log") {
        let _ = writeln!(f, "{}", text);
    }
    log::info!("{}", text);
    eprintln!("{}", text);
}

fn log_mem_alert(tick: i64, step: &str, delta_rss_kb: i64, current_mem: StatmMem, details: &str) {
    let msg = format!(
        "[RRETURN MEM SPIKE] Tick {}: {} spiked +{:.2} MB RSS (Current VmRSS: {:.1} MB, VmSize: {:.1} MB) | {}",
        tick,
        step,
        delta_rss_kb as f64 / 1024.0,
        current_mem.vmrss_kb as f64 / 1024.0,
        current_mem.vmsize_kb as f64 / 1024.0,
        details
    );
    append_diag_log(&msg);
}

fn flush_window_summary(d: &mut ScrubMemDiagnostics, current_tick: i64, cur_mem: StatmMem) {
    if d.window_ticks == 0 {
        return;
    }
    let start_mem = d.window_start_mem.unwrap_or(cur_mem);
    let total_rss_delta_mb = cur_mem.delta_rss_kb(&start_mem) as f64 / 1024.0;
    let total_size_delta_mb = cur_mem.delta_size_kb(&start_mem) as f64 / 1024.0;
    let mi_live_mb = horizon_threads::process_memory::resident_bytes()
        .map(|b| b as f64 / 1_048_576.0)
        .unwrap_or(0.0);
    let (mi_commit, _) = horizon_threads::allocator_commit();
    let mi_commit_mb = mi_commit as f64 / 1_048_576.0;
    let rrtl = rrtl_memory_stats();
    let mob_ratio = if rrtl.server_ram_bytes + rrtl.server_disk_bytes > 0 {
        rrtl.server_raw_bytes as f64 / (rrtl.server_ram_bytes + rrtl.server_disk_bytes) as f64
    } else {
        1.0
    };

    let summary = format!(
        "[RRETURN MEM SUMMARY] Ticks {}..{} ({} ticks) | VmRSS: {:.1} MB ({:+.1} MB) | mi_live: {:.1} MB | mi_commit: {:.1} MB | VmSize: {:.1} MB ({:+.1} MB)\n\
         ├── RRTL (branch #{} / {} branches): srv_ram={:.2} MB, srv_disk={:.2} MB ({:.1}x, {} segs) | cli_ram={:.2} MB, cli_disk={:.2} MB ({} segs, {} spills)\n\
         ├── outside_rreturn:       {:+.2} MB RSS ({:+.2} MB size)\n\
         ├── server.unloaded:       {:+.2} MB RSS (baselines: {}, history: {})\n\
         ├── server.globals:        {:+.2} MB RSS (raw persist: {})\n\
         ├── server.cow.chunks:     {:+.2} MB RSS (live: {}, changes: {})\n\
         ├── server.cow.block_ents: {:+.2} MB RSS (changed: {}, dirty {}/{} ticks)\n\
         ├── server.cow.mobs:       {:+.2} MB RSS (changed: {})\n\
         ├── server.cow.persist:    {:+.2} MB RSS\n\
         ├── server.cow.ticks:      {:+.2} MB RSS\n\
         ├── server.cow.other:      {:+.2} MB RSS\n\
         └── client.record_tick:    {:+.2} MB RSS (frames: {}, particles: {})",
        d.window_start_tick,
        current_tick,
        d.window_ticks,
        cur_mem.vmrss_kb as f64 / 1024.0,
        total_rss_delta_mb,
        mi_live_mb,
        mi_commit_mb,
        cur_mem.vmsize_kb as f64 / 1024.0,
        total_size_delta_mb,
        rrtl.active_branch_id,
        rrtl.branch_count,
        rrtl.server_ram_bytes as f64 / 1_048_576.0,
        rrtl.server_disk_bytes as f64 / 1_048_576.0,
        mob_ratio,
        rrtl.server_sealed_segments,
        rrtl.client_ram_bytes as f64 / 1_048_576.0,
        rrtl.client_disk_bytes as f64 / 1_048_576.0,
        rrtl.client_sealed_segments,
        rrtl.spilled_blobs,
        d.outside_rreturn.mb_rss(),
        d.outside_rreturn.mb_size(),
        d.server_unloaded.mb_rss(),
        d.baselines_count,
        d.history_entries_count,
        d.server_globals.mb_rss(),
        d.persist_raw_count,
        d.server_cow_chunks.mb_rss(),
        d.cow_chunks_total,
        d.cow_chunks_changes,
        d.server_cow_block_entities.mb_rss(),
        d.be_total,
        d.be_cloned_ticks,
        d.window_ticks,
        d.server_cow_mobs.mb_rss(),
        d.mobs_count,
        d.server_cow_persist.mb_rss(),
        d.server_cow_ticks.mb_rss(),
        d.server_cow_other.mb_rss(),
        d.client_record_tick.mb_rss(),
        d.client_frames,
        d.client_particles,
    );

    append_diag_log(&summary);

    d.window_ticks = 0;
    d.window_start_tick = current_tick;
    d.window_start_mem = Some(cur_mem);
    d.outside_rreturn.reset();
    d.server_unloaded.reset();
    d.server_globals.reset();
    d.server_cow_chunks.reset();
    d.server_cow_block_entities.reset();
    d.server_cow_mobs.reset();
    d.server_cow_persist.reset();
    d.server_cow_ticks.reset();
    d.server_cow_other.reset();
    d.client_record_tick.reset();
    d.be_cloned_ticks = 0;
}

#[derive(Default)]
pub struct ScrubPerfState {
    pub server_tick: ServerTickPerf,
    pub client_tick: ClientTickPerf,
    pub frame_render: FrameRenderPerf,
    pub commit: CommitPerf,
    pub mem_diag: ScrubMemDiagnostics,
}

static PERF_STATE: Mutex<Option<ScrubPerfState>> = Mutex::new(None);

fn with_perf<F: FnOnce(&mut ScrubPerfState)>(f: F) {
    if let Ok(mut guard) = PERF_STATE.lock() {
        let state = guard.get_or_insert_with(ScrubPerfState::default);
        f(state);
    }
}

pub fn record_server_tick_perf(
    total_us: u64,
    unloaded_us: u64,
    raw_capture_us: u64,
    globals_us: u64,
    cow_us: u64,
) {
    with_perf(|s| {
        s.server_tick.total.record(total_us);
        s.server_tick.unloaded_scan.record(unloaded_us);
        s.server_tick.raw_capture.record(raw_capture_us);
        s.server_tick.globals_pack.record(globals_us);
        s.server_tick.cow_process.record(cow_us);
    });
}

pub fn record_raw_capture_sub_perf(chunks_us: u64, mobs_us: u64, entities_us: u64) {
    with_perf(|s| {
        s.server_tick.raw_chunks.record(chunks_us);
        s.server_tick.raw_mobs.record(mobs_us);
        s.server_tick.raw_entities.record(entities_us);
    });
}

pub fn record_client_tick_perf(
    total_us: u64,
    deltas_us: u64,
    entity_pool_us: u64,
    poses_us: u64,
    particles_us: u64,
    misc_us: u64,
) {
    with_perf(|s| {
        s.client_tick.total.record(total_us);
        s.client_tick.deltas.record(deltas_us);
        s.client_tick.entity_pool.record(entity_pool_us);
        s.client_tick.poses.record(poses_us);
        s.client_tick.particles.record(particles_us);
        s.client_tick.misc.record(misc_us);
    });
}

pub fn record_frame_render_perf(
    total_us: u64,
    frame_lookup_us: u64,
    frame_clone_us: u64,
    mob_lerp_us: u64,
    particles_sim_us: u64,
    block_rewind_us: u64,
    be_anims_us: u64,
) {
    with_perf(|s| {
        s.frame_render.total.record(total_us);
        s.frame_render.frame_lookup.record(frame_lookup_us);
        s.frame_render.frame_clone.record(frame_clone_us);
        s.frame_render.mob_lerp.record(mob_lerp_us);
        s.frame_render.particles_sim.record(particles_sim_us);
        s.frame_render.block_rewind.record(block_rewind_us);
        s.frame_render.be_anims.record(be_anims_us);
    });
}

pub fn record_commit_perf(
    total_us: u64,
    mat_us: u64,
    server_rb_us: u64,
    client_rb_us: u64,
) {
    with_perf(|s| {
        s.commit.total.record(total_us);
        s.commit.materialize.record(mat_us);
        s.commit.server_rollback.record(server_rb_us);
        s.commit.client_rollback.record(client_rb_us);
    });
}

pub fn record_mem_server_tick_start(now_tick: i64) -> StatmMem {
    let m = StatmMem::current();
    with_perf(|s| {
        let d = &mut s.mem_diag;
        if d.window_start_mem.is_none() {
            d.window_start_mem = Some(m);
            d.window_start_tick = now_tick;
        }
        if let Some(last_end) = d.last_server_tick_end_mem {
            let delta_rss = m.delta_rss_kb(&last_end);
            let delta_size = m.delta_size_kb(&last_end);
            d.outside_rreturn.add(delta_rss, delta_size);
            if delta_rss > 2048 {
                log_mem_alert(
                    now_tick,
                    "outside_rreturn (Horizon engine between server ticks)",
                    delta_rss,
                    m,
                    &format!("delta_size: {:+.2} MB", delta_size as f64 / 1024.0),
                );
            }
        }
    });
    m
}

pub fn record_mem_unloaded(
    now_tick: i64,
    m0: StatmMem,
    m1: StatmMem,
    baselines: usize,
    history: usize,
) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_unloaded.add(delta_rss, delta_size);
        d.baselines_count = baselines;
        d.history_entries_count = history;
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.unloaded_observe",
                delta_rss,
                m1,
                &format!("baselines: {}, history: {}", baselines, history),
            );
        }
    });
}

pub fn record_mem_globals(
    now_tick: i64,
    m0: StatmMem,
    m1: StatmMem,
    guests: usize,
    persist_raw: usize,
) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_globals.add(delta_rss, delta_size);
        d.persist_raw_count = persist_raw;
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.guests_and_globals",
                delta_rss,
                m1,
                &format!("guests: {}, raw: {}", guests, persist_raw),
            );
        }
    });
}

pub fn record_mem_cow_chunks(
    now_tick: i64,
    m0: StatmMem,
    m1: StatmMem,
    total: usize,
    changes: usize,
) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_chunks.add(delta_rss, delta_size);
        d.cow_chunks_total = total;
        d.cow_chunks_changes = changes;
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.cow_chunks",
                delta_rss,
                m1,
                &format!("live: {}, changes: {}", total, changes),
            );
        }
    });
}

pub fn record_mem_cow_be(
    now_tick: i64,
    m0: StatmMem,
    m1: StatmMem,
    be_count: usize,
    be_dirty: bool,
) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_block_entities.add(delta_rss, delta_size);
        d.be_total = be_count;
        if be_dirty {
            d.be_cloned_ticks += 1;
        }
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.cow_block_entities",
                delta_rss,
                m1,
                &format!("be_count: {}, be_dirty: {}", be_count, be_dirty),
            );
        }
    });
}

pub fn record_mem_cow_mobs(now_tick: i64, m0: StatmMem, m1: StatmMem, mobs_count: usize) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_mobs.add(delta_rss, delta_size);
        d.mobs_count = mobs_count;
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.cow_mobs",
                delta_rss,
                m1,
                &format!("mobs: {}", mobs_count),
            );
        }
    });
}

pub fn record_mem_cow_persist(now_tick: i64, m0: StatmMem, m1: StatmMem, raw_count: usize) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_persist.add(delta_rss, delta_size);
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.cow_persist",
                delta_rss,
                m1,
                &format!("raw: {}", raw_count),
            );
        }
    });
}

pub fn record_mem_cow_ticks(now_tick: i64, m0: StatmMem, m1: StatmMem, ticks_count: usize) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_ticks.add(delta_rss, delta_size);
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "server.cow_chunk_ticks",
                delta_rss,
                m1,
                &format!("ticks: {}", ticks_count),
            );
        }
    });
}

pub fn record_mem_cow_other(now_tick: i64, m0: StatmMem, m1: StatmMem) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.server_cow_other.add(delta_rss, delta_size);
        if delta_rss > 2048 {
            log_mem_alert(now_tick, "server.cow_other", delta_rss, m1, "");
        }
    });
}

pub fn record_mem_client_tick(
    now_tick: i64,
    m0: StatmMem,
    m1: StatmMem,
    frames: usize,
    particles: usize,
) {
    let delta_rss = m1.delta_rss_kb(&m0);
    let delta_size = m1.delta_size_kb(&m0);
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.client_record_tick.add(delta_rss, delta_size);
        d.client_frames = frames;
        d.client_particles = particles;
        if delta_rss > 2048 {
            log_mem_alert(
                now_tick,
                "client.record_tick",
                delta_rss,
                m1,
                &format!("frames: {}, particles: {}", frames, particles),
            );
        }
    });
}

pub fn record_mem_server_tick_end(now_tick: i64, m_end: StatmMem) {
    with_perf(|s| {
        let d = &mut s.mem_diag;
        d.last_server_tick_end_mem = Some(m_end);
        d.window_ticks += 1;
        if d.window_ticks >= 20 {
            flush_window_summary(d, now_tick, m_end);
        }
    });
}

pub fn reset_perf() {
    if let Ok(mut guard) = PERF_STATE.lock() {
        *guard = Some(ScrubPerfState::default());
    }
}

pub fn get_perf_report_tree() -> String {
    let guard = match PERF_STATE.lock() {
        Ok(g) => g,
        Err(_) => return "Error locking perf state".to_owned(),
    };
    let s = match guard.as_ref() {
        Some(s) => s,
        None => return "No performance samples recorded yet".to_owned(),
    };

    let mut out = String::new();
    out.push_str("=== RReturn Scrubbing & Timeline Performance Trace Tree ===\n\n");

    // 1. Server Tick
    let s_tot = s.server_tick.total.avg_ms();
    let s_budget_pct = (s_tot / 50.0) * 100.0;
    out.push_str(&format!(
        "[Phase 1] Live Server Tick (Rate: 20 Hz, Budget: 50.00ms)\n\
         ├── Total Server Tick Overhead: {:.3}ms avg (max: {:.2}ms, min: {:.3}ms) [samples: {}, {:.1}% of tick budget]\n",
        s_tot,
        s.server_tick.total.max_ms(),
        s.server_tick.total.min_ms(),
        s.server_tick.total.count,
        s_budget_pct
    ));

    let pct = |sub: f64, tot: f64| if tot > 0.0 { (sub / tot) * 100.0 } else { 0.0 };

    let raw_ms = s.server_tick.raw_capture.avg_ms();
    out.push_str(&format!(
        "│   ├── raw_capture (Full LevelSnapshot capture): {:.3}ms ({:.1}%)\n",
        raw_ms,
        pct(raw_ms, s_tot)
    ));
    if s.server_tick.raw_chunks.count > 0 {
        let ch_ms = s.server_tick.raw_chunks.avg_ms();
        let mb_ms = s.server_tick.raw_mobs.avg_ms();
        let ent_ms = s.server_tick.raw_entities.avg_ms();
        out.push_str(&format!(
            "│   │   ├── chunks & block_entities clone: {:.3}ms ({:.1}%)\n\
             │   │   ├── mobs deep clone: {:.3}ms ({:.1}%)\n\
             │   │   └── items/orbs/tnts/projectiles clone: {:.3}ms ({:.1}%)\n",
            ch_ms,
            pct(ch_ms, raw_ms),
            mb_ms,
            pct(mb_ms, raw_ms),
            ent_ms,
            pct(ent_ms, raw_ms),
        ));
    }
    let cow_ms = s.server_tick.cow_process.avg_ms();
    out.push_str(&format!(
        "│   ├── cow_process (Chunk diffing, Arc sharing, segment write): {:.3}ms ({:.1}%)\n",
        cow_ms,
        pct(cow_ms, s_tot)
    ));
    let glob_ms = s.server_tick.globals_pack.avg_ms();
    out.push_str(&format!(
        "│   ├── globals_pack (Bossbars, Scoreboard, Sculk, NBT packs): {:.3}ms ({:.1}%)\n",
        glob_ms,
        pct(glob_ms, s_tot)
    ));
    let unl_ms = s.server_tick.unloaded_scan.avg_ms();
    out.push_str(&format!(
        "│   └── unloaded_scan (Unloaded chunks scan & tracking): {:.3}ms ({:.1}%)\n\n",
        unl_ms,
        pct(unl_ms, s_tot)
    ));

    // 2. Client Tick
    let c_tot = s.client_tick.total.avg_ms();
    out.push_str(&format!(
        "[Phase 2] Live Client Tick (Rate: 20 Hz)\n\
         ├── Total Client Tick Overhead: {:.3}ms avg (max: {:.2}ms, min: {:.3}ms) [samples: {}]\n",
        c_tot,
        s.client_tick.total.max_ms(),
        s.client_tick.total.min_ms(),
        s.client_tick.total.count
    ));
    let pool_ms = s.client_tick.entity_pool.avg_ms();
    out.push_str(&format!(
        "│   ├── entity_pool.observe (PreviewEntityPool cloning): {:.3}ms ({:.1}%)\n",
        pool_ms,
        pct(pool_ms, c_tot)
    ));
    let deltas_ms = s.client_tick.deltas.avg_ms();
    out.push_str(&format!(
        "│   ├── chunk_deltas & dim_snapshots clone: {:.3}ms ({:.1}%)\n",
        deltas_ms,
        pct(deltas_ms, c_tot)
    ));
    let poses_ms = s.client_tick.poses.avg_ms();
    out.push_str(&format!(
        "│   ├── entity_poses (MobPoseRecord & EntityPoseRecord collection): {:.3}ms ({:.1}%)\n",
        poses_ms,
        pct(poses_ms, c_tot)
    ));
    let part_ms = s.client_tick.particles.avg_ms();
    out.push_str(&format!(
        "│   ├── particles (Particle tracking & LZ4/Zlib sealing): {:.3}ms ({:.1}%)\n",
        part_ms,
        pct(part_ms, c_tot)
    ));
    let misc_ms = s.client_tick.misc.avg_ms();
    out.push_str(&format!(
        "│   └── misc (Spawner spins, arm swing, sounds prewarm): {:.3}ms ({:.1}%)\n\n",
        misc_ms,
        pct(misc_ms, c_tot)
    ));

    // 3. Frame Render
    let f_tot = s.frame_render.total.avg_ms();
    let f_budget_144 = (f_tot / 6.94) * 100.0;
    out.push_str(&format!(
        "[Phase 3] Scrubbing Frame Render (Rate: 60-144 Hz, Budget: 6.94ms @ 144 FPS / 16.6ms @ 60 FPS)\n\
         ├── Total Frame Render Time: {:.3}ms avg (max: {:.2}ms, min: {:.3}ms) [samples: {}, {:.1}% of 144FPS frame budget]\n",
        f_tot,
        s.frame_render.total.max_ms(),
        s.frame_render.total.min_ms(),
        s.frame_render.total.count,
        f_budget_144
    ));
    let f_lookup = s.frame_render.frame_lookup.avg_ms();
    out.push_str(&format!(
        "│   ├── frame_lookup (find_frame_pair & particle decode): {:.3}ms ({:.1}%)\n",
        f_lookup,
        pct(f_lookup, f_tot)
    ));
    let f_clone = s.frame_render.frame_clone.avg_ms();
    out.push_str(&format!(
        "│   ├── frame_cloning (TickHistoryFrame deep clone): {:.3}ms ({:.1}%)\n",
        f_clone,
        pct(f_clone, f_tot)
    ));
    let f_part = s.frame_render.particles_sim.avg_ms();
    out.push_str(&format!(
        "│   ├── particles_sim (interpolate_lossless_particles + particles.tick): {:.3}ms ({:.1}%)\n",
        f_part,
        pct(f_part, f_tot)
    ));
    let f_mob = s.frame_render.mob_lerp.avg_ms();
    out.push_str(&format!(
        "│   ├── mob_lerp (Interpolate poses & apply to live Game.mobs): {:.3}ms ({:.1}%)\n",
        f_mob,
        pct(f_mob, f_tot)
    ));
    let f_block = s.frame_render.block_rewind.avg_ms();
    out.push_str(&format!(
        "│   ├── block_rewind (Coalesced block/section rewind): {:.3}ms ({:.1}%)\n",
        f_block,
        pct(f_block, f_tot)
    ));
    let f_be = s.frame_render.be_anims.avg_ms();
    out.push_str(&format!(
        "│   └── be_anims (Chest lids, spawner spins, moving pistons): {:.3}ms ({:.1}%)\n\n",
        f_be,
        pct(f_be, f_tot)
    ));

    // 4. Commit
    let com_tot = s.commit.total.avg_ms();
    out.push_str(&format!(
        "[Phase 4] Scrub Commit Latency (On releasing U / confirming rewind)\n\
         ├── Total Commit Time: {:.3}ms avg (max: {:.2}ms, min: {:.3}ms) [samples: {}]\n",
        com_tot,
        s.commit.total.max_ms(),
        s.commit.total.min_ms(),
        s.commit.total.count
    ));
    let com_mat = s.commit.materialize.avg_ms();
    out.push_str(&format!(
        "│   ├── materialize_server_scrub (Segment CoW replay): {:.3}ms ({:.1}%)\n",
        com_mat,
        pct(com_mat, com_tot)
    ));
    let com_s_rb = s.commit.server_rollback.avg_ms();
    out.push_str(&format!(
        "│   ├── server_rollback (apply_timeline_snapshot_on_server): {:.3}ms ({:.1}%)\n",
        com_s_rb,
        pct(com_s_rb, com_tot)
    ));
    let com_c_rb = s.commit.client_rollback.avg_ms();
    out.push_str(&format!(
        "│   └── client_rollback (apply_client_level_rollback section diffs): {:.3}ms ({:.1}%)\n\n",
        com_c_rb,
        pct(com_c_rb, com_tot)
    ));

    let rrtl = rrtl_memory_stats();
    let res_mb = horizon_threads::process_memory::resident_bytes()
        .map(|b| b as f64 / 1_048_576.0)
        .unwrap_or(0.0);
    let live_mb = horizon_threads::process_memory::resident_bytes()
        .map(|b| b as f64 / 1_048_576.0)
        .unwrap_or(0.0);
    let (commit, peak) = horizon_threads::allocator_commit();
    out.push_str(&format!(
        "[Phase 5] RRTL Memory & Mimalloc Allocator\n\
         ├── Process RSS: {:.1} MB | live RSS: {:.1} MB | commit: {:.1} MB (peak: {:.1} MB)\n\
         ├── RRTL Branch: #{} (total branches: {}, spilled blobs: {})\n\
         ├── RRTL Server Stream: ram={:.2} MB | disk={:.2} MB | raw={:.2} MB | sealed_segs={}\n\
         └── RRTL Client Stream: ram={:.2} MB | disk={:.2} MB | raw={:.2} MB | sealed_segs={}\n",
        res_mb,
        live_mb,
        commit as f64 / 1_048_576.0,
        peak as f64 / 1_048_576.0,
        rrtl.active_branch_id,
        rrtl.branch_count,
        rrtl.spilled_blobs,
        rrtl.server_ram_bytes as f64 / 1_048_576.0,
        rrtl.server_disk_bytes as f64 / 1_048_576.0,
        rrtl.server_raw_bytes as f64 / 1_048_576.0,
        rrtl.server_sealed_segments,
        rrtl.client_ram_bytes as f64 / 1_048_576.0,
        rrtl.client_disk_bytes as f64 / 1_048_576.0,
        rrtl.client_raw_bytes as f64 / 1_048_576.0,
        rrtl.client_sealed_segments,
    ));

    out
}

pub fn get_perf_report_json() -> String {
    let guard = match PERF_STATE.lock() {
        Ok(g) => g,
        Err(_) => return "{}".to_owned(),
    };
    let s = match guard.as_ref() {
        Some(s) => s,
        None => return "{}".to_owned(),
    };

    serde_json::json!({
        "server_tick": {
            "count": s.server_tick.total.count,
            "avg_ms": s.server_tick.total.avg_ms(),
            "max_ms": s.server_tick.total.max_ms(),
            "min_ms": s.server_tick.total.min_ms(),
            "unloaded_scan_ms": s.server_tick.unloaded_scan.avg_ms(),
            "raw_capture_ms": s.server_tick.raw_capture.avg_ms(),
            "raw_chunks_ms": s.server_tick.raw_chunks.avg_ms(),
            "raw_mobs_ms": s.server_tick.raw_mobs.avg_ms(),
            "raw_entities_ms": s.server_tick.raw_entities.avg_ms(),
            "globals_pack_ms": s.server_tick.globals_pack.avg_ms(),
            "cow_process_ms": s.server_tick.cow_process.avg_ms(),
        },
        "client_tick": {
            "count": s.client_tick.total.count,
            "avg_ms": s.client_tick.total.avg_ms(),
            "max_ms": s.client_tick.total.max_ms(),
            "min_ms": s.client_tick.total.min_ms(),
            "deltas_ms": s.client_tick.deltas.avg_ms(),
            "entity_pool_ms": s.client_tick.entity_pool.avg_ms(),
            "poses_ms": s.client_tick.poses.avg_ms(),
            "particles_ms": s.client_tick.particles.avg_ms(),
            "misc_ms": s.client_tick.misc.avg_ms(),
        },
        "frame_render": {
            "count": s.frame_render.total.count,
            "avg_ms": s.frame_render.total.avg_ms(),
            "max_ms": s.frame_render.total.max_ms(),
            "min_ms": s.frame_render.total.min_ms(),
            "frame_lookup_ms": s.frame_render.frame_lookup.avg_ms(),
            "frame_clone_ms": s.frame_render.frame_clone.avg_ms(),
            "mob_lerp_ms": s.frame_render.mob_lerp.avg_ms(),
            "particles_sim_ms": s.frame_render.particles_sim.avg_ms(),
            "block_rewind_ms": s.frame_render.block_rewind.avg_ms(),
            "be_anims_ms": s.frame_render.be_anims.avg_ms(),
        },
        "commit": {
            "count": s.commit.total.count,
            "avg_ms": s.commit.total.avg_ms(),
            "max_ms": s.commit.total.max_ms(),
            "min_ms": s.commit.total.min_ms(),
            "materialize_ms": s.commit.materialize.avg_ms(),
            "server_rollback_ms": s.commit.server_rollback.avg_ms(),
            "client_rollback_ms": s.commit.client_rollback.avg_ms(),
        }
    }).to_string()
}


pub fn handle_key(game: &mut Game<'_>, key: &str, action: KeyAction) {
    if !game.native_playing() {
        return;
    }

    let scrub_key = game.native_mod_key(MOD_ID, "scrub", "key.keyboard.u");

    let is_scrub_key = key == scrub_key
        || key.eq_ignore_ascii_case("key.keyboard.u")
        || key.eq_ignore_ascii_case("u");

    if is_scrub_key {
        if !with_state(|st| st.scrub_enabled) {
            if matches!(action, KeyAction::Press) {
                mod_chat(game, &tr("command.rreturn.scrub.disabled"));
            }
            return;
        }
        match action {
            KeyAction::Press => {
                if is_scrubbing() {
                    commit_scrub(game);
                } else {
                    start_scrub(game);
                }
                return;
            }
            KeyAction::Release => {
                if is_held_scrub(300) {
                    commit_scrub(game);
                }
                return;
            }
            _ => return,
        }
    }

    if is_scrubbing() {
        if (key == "key.keyboard.enter" || key == "key.keyboard.keypad_enter")
            && matches!(action, KeyAction::Press)
        {
            commit_scrub(game);
            return;
        }
        if key == "key.keyboard.escape" && matches!(action, KeyAction::Press) {
            cancel_scrub(game);
            return;
        }
        if (key == "key.keyboard.left" || key == "key.keyboard.a")
            && matches!(action, KeyAction::Press)
        {
            step_scrub_ticks(-1.0);
            return;
        }
        if (key == "key.keyboard.right" || key == "key.keyboard.d")
            && matches!(action, KeyAction::Press)
        {
            step_scrub_ticks(1.0);
            return;
        }
        // Block all other keys from interacting with the game during active scrub
        return;
    }

    let pressed = matches!(action, KeyAction::Press);
    if !pressed {
        return;
    }
    let save_key = game.native_mod_key(MOD_ID, "save", "key.keyboard.f6");
    let load_key = game.native_mod_key(MOD_ID, "load", "key.keyboard.f7");
    let mode_key = game.native_mod_key(MOD_ID, "anchor_menu", "key.keyboard.f8");

    if key == save_key {
        if let Some(server) = &game.integrated {
            let msg = server.call(|srv| {
                if !has_cheat_permission(srv, None) {
                    return tr("command.rreturn.no_permission");
                }
                if create_checkpoint_on_server(srv, None) {
                    tr("command.rreturn.set.success")
                } else {
                    tr("command.rreturn.set.failed")
                }
            });
            if let Some(text) = msg {
                mod_chat(game, &text);
            }
        } else if !has_cheat_permission(game, None) {
            mod_chat(game, &tr("command.rreturn.no_permission"));
        } else {
            with_state_mut(|st| st.pending_save_request = true);
        }
    } else if key == load_key {
        if let Some(server) = &game.integrated {
            let res = server.call(|srv| {
                if !has_level_4_permission(srv, None) {
                    return (false, tr("command.rreturn.no_permission"));
                }
                if rollback_checkpoint_on_server(srv) {
                    (
                        true,
                        tr_args(
                            "command.rreturn.load.success",
                            &[&srv.world.game_time.to_string()],
                        ),
                    )
                } else {
                    (false, tr("command.rreturn.load.failed"))
                }
            });
            if let Some((did_rollback, text)) = res {
                if did_rollback {
                    game.close_container();
                    game.screen = super::super::Screen::Playing;
                    let slot = with_state(|st| st.current_slot.clone());
                    apply_client_level_rollback(game, &slot);
                }
                mod_chat(game, &text);
            }
        } else if !has_level_4_permission(game, None) {
            mod_chat(game, &tr("command.rreturn.no_permission"));
        } else {
            game.close_container();
            game.screen = super::super::Screen::Playing;
            with_state_mut(|st| st.pending_load_request = true);
        }
    } else if key == mode_key {
        let allowed = if let Some(server) = &game.integrated {
            server
                .call(|srv| has_cheat_permission(srv, None))
                .unwrap_or(false)
        } else {
            has_cheat_permission(game, None)
        };
        if !allowed {
            mod_chat(game, &tr("gui.rreturn.anchor.no_permission"));
            return;
        }
        let next_mode = with_state_mut(|st| {
            st.anchor.mode = st.anchor.mode.next();
            st.anchor.mode
        });
        save_current_settings(game);
        let mode_label = tr(next_mode.lang_key());
        mod_chat(game, &tr_args("command.rreturn.anchor.mode", &[&mode_label]));
    }
}

pub fn handle_server_started(game: &mut Game<'_>) {
    load_saved_settings(game);
    clear_all_slots();
    clear_client_snapshots();
    with_scrub_ring_mut(|r| r.clear());
    clear_server_scrub();
    clear_reverse_audio_cache();
    let scrub_en = with_state(|st| st.scrub_enabled);
    game.audio.record_heard = scrub_en;
    if scrub_en {
        if game.audio.capture.is_none() {
            game.audio.capture = Some(Vec::new());
        }
    } else {
        game.audio.capture = None;
    }
    let has_disk_cp = has_disk_checkpoint(&game.world_root);
    let mut restored_anchors = HashSet::new();
    let mut restored_save_tick = game.world.game_time;
    if has_disk_cp {
        if let Some(snap) = load_checkpoint_from_disk(&game.world_root) {
            restored_anchors = snap.anchor_ids.clone();
            restored_save_tick = snap.game_time;
            set_snapshot(Some(Arc::new(snap)));
        }
        with_state_mut(|st| {
            st.has_checkpoint = true;
        });
    } else {
        with_state_mut(|st| {
            st.has_checkpoint = false;
        });
    }
    with_state_mut(|st| {
        st.current_slot = "default".to_owned();
        st.anchor_ids = restored_anchors;
        st.pending_death_rollback = None;
        st.last_save_tick = restored_save_tick;
        st.current_interval_ticks = i64::from(st.fixed_interval_sec.max(5)) * 20;
        st.last_rollback_tick = None;
        st.last_boss_death_tick = -9999;
        st.current_intensity = 0.0;
        st.peak_intensity = 0.0;
        st.relax_ticks = 0;
    });
}

pub fn handle_lifecycle(game: &mut Game<'_>, phase: WorldPhase) {
    match phase {
        WorldPhase::WorldCloseFinal
        | WorldPhase::WorldCloseFailed
        | WorldPhase::WorldOpenFailed => {
            clear_all_slots();
            clear_client_snapshots();
            with_scrub_ring_mut(|r| r.clear());
            clear_server_scrub();
            clear_reverse_audio_cache();
            game.audio.capture = None;
            game.audio.record_heard = false;
            with_state_mut(|st| {
                st.pending_death_rollback = None;
            });
        }
        _ => {}
    }
}

pub fn handle_tick(game: &mut Game<'_>) {
    let scrub_en = with_state(|st| st.scrub_enabled);
    if scrub_en {
        if game.audio.capture.is_none() {
            game.audio.capture = Some(Vec::new());
        }
        if !game.audio.record_heard {
            game.audio.record_heard = true;
        }
    } else {
        if game.audio.capture.is_some() {
            game.audio.capture = None;
        }
        if game.audio.record_heard {
            game.audio.record_heard = false;
        }
    }

    if scrub_en
        && !is_scrubbing()
        && game.native_window()
        && game.screen == super::super::Screen::Playing
    {
        with_scrub_ring_mut(|r| {
            r.record_tick(game);
        });
    }

    if game.screen == super::super::Screen::Dead {
        let has_cp = with_state(|st| st.has_checkpoint);
        if has_cp {
            game.screen = super::super::Screen::Playing;
            game.ui.death_time = 0;
            game.ui.died_at = None;
            game.ui.death_confirm = None;
            game.boss_overlay.reset();
            if let Some(p) = game.player.as_mut() {
                let _ = p.set_health(20.0, false);
                p.health.dead = false;
                p.invulnerable = false;
                p.may_fly = false;
                p.spectator = false;
                p.flying = false;
                p.fall_distance = 0.0;
                p.health.hurt.no_action_time = 0;
                p.health.hurt.cooldown = 0;
                p.health.hurt.last_hurt = 0.0;
                p.health.hurt.hurt_duration = 0;
                p.health.hurt.hurt_time = 0;
                p.health.hurt.last_source = None;
                p.health.hurt.last_stamp = 0;
                p.health.hurt_animation_time = 0;
                p.health.hurt_dir = 0.0;
                p.health.indicated_dir = None;
            }
            if let Some(server) = &game.integrated {
                server.call(|srv| {
                    rollback_checkpoint_on_server(srv);
                });
            } else {
                rollback_checkpoint_on_server(game);
            }
            let slot = with_state(|st| st.current_slot.clone());
            apply_client_level_rollback(game, &slot);
            return;
        }
    }

    if game.remote.is_some() {
        if client_epoch_needs_sync() && get_rollback_epoch() > 0 {
            let slot = with_state(|st| st.current_slot.clone());
            apply_client_level_rollback(game, &slot);
        }
    }
}

pub fn handle_server_tick(game: &mut Game<'_>, world_running: bool) {
    if with_state(|st| st.scrub_enabled) && !is_scrubbing() && world_running {
        record_server_tick(game);
    }

    let (do_save, do_load, dead_rollback) = with_state_mut(|st| {
        (
            std::mem::replace(&mut st.pending_save_request, false),
            std::mem::replace(&mut st.pending_load_request, false),
            st.pending_death_rollback.take(),
        )
    });

    if do_save {
        create_checkpoint_on_server(game, None);
    }
    if do_load || dead_rollback.is_some() {
        rollback_checkpoint_on_server(game);
        if !game.serving() {
            let slot = with_state(|st| st.current_slot.clone());
            apply_client_level_rollback(game, &slot);
        }
        return;
    }

    if !world_running {
        return;
    }

    if with_state(|st| st.has_checkpoint) {
        if !game.world.chunks.is_empty() {
            let active_slot = with_state(|st| st.current_slot.clone());
            let needs_hydration = get_slot_snapshot_clone(&active_slot)
                .is_none_or(|s| !s.levels.contains_key(&game.dim));
            if needs_hydration {
                let _ = hydrate_slot_from_disk_on_server(game, &active_slot);
            }
        }
        if let Ok(mut tr) = loop_tracker().write() {
            tr.record_tick(game.world.game_time, &game.mobs);
        }
    }

    tick_autosave_on_server(game);
}

pub fn intercept_guest_die(
    game: &mut Game<'_>,
    gi: usize,
    _conn: u32,
) -> ControlFlow<()> {
    let now = game.world.game_time;
    let Some(host) = game.lan.as_mut() else {
        return ControlFlow::Continue(());
    };
    intercept_guest_die_in_host(now, host, gi)
}

/// `intercept_guest_die` with the hub passed in: during the guest tick the
/// hub is taken out of `game.lan` (`tick_lan` holds it), so the `game.lan`
/// form can never see a guest die there; `guest_die` calls this one.
pub fn intercept_guest_die_in_host(
    now: i64,
    host: &mut LanHost,
    gi: usize,
) -> ControlFlow<()> {
    if gi >= host.hub.guests.len() || host.hub.guests[gi].health > 0.0 || host.hub.guests[gi].dead {
        return ControlFlow::Continue(());
    }
    let player_uuid = host.hub.guests[gi].uuid;
    let online: Vec<u128> = host
        .hub
        .guests
        .iter()
        .filter(|g| g.placed)
        .map(|g| g.uuid)
        .collect();

    let should_intercept = with_state_mut(|st| {
        if !st.has_checkpoint {
            return false;
        }
        let active_anchors = resolve_anchors(&st.anchor, &online, now, None);
        let is_anchor =
            active_anchors.contains(&player_uuid) || st.anchor_ids.contains(&player_uuid);
        if !is_anchor {
            return false;
        }
        let cd = st.anchor.rollback_cooldown_seconds;
        if cd > 0
            && let Some(last) = st.last_rollback_tick
            && now >= last
            && now - last < i64::from(cd) * 20
        {
            return false;
        }
        st.last_rollback_tick = Some(now);
        st.pending_death_rollback = Some(player_uuid);
        true
    });

    if !should_intercept {
        return ControlFlow::Continue(());
    }

    if gi >= host.hub.guests.len() {
        return ControlFlow::Continue(());
    }
    {
        let g = &mut host.hub.guests[gi];
        g.health = 20.0;
        g.dead = false;
        g.death_time = 0;
        g.sent_health = None;
        if let Some(m) = g.motion.as_mut() {
            m.health.dead = false;
            m.invulnerable = false;
            m.may_fly = false;
            m.spectator = false;
            m.flying = false;
            m.fall_distance = 0.0;
            m.health.hurt.no_action_time = 0;
            m.health.hurt.cooldown = 0;
            m.health.hurt.last_hurt = 0.0;
            m.health.hurt.hurt_duration = 0;
            m.health.hurt.hurt_time = 0;
            m.health.hurt.last_source = None;
            m.health.hurt.last_stamp = 0;
            m.health.hurt_animation_time = 0;
            m.health.hurt_dir = 0.0;
            m.health.indicated_dir = None;
            let _ = m.set_health(20.0, false);
        }
    }
    ControlFlow::Break(())
}

pub fn handle_mouse_scrolling(
    game: &mut Game<'_>,
    scroll: [f64; 2],
    accumulated: [i32; 2],
) -> bool {
    if !with_state(|st| st.scrub_enabled) {
        return false;
    }
    on_mouse_scroll(game, scroll, accumulated)
}

pub fn handle_frame_render_pre(
    game: &mut Game<'_>,
    world_partial: f32,
    partial: f32,
) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    on_frame_render_pre(game, world_partial, partial);
}

pub fn handle_render_gui_post(
    game: &Game<'_>,
    draw: &mut horizon_client::hud::HudBatch,
) {
    if !with_state(|st| st.scrub_enabled) {
        return;
    }
    render_hud(game, draw);
}

pub mod types;
pub mod policy;
pub mod snapshots;
pub mod benchmark;
pub mod adaptive;
pub mod capture;
pub mod storage;
pub mod persistence;
pub mod load_disk;
pub mod hydration_chunks;
pub mod hydration_entities;
pub mod hydration;
pub mod restore_level;
pub mod restore_players;
pub mod restore_client;
pub mod restore;
pub mod telemetry;
pub mod commands;
pub mod ui;
pub mod tracker;
pub mod rrtl;
pub mod scrub_audio;
pub mod scrub_timeline;
pub mod scrub_server;
pub mod scrub_interpolate;
pub mod scrub;
pub mod scrub_perf;
pub mod hooks;
pub mod hook_chunk_unloaded;
pub mod hook_client_chunk_unload;
pub mod hook_command;
pub mod hook_frame_visuals;
pub mod hook_guest_command;
pub mod hook_guest_die;
pub mod hook_key;
pub mod hook_key_mapping_pre;
pub mod hook_lifecycle;
pub mod hook_mouse_button;
pub mod hook_mouse_scrolling;
pub mod hook_movement_input;
pub mod hook_render_frame_pre;
pub mod hook_render_gui_post;
pub mod hook_server_started;
pub mod hook_server_tick;
pub mod hook_setting_changed;
pub mod hook_tick;
pub mod hook_turn_player;
