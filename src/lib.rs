//! The native mod: the launcher compiles this crate against the pinned game and calls `hooks()`.
//! Each method of `Hooks` is one moment in the game; implement the ones the mod needs. Pure logic
//! lives under `core/` and `modules/` and is tested with `cargo test`.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use mod_api::{
    AttributeOperation, ClientAttackTargetEvent, ClientHost, ClientLevelLoadEvent, ClientTargeting,
    ClientTickPostEvent, Command, CommandEvent, ComponentId, ConfigPath, EntityEventReceivedEvent,
    EntityRef, EquipmentSlot, Flow, Hand, Hooks, HostBlockStates, InputKeyEvent, ItemResource,
    ItemStack, KeyAction, KeyConflictContext, KeyRegistration, MenuClick, MenuSlotBacking,
    MouseButton, MouseScrollingEvent, RegisterClientCommandsEvent, Registrar, RegistrationContext,
    RenderGuiPostEvent, RenderGuiPreEvent, RenderHandEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenOpening, ScreenOpeningEvent, ScreenRenderPostEvent, Tag,
    Text, ZoomEvent,
};

use crate::core::commands;
use crate::core::registry::ModuleRegistry;
use crate::modules::combat::{
    self, anchor_aura, anti_anchor, anti_anvil, anti_bed, arrow_dodge, attribute_swap, auto_anvil,
    auto_armor, auto_city, auto_exp, auto_log, auto_totem, auto_trap, auto_weapon, auto_web,
    bed_aura, bow_aimbot, bow_spam, burrow, criticals, crystal_aura, hitboxes, hole_filler,
    kill_aura, offhand, place, quiver, self_anvil, self_trap, self_web, surround, target,
};
use crate::modules::render::{hud, zoom};

const PLAYER_BASE_ATTACK_DAMAGE: f32 = 1.0;

/// The mod's id: its folder, its key lines and the id the launcher knows it by.
pub const ID: &str = "comet_rs";
/// The config file holding module toggles and settings, under `config/comet_rs/`.
const STATE_FILE: &str = "state.txt";

/// Expansion the `hitbox_bounds` mixin adds to mob bounds, as `f64` bits.
static HITBOX_EXPAND: AtomicU64 = AtomicU64::new(0);

/// Read by `src/mixins/hitbox_bounds.rs`; zero unless Hitboxes is active and allowed to expand.
pub fn hitbox_expand() -> f64 {
    f64::from_bits(HITBOX_EXPAND.load(Ordering::Relaxed))
}

struct State {
    registry: ModuleRegistry,
    zoom: zoom::ZoomState,
    menu: ui::Menu,
    combat: combat::CombatState,
    loaded: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            registry: modules::registry(),
            zoom: zoom::ZoomState::default(),
            menu: ui::Menu::default(),
            combat: combat::CombatState::default(),
            loaded: false,
        }
    }
}

struct HudSnapshot {
    coords: Option<hud::HudOptions>,
    active: Option<hud::HudOptions>,
    names: Vec<String>,
}

#[derive(Default)]
struct Comet {
    state: Mutex<State>,
    /// Done was pressed on the menu: the next tick closes the screen (input hooks only read).
    close_menu: AtomicBool,
}

impl Comet {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Reads the state file once per world load; missing or malformed content leaves defaults.
    fn load_if_needed(host: &dyn ClientHost, state: &mut State) {
        if state.loaded {
            return;
        }
        state.loaded = true;
        if let Ok(path) = ConfigPath::new(STATE_FILE)
            && let Ok(bytes) = host.config_files().read(&path)
            && let Ok(text) = String::from_utf8(bytes)
        {
            state.registry.apply_state(&text);
        }
    }

    fn save(host: &dyn ClientHost, state: &State) {
        if let Ok(path) = ConfigPath::new(STATE_FILE) {
            let _ = host
                .config_files()
                .write(&path, state.registry.encode_state().as_bytes());
        }
    }

    /// Follows the zoom key in `state`; false when the Zoom module is off.
    fn apply_zoom_key(state: &mut State, down: bool, playing: bool) -> bool {
        if !state.registry.is_enabled(zoom::MODULE) {
            state.zoom.clear();
            return false;
        }
        let idle = state.zoom.idle();
        let start = (down && idle && playing).then(|| {
            zoom::ZoomSettings::from_settings(
                state.registry.settings(zoom::MODULE).expect("zoom module"),
            )
        });
        state.zoom.key(zoom::Key { down, start });
        true
    }

    fn hud_snapshot(state: &State) -> Option<HudSnapshot> {
        if !state.registry.is_any_enabled() {
            return None;
        }
        let coords = state.registry.is_enabled(hud::COORDS_MODULE).then(|| {
            hud::options(
                state
                    .registry
                    .settings(hud::COORDS_MODULE)
                    .expect("coordinates module"),
                0,
            )
        });
        let active = state.registry.is_enabled(hud::ACTIVE_MODULE).then(|| {
            hud::options(
                state
                    .registry
                    .settings(hud::ACTIVE_MODULE)
                    .expect("active modules module"),
                1,
            )
        });
        let names = if active.is_some() {
            hud::active_names(state.registry.active())
        } else {
            Vec::new()
        };
        (coords.is_some() || active.is_some()).then_some(HudSnapshot {
            coords,
            active,
            names,
        })
    }
}

/// The local player's position and yaw.
fn player(host: &dyn ClientHost) -> Option<([f64; 3], f32)> {
    let entity = host.local_player()?.entity();
    let pos = entity.position(host)?;
    let [yaw, _] = entity.rotation(host)?;
    Some((pos, yaw))
}

/// The attack damage a main-hand stack grants: base 1.0 plus its attribute modifiers.
fn attack_damage(host: &dyn ClientHost, stack: &ItemStack) -> f32 {
    let modifiers = host
        .item_stack_attribute_modifiers(stack, EquipmentSlot::MainHand)
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.attribute.namespace() == "minecraft" && m.attribute.path() == "attack_damage")
        .filter_map(|m| {
            let op = match m.modifier.operation {
                AttributeOperation::AddValue => auto_weapon::AttributeOp::Value,
                AttributeOperation::AddMultipliedBase => auto_weapon::AttributeOp::MultipliedBase,
                AttributeOperation::AddMultipliedTotal => {
                    auto_weapon::AttributeOp::MultipliedTotal
                }
                _ => return None,
            };
            Some((m.modifier.amount, op))
        });
    auto_weapon::attack_damage(PLAYER_BASE_ATTACK_DAMAGE, modifiers)
}

fn auto_totem_input(host: &dyn ClientHost) -> Option<auto_totem::AutoTotemInput> {
    let inventory = host.local_inventory()?;
    let offhand_is_totem = host
        .local_equipment(EquipmentSlot::OffHand)
        .is_some_and(|stack| stack.item().id(host) == auto_totem::TOTEM_ID);
    let mut hotbar_totem = None;
    let mut backpack_totem = None;
    for (index, stack) in inventory.iter().enumerate() {
        let Some(stack) = stack else { continue };
        if stack.item().id(host) != auto_totem::TOTEM_ID {
            continue;
        }
        if index < 9 {
            if hotbar_totem.is_none() {
                hotbar_totem = Some(index as u8);
            }
        } else if backpack_totem.is_none() {
            backpack_totem = Some(index as u8);
        }
    }
    let snapshot = host
        .local_player()
        .and_then(|player| host.client_living_snapshot(player.entity()));
    Some(auto_totem::AutoTotemInput {
        offhand_is_totem,
        hotbar_totem,
        backpack_totem,
        selected: host.local_selected_slot(),
        health: snapshot
            .as_ref()
            .and_then(|s| s.health)
            .unwrap_or(f32::INFINITY),
        absorption: snapshot.as_ref().and_then(|s| s.absorption).unwrap_or(0.0),
    })
}

fn auto_totem_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_totem::AutoTotemSettings::from_settings(
        state
            .registry
            .settings(auto_totem::MODULE)
            .expect("auto totem module"),
    );
    let action = auto_totem_input(host).map_or(auto_totem::AutoTotemAction::None, |input| {
        state.combat.auto_totem.step(&settings, &input)
    });
    match action {
        auto_totem::AutoTotemAction::None => {}
        auto_totem::AutoTotemAction::SwapOffhand { slot, restore } => {
            let _ = host.select_hotbar_slot(slot);
            let _ = host.click_mapping("key.swapOffhand");
            if let Some(slot) = restore {
                state.combat.auto_totem_restore.schedule(slot);
            }
        }
        auto_totem::AutoTotemAction::PullToHotbar { slot } => {
            host.swap_inventory_slots(slot, 0);
        }
    }
    if let Some(slot) = state.combat.auto_totem_restore.tick() {
        let _ = host.select_hotbar_slot(slot);
    }
}

fn apply_auto_log(host: &mut dyn ClientHost, state: &mut State, action: auto_log::AutoLogAction) {
    let (reason, disable) = match action {
        auto_log::AutoLogAction::None => return,
        auto_log::AutoLogAction::Disable => (None, true),
        auto_log::AutoLogAction::Disconnect { reason, disable } => (Some(reason), disable),
    };
    if let Some(reason) = reason {
        let _ = host.disconnect(Some(Text::literal(reason)));
    }
    if disable {
        state.registry.set_enabled(auto_log::MODULE, false);
        Comet::save(host, state);
    }
}

fn auto_log_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_log::AutoLogSettings::from_settings(
        state
            .registry
            .settings(auto_log::MODULE)
            .expect("auto log module"),
    );
    let health = host
        .local_player()
        .and_then(|player| host.client_living_snapshot(player.entity()))
        .and_then(|snapshot| snapshot.health);
    let action = state.combat.auto_log.tick(&settings, health);
    apply_auto_log(host, state, action);
}

fn is_loaded_crossbow(host: &dyn ClientHost, stack: &ItemStack) -> bool {
    if stack.item().id(host) != bow_spam::CROSSBOW_ID {
        return false;
    }
    let Some(component) = ComponentId::new("minecraft:charged_projectiles") else {
        return false;
    };
    matches!(
        ItemResource::of(stack).value(host, &component),
        Some(Tag::List(items)) if !items.is_empty()
    )
}

fn bow_spam_input(
    host: &dyn ClientHost,
    settings: &bow_spam::BowSpamSettings,
) -> bow_spam::BowSpamInput {
    let inventory = host.local_inventory().unwrap_or_default();
    let limit = if settings.search_inventory { 36 } else { 9 };
    let crossbow_slot = inventory
        .iter()
        .take(limit)
        .position(|stack| {
            stack
                .as_ref()
                .is_some_and(|stack| is_loaded_crossbow(host, stack))
        })
        .map(|index| index as u8);
    let crossbow_target = crossbow_slot.filter(|&slot| slot >= 9).and_then(|_| {
        inventory
            .iter()
            .take(9)
            .position(|stack| {
                stack.as_ref().is_none_or(|stack| {
                    let id = stack.item().id(host);
                    id == bow_spam::CROSSBOW_ID || bow_spam::is_arrow(&id)
                })
            })
            .map(|index| index as u8)
    });
    let bow_in_hands = [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .any(|slot| {
            host.local_equipment(slot)
                .is_some_and(|stack| stack.item().id(host) == bow_spam::BOW_ID)
        });
    let using_ticks = host.local_item_use().map(|item_use| item_use.ticks_used);
    let use_down = host
        .mapping("key.use")
        .ok()
        .flatten()
        .is_some_and(|mapping| mapping.down);
    let has_arrows = inventory
        .iter()
        .flatten()
        .any(|stack| bow_spam::is_arrow(&stack.item().id(host)));
    bow_spam::BowSpamInput {
        crossbow_slot,
        crossbow_target,
        bow_in_hands,
        using_ticks,
        use_down,
        has_arrows,
        selected: host.local_selected_slot().unwrap_or(0),
    }
}

fn bow_spam_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = bow_spam::BowSpamSettings::from_settings(
        state
            .registry
            .settings(bow_spam::MODULE)
            .expect("bow spam module"),
    );
    let input = bow_spam_input(host, &settings);
    match state.combat.bow_spam.step(&settings, &input) {
        bow_spam::BowSpamAction::None => {}
        bow_spam::BowSpamAction::ShootCrossbow { slot, from, restore } => {
            if let Some(from) = from {
                host.swap_inventory_slots(from, slot);
            }
            let _ = host.select_hotbar_slot(slot);
            let _ = host.click_mapping("key.use");
            if let Some(slot) = restore {
                state.combat.bow_spam_restore.schedule(slot);
            }
        }
        bow_spam::BowSpamAction::HoldUse => {
            let _ = host.set_mapping_down("key.use", true);
        }
        bow_spam::BowSpamAction::ReleaseUse => {
            let _ = host.set_mapping_down("key.use", false);
        }
    }
    if let Some(slot) = state.combat.bow_spam_restore.tick() {
        let _ = host.select_hotbar_slot(slot);
    }
}

fn equipment_slot(slot: auto_exp::RepairSlot) -> EquipmentSlot {
    match slot {
        auto_exp::RepairSlot::Head => EquipmentSlot::Head,
        auto_exp::RepairSlot::Chest => EquipmentSlot::Chest,
        auto_exp::RepairSlot::Legs => EquipmentSlot::Legs,
        auto_exp::RepairSlot::Feet => EquipmentSlot::Feet,
        auto_exp::RepairSlot::MainHand => EquipmentSlot::MainHand,
        auto_exp::RepairSlot::OffHand => EquipmentSlot::OffHand,
    }
}

fn repair_candidate(
    host: &dyn ClientHost,
    slot: auto_exp::RepairSlot,
    stack: &ItemStack,
) -> auto_exp::RepairCandidate {
    let mending = stack
        .enchantments()
        .iter()
        .chain(stack.stored_enchantments().iter())
        .any(|(id, level)| id == auto_exp::MENDING_ID && *level > 0);
    auto_exp::RepairCandidate {
        slot,
        mending,
        damage: stack.damage(),
        max_damage: host.max_damage(stack.item()).unwrap_or(0),
    }
}

fn auto_exp_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_exp::AutoExpSettings::from_settings(
        state
            .registry
            .settings(auto_exp::MODULE)
            .expect("auto exp module"),
    );
    let inventory = host.local_inventory().unwrap_or_default();
    let mut candidates = Vec::new();
    for slot in [
        auto_exp::RepairSlot::Head,
        auto_exp::RepairSlot::Chest,
        auto_exp::RepairSlot::Legs,
        auto_exp::RepairSlot::Feet,
        auto_exp::RepairSlot::MainHand,
        auto_exp::RepairSlot::OffHand,
    ] {
        if let Some(stack) = host.local_equipment(equipment_slot(slot)) {
            candidates.push(repair_candidate(host, slot, &stack));
        }
    }
    let exp_slot = inventory.iter().enumerate().find_map(|(index, stack)| {
        let stack = stack.as_ref()?;
        (stack.item().id(host) == auto_exp::EXP_BOTTLE_ID).then_some(index as u8)
    });
    let (exp_hotbar, exp_backpack) = match exp_slot {
        Some(slot) if slot < 9 => (Some(slot), None),
        Some(slot) => (None, Some(slot)),
        None => (None, None),
    };
    let input = auto_exp::AutoExpInput {
        on_ground: host.local_is_on_ground(),
        candidates,
        exp_hotbar,
        exp_backpack,
        selected: host.local_selected_slot().unwrap_or(0),
    };
    match state.combat.auto_exp.step(&settings, &input) {
        auto_exp::AutoExpAction::None => {}
        auto_exp::AutoExpAction::Throw { slot, from, restore } => {
            if let Some(from) = from {
                host.swap_inventory_slots(from, slot);
            }
            let original_look = host.local_rotation();
            if let Some([yaw, _]) = original_look {
                let _ = host.set_local_rotation(yaw, 90.0);
            }
            let _ = host.select_hotbar_slot(slot);
            let _ = host.click_mapping("key.use");
            state.combat.auto_exp_pose.schedule(restore, original_look);
        }
    }
}

fn block_pos(pos: [f64; 3]) -> [i32; 3] {
    [
        pos[0].floor() as i32,
        pos[1].floor() as i32,
        pos[2].floor() as i32,
    ]
}

/// The block id at `pos` without its properties (`minecraft:oak_stairs`).
fn block_id(host: &dyn ClientHost, level: mod_api::LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let text = host.block_state_string(state)?;
    Some(text.split('[').next().unwrap_or("").to_string())
}

/// Uses a hotbar block matching `matches` on `target` through a solid neighbour, optionally
/// looking at it. Returns the slot and look to restore a couple of ticks later.
fn place_block(
    host: &mut dyn ClientHost,
    target: [i32; 3],
    matches: impl Fn(&str) -> bool,
    rotate: bool,
) -> Option<(Option<u8>, Option<[f32; 2]>)> {
    let slot = host.local_inventory()?.iter().take(9).enumerate().find_map(
        |(index, stack)| {
            let stack = stack.as_ref()?;
            matches(&stack.item().id(host)).then_some(index as u8)
        },
    )?;
    let (level, eye, selected, original_look) = {
        let player = host.local_player()?;
        let entity = player.entity();
        let level = entity.level(host)?;
        let eye = entity.eye_position(host)?;
        (
            level,
            eye,
            host.local_selected_slot(),
            host.local_rotation(),
        )
    };
    let target_state = level.block_state(host, target)?;
    if host.block_states().replaceable(target_state) != Some(true) {
        return None;
    }
    let (neighbor, face) = (0..6).find_map(|index| {
        let (neighbor, face) = place::face_toward(target, index);
        if !level.is_loaded(host, neighbor) {
            return None;
        }
        let state = level.block_state(host, neighbor)?;
        let replaceable = host.block_states().replaceable(state)?;
        (!replaceable).then_some((neighbor, face))
    })?;
    let look = rotate.then(|| place::look_at(eye, target));
    if let Some([yaw, pitch]) = look {
        let _ = host.set_local_rotation(yaw, pitch);
    }
    let _ = host.select_hotbar_slot(slot);
    if !host.send_use_item_on(neighbor, face, false) {
        if let Some([yaw, pitch]) = original_look {
            let _ = host.set_local_rotation(yaw, pitch);
        }
        if let Some(slot) = selected {
            let _ = host.select_hotbar_slot(slot);
        }
        return None;
    }
    let restore_slot = selected.filter(|&selected| selected != slot);
    let restore_look = look.and(original_look);
    Some((restore_slot, restore_look))
}

fn apply_restore(host: &mut dyn ClientHost, pose: &mut combat::RestorePose) {
    if let Some((slot, look)) = pose.tick() {
        if let Some(slot) = slot {
            let _ = host.select_hotbar_slot(slot);
        }
        if let Some([yaw, pitch]) = look {
            let _ = host.set_local_rotation(yaw, pitch);
        }
    }
}

struct Local {
    entity: EntityRef,
    level: mod_api::LevelRef,
    pos: [f64; 3],
    eye: [f64; 3],
    rotation: [f32; 2],
    health: f32,
}

fn local_context(host: &dyn ClientHost) -> Option<Local> {
    let player = host.local_player()?;
    let entity = player.entity();
    let level = entity.level(host)?;
    let pos = entity.position(host)?;
    let eye = entity.eye_position(host)?;
    let snapshot = host.client_living_snapshot(entity);
    Some(Local {
        entity,
        level,
        pos,
        eye,
        rotation: host.local_rotation().unwrap_or([0.0, 0.0]),
        health: snapshot
            .as_ref()
            .and_then(|s| s.health)
            .unwrap_or(f32::INFINITY),
    })
}

fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn aim_at(host: &mut dyn ClientHost, eye: [f64; 3], point: [f64; 3]) {
    let dx = point[0] - eye[0];
    let dy = point[1] - eye[1];
    let dz = point[2] - eye[2];
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = -(dy.atan2(dx.hypot(dz)).to_degrees()) as f32;
    let _ = host.set_local_rotation(yaw, pitch.clamp(-90.0, 90.0));
}

/// Living entities in range of the local player, with their combat target summary.
fn set_target_entity(host: &mut dyn ClientHost, entity: Option<EntityRef>, through_walls: bool) {
    let mut targeting = ClientTargeting::default();
    targeting.entity = entity;
    targeting.hit_through_walls = through_walls;
    let _ = host.set_targeting(targeting);
}

fn scan_targets(
    host: &dyn ClientHost,
    local: &Local,
    range: f64,
    players_only: bool,
) -> Vec<(EntityRef, target::Target)> {
    let min = [
        local.pos[0] - range,
        local.pos[1] - range,
        local.pos[2] - range,
    ];
    let max = [
        local.pos[0] + range,
        local.pos[1] + range,
        local.pos[2] + range,
    ];
    let mut out = Vec::new();
    for entity in local
        .level
        .entities_in(host, min, max)
        .unwrap_or_default()
    {
        if entity == local.entity || !entity.is_alive(host).unwrap_or(false) {
            continue;
        }
        if players_only {
            let kind = entity.kind(host).map(|key| key.id(host)).unwrap_or_default();
            if kind != "minecraft:player" {
                continue;
            }
        }
        let Some(snapshot) = host.client_living_snapshot(entity) else {
            continue;
        };
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let center = [pos[0], pos[1] + 0.9, pos[2]];
        let distance = distance3(local.eye, center);
        if distance > range {
            continue;
        }
        out.push((
            entity,
            target::Target {
                id: entity.id(),
                pos,
                health: snapshot.health.unwrap_or(20.0),
                distance,
            },
        ));
    }
    out
}

fn pick_target(
    host: &dyn ClientHost,
    local: &Local,
    range: f64,
    health_first: bool,
    players_only: bool,
) -> Option<(EntityRef, target::Target)> {
    let list = scan_targets(host, local, range, players_only);
    let targets: Vec<target::Target> = list.iter().map(|(_, t)| t.clone()).collect();
    let chosen = target::pick(&targets, if health_first { 1 } else { 0 })?;
    list.into_iter().find(|(_, t)| t.id == chosen.id)
}

fn attack_entity(
    host: &mut dyn ClientHost,
    eye: [f64; 3],
    entity: EntityRef,
    pos: [f64; 3],
) {
    set_target_entity(host, Some(entity), true);
    aim_at(host, eye, [pos[0], pos[1] + 0.9, pos[2]]);
    let _ = host.click_mapping("key.attack");
}

fn set_attack(host: &mut dyn ClientHost, state: &mut State, down: bool) {
    if state.combat.attack_held != down {
        let _ = host.set_mapping_down("key.attack", down);
        state.combat.attack_held = down;
    }
}

fn release_attack(host: &mut dyn ClientHost, state: &mut State) {
    set_attack(host, state, false);
}

fn find_inventory_slot(host: &dyn ClientHost, matches: impl Fn(&str) -> bool) -> Option<u8> {
    host.local_inventory()?
        .iter()
        .take(9)
        .enumerate()
        .find_map(|(index, stack)| {
            let stack = stack.as_ref()?;
            matches(&stack.item().id(host)).then_some(index as u8)
        })
}

fn anchor_aura_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = anchor_aura::AnchorAuraSettings::from_settings(
        state
            .registry
            .settings(anchor_aura::MODULE)
            .expect("anchor aura module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let target = pick_target(host, &local, settings.target_range, settings.priority == 0, false);
    let target = target.map(|(_, t)| t);
    let action = state.combat.anchor_aura.step(
        &settings,
        target.as_ref().map(|t| t.pos),
        local.pos,
        local.health as f64,
        |pos| block_id(host, local.level, pos),
    );
    match action {
        anchor_aura::AnchorAction::None => {}
        anchor_aura::AnchorAction::Place { pos } => {
            if let Some((slot, look)) =
                place_block(host, pos, |id| id == anchor_aura::ANCHOR_ID, settings.rotate)
            {
                state.combat.anchor_aura_pose.schedule(slot, look);
            }
        }
        anchor_aura::AnchorAction::Charge { pos } => {
            let selected = host.local_selected_slot();
            let Some(slot) = find_inventory_slot(host, |id| id == anchor_aura::GLOWSTONE_ID)
            else {
                return;
            };
            let _ = host.select_hotbar_slot(slot);
            let _ = host.send_use_item_on(pos, 1, false);
            state
                .combat
                .anchor_aura_pose
                .schedule(selected.filter(|&s| s != slot), None);
        }
        anchor_aura::AnchorAction::Break { pos } => {
            aim_at(host, local.eye, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
            let _ = host.click_mapping("key.attack");
        }
    }
}

fn bed_aura_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = bed_aura::BedAuraSettings::from_settings(
        state
            .registry
            .settings(bed_aura::MODULE)
            .expect("bed aura module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let target = pick_target(host, &local, settings.target_range, settings.priority == 0, false)
        .map(|(_, t)| t);
    let action = state.combat.bed_aura.step(
        &settings,
        target.as_ref().map(|t| t.pos),
        local.pos,
        local.health as f64,
        |pos| block_id(host, local.level, pos),
    );
    match action {
        bed_aura::BedAction::None => {}
        bed_aura::BedAction::Place { pos } => {
            if let Some((slot, look)) =
                place_block(host, pos, bed_aura::is_bed, true)
            {
                state.combat.bed_aura_pose.schedule(slot, look);
            }
        }
        bed_aura::BedAction::Explode { pos } => {
            aim_at(host, local.eye, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
            let _ = host.send_use_item_on(pos, 1, false);
        }
    }
}

fn anti_bed_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = anti_bed::AntiBedSettings::from_settings(
        state
            .registry
            .settings(anti_bed::MODULE)
            .expect("anti bed module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let feet = block_pos(local.pos);
    let action = anti_bed::target(&settings, feet, |pos| block_id(host, local.level, pos));
    match action {
        anti_bed::AntiBedAction::None => release_attack(host, state),
        anti_bed::AntiBedAction::PlaceString { pos } => {
            release_attack(host, state);
            if let Some((slot, look)) = place_block(
                host,
                pos,
                |id| id == anti_bed::STRING_ID,
                settings.rotate,
            ) {
                state.combat.anti_bed_pose.schedule(slot, look);
            }
        }
        anti_bed::AntiBedAction::BreakBed { pos } => {
            aim_at(host, local.eye, [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
            set_attack(host, state, true);
        }
    }
}

fn arrow_dodge_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = arrow_dodge::ArrowDodgeSettings::from_settings(
        state
            .registry
            .settings(arrow_dodge::MODULE)
            .expect("arrow dodge module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let range = 8.0;
    let min = [local.pos[0] - range, local.pos[1] - 4.0, local.pos[2] - range];
    let max = [local.pos[0] + range, local.pos[1] + 4.0, local.pos[2] + range];
    let mut projectiles = Vec::new();
    for entity in local
        .level
        .entities_in(host, min, max)
        .unwrap_or_default()
    {
        let kind = entity.kind(host).map(|key| key.id(host)).unwrap_or_default();
        if !settings.all_projectiles && !arrow_dodge::is_arrow_kind(&kind) {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let Some(velocity) = entity.velocity(host) else {
            continue;
        };
        projectiles.push(arrow_dodge::Projectile { pos, velocity });
    }
    if let Some(velocity) = arrow_dodge::dodge(&settings, local.pos, &projectiles) {
        host.set_local_player_velocity(velocity);
    }
}

fn attribute_swap_tick(host: &mut dyn ClientHost, state: &mut State) {
    if !state.registry.is_enabled(attribute_swap::MODULE) {
        state.combat.attribute_swap.reset();
        return;
    }
    match state.combat.attribute_swap.tick() {
        attribute_swap::AttributeSwapAction::None => {}
        attribute_swap::AttributeSwapAction::Select { slot }
        | attribute_swap::AttributeSwapAction::Restore { slot } => {
            let _ = host.select_hotbar_slot(slot);
        }
    }
}

fn auto_anvil_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_anvil::AutoAnvilSettings::from_settings(
        state
            .registry
            .settings(auto_anvil::MODULE)
            .expect("auto anvil module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let Some((entity, target)) =
        pick_target(host, &local, settings.target_range, settings.priority == 0, false)
    else {
        return;
    };
    if let Some(equipment) = host
        .client_living_snapshot(entity)
        .and_then(|snapshot| snapshot.equipment)
    {
        state.combat.auto_anvil.set_target_helmet(equipment[5].is_none());
    }
    let feet = block_pos(target.pos);
    let positions =
        auto_anvil::anvil_positions(&settings, feet, |pos| block_id(host, local.level, pos));
    if !state.combat.auto_anvil.ready(&settings) {
        return;
    }
    if state.combat.auto_anvil.should_toggle_off(&settings) {
        state.registry.set_enabled(auto_anvil::MODULE, false);
        Comet::save(host, state);
        return;
    }
    if let Some(pos) = positions.first().copied()
        && let Some((slot, look)) = place_block(host, pos, auto_anvil::is_anvil_item, settings.rotate)
    {
        state.combat.auto_anvil_pose.schedule(slot, look);
        return;
    }
    if settings.place_at_feet
        && let Some(pos) = positions.first().copied()
        && let Some((slot, look)) = place_block(host, pos, auto_anvil::is_button_or_plate, settings.rotate)
    {
        state.combat.auto_anvil_pose.schedule(slot, look);
    }
}

fn menu_slot_for_player(host: &dyn ClientHost, menu: mod_api::MenuRef, index: usize) -> Option<usize> {
    let count = menu.slot_count(host)?;
    (0..count).find(|&slot| {
        matches!(
            menu.slot_backing(host, slot),
            Some(MenuSlotBacking::Player(backing)) if backing == index
        )
    })
}

fn equip_armor_via_menu(host: &mut dyn ClientHost, piece: &auto_armor::Piece) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    if menu.carried(host).flatten().is_some() {
        return;
    }
    let armor_index = match piece.slot {
        auto_armor::ArmorSlot::Head => 39,
        auto_armor::ArmorSlot::Chest => 38,
        auto_armor::ArmorSlot::Legs => 37,
        auto_armor::ArmorSlot::Feet => 36,
    };
    let Some(armor_slot) = menu_slot_for_player(host, menu, armor_index) else {
        return;
    };
    let Some(candidate_slot) = menu_slot_for_player(host, menu, piece.inventory_slot as usize)
    else {
        return;
    };
    let clicks = [
        MenuClick::Pickup {
            slot: Some(candidate_slot),
            button: MouseButton::Left,
        },
        MenuClick::Pickup {
            slot: Some(armor_slot),
            button: MouseButton::Left,
        },
        MenuClick::Pickup {
            slot: Some(candidate_slot),
            button: MouseButton::Left,
        },
    ];
    let _ = menu.click(host, &clicks);
}

fn auto_armor_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_armor::AutoArmorSettings::from_settings(
        state
            .registry
            .settings(auto_armor::MODULE)
            .expect("auto armor module"),
    );
    let inventory = host.local_inventory().unwrap_or_default();
    let mut pieces = Vec::new();
    for (index, stack) in inventory.iter().enumerate() {
        let Some(stack) = stack else { continue };
        let item_id = stack.item().id(host);
        let Some(slot) = auto_armor::armor_slot(&item_id) else {
            continue;
        };
        pieces.push(auto_armor::Piece {
            inventory_slot: index as u8,
            item_id,
            slot,
            damage: stack.damage(),
            max_damage: host.max_damage(stack.item()).unwrap_or(0),
            enchantments: stack.enchantments(),
        });
    }
    for piece in auto_armor::best_pieces(&settings, &pieces) {
        let worn_slot = match piece.slot {
            auto_armor::ArmorSlot::Head => EquipmentSlot::Head,
            auto_armor::ArmorSlot::Chest => EquipmentSlot::Chest,
            auto_armor::ArmorSlot::Legs => EquipmentSlot::Legs,
            auto_armor::ArmorSlot::Feet => EquipmentSlot::Feet,
        };
        let current = host.local_equipment(worn_slot);
        let same = current.as_ref().is_some_and(|stack| {
            stack.item().id(host) == piece.item_id && stack.damage() <= piece.damage
        });
        if same {
            continue;
        }
        if piece.slot == auto_armor::ArmorSlot::Chest {
            host.swap_chest_armor(piece.inventory_slot);
        } else {
            equip_armor_via_menu(host, &piece);
        }
    }
}

fn offhand_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = offhand::OffhandSettings::from_settings(
        state
            .registry
            .settings(offhand::MODULE)
            .expect("offhand module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let inventory = host.local_inventory().unwrap_or_default();
    let mut hotbar_item = None;
    let mut backpack_item = None;
    let mut hotbar_totem = None;
    let mut backpack_totem = None;
    for (index, stack) in inventory.iter().enumerate() {
        let Some(stack) = stack else { continue };
        let id = stack.item().id(host);
        if offhand::matches_item(&id, settings.item) {
            if index < 9 && hotbar_item.is_none() {
                hotbar_item = Some(index as u8);
            } else if index >= 9 && backpack_item.is_none() {
                backpack_item = Some(index as u8);
            }
        }
        if id == "minecraft:totem_of_undying" {
            if index < 9 && hotbar_totem.is_none() {
                hotbar_totem = Some(index as u8);
            } else if index >= 9 && backpack_totem.is_none() {
                backpack_totem = Some(index as u8);
            }
        }
    }
    let input = offhand::OffhandInput {
        offhand_id: host
            .local_equipment(EquipmentSlot::OffHand)
            .map(|stack| stack.item().id(host)),
        hotbar_item,
        backpack_item,
        hotbar_totem,
        backpack_totem,
        selected: host.local_selected_slot().unwrap_or(0),
        health: if local.health.is_finite() { local.health } else { 20.0 },
        absorption: 0.0,
        fall_flying: host.local_is_fall_flying(),
        on_ground: host.local_is_on_ground(),
    };
    match state.combat.offhand.step(&settings, &input) {
        offhand::OffhandAction::None => {}
        offhand::OffhandAction::SwapOffhand { slot, restore } => {
            let _ = host.select_hotbar_slot(slot);
            let _ = host.click_mapping("key.swapOffhand");
            if let Some(slot) = restore {
                state.combat.offhand_restore.schedule(slot);
            }
        }
        offhand::OffhandAction::PullToHotbar { slot } => {
            host.swap_inventory_slots(slot, 0);
        }
    }
    if let Some(slot) = state.combat.offhand_restore.tick() {
        let _ = host.select_hotbar_slot(slot);
    }
}

fn quiver_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = quiver::QuiverSettings::from_settings(
        state
            .registry
            .settings(quiver::MODULE)
            .expect("quiver module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let inventory = host.local_inventory().unwrap_or_default();
    let has_tipped_arrow = inventory.iter().flatten().any(|stack| {
        stack.item().id(host).contains("tipped_arrow")
    });
    let feet = block_pos(local.pos);
    let input = quiver::QuiverInput {
        bow_slot: find_inventory_slot(host, |id| id == quiver::BOW_ID),
        has_tipped_arrow,
        health: if local.health.is_finite() { local.health } else { 20.0 },
        on_ground: host.local_is_on_ground(),
        in_hole: hole_filler::is_hole(feet, |pos| block_id(host, local.level, pos)),
        using_ticks: host.local_item_use().map(|item_use| item_use.ticks_used),
    };
    match state.combat.quiver.step(&settings, &input) {
        quiver::QuiverAction::None => {}
        quiver::QuiverAction::Hold { slot } => {
            let _ = host.select_hotbar_slot(slot);
            let _ = host.set_local_rotation(local.rotation[0], 90.0);
            let _ = host.set_mapping_down("key.use", true);
            state.combat.quiver_holding = true;
        }
        quiver::QuiverAction::Release => {
            let _ = host.set_mapping_down("key.use", false);
            state.combat.quiver_holding = false;
        }
    }
}

fn auto_city_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_city::AutoCitySettings::from_settings(
        state
            .registry
            .settings(auto_city::MODULE)
            .expect("auto city module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let Some((_, target)) = pick_target(host, &local, settings.target_range, false, false) else {
        release_attack(host, state);
        return;
    };
    let feet = block_pos(target.pos);
    let Some(block) = auto_city::city_block(&settings, feet, local.pos, |pos| {
        block_id(host, local.level, pos)
    }) else {
        release_attack(host, state);
        return;
    };
    if settings.rotate {
        aim_at(host, local.eye, [block[0] as f64 + 0.5, block[1] as f64 + 0.5, block[2] as f64 + 0.5]);
    }
    if let Some(slot) = find_inventory_slot(host, auto_city::is_pickaxe) {
        let _ = host.select_hotbar_slot(slot);
    }
    set_attack(host, state, true);
}

fn auto_trap_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_trap::AutoTrapSettings::from_settings(
        state
            .registry
            .settings(auto_trap::MODULE)
            .expect("auto trap module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let Some((_, target)) =
        pick_target(host, &local, settings.target_range, settings.priority == 0, false)
    else {
        return;
    };
    let feet = block_pos(target.pos);
    let positions =
        auto_trap::trap_positions(&settings, feet, local.pos, |pos| block_id(host, local.level, pos));
    let limit = settings.blocks_per_tick.max(1) as usize;
    let mut placed = 0;
    for pos in positions {
        if placed >= limit {
            break;
        }
        if let Some((slot, look)) =
            place_block(host, pos, auto_trap::is_obsidian_item, settings.rotate)
        {
            state.combat.auto_trap_pose.schedule(slot, look);
            placed += 1;
        }
    }
    if placed == 0 && settings.self_toggle {
        state.registry.set_enabled(auto_trap::MODULE, false);
        Comet::save(host, state);
    }
}

fn self_trap_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = self_trap::SelfTrapSettings::from_settings(
        state
            .registry
            .settings(self_trap::MODULE)
            .expect("self trap module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let feet = block_pos(local.pos);
    let positions =
        self_trap::trap_positions(&settings, feet, |pos| block_id(host, local.level, pos));
    if positions.is_empty() {
        if settings.turn_off {
            state.registry.set_enabled(self_trap::MODULE, false);
            Comet::save(host, state);
        }
        return;
    }
    if let Some(pos) = positions.first().copied()
        && let Some((slot, look)) =
            place_block(host, pos, self_trap::is_block_item, settings.rotate)
    {
        state.combat.self_trap_pose.schedule(slot, look);
    }
}

fn surround_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = surround::SurroundSettings::from_settings(
        state
            .registry
            .settings(surround::MODULE)
            .expect("surround module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let feet = block_pos(local.pos);
    if settings.toggle_on_y_change && state.combat.surround.y_changed(feet[1]) {
        state.registry.set_enabled(surround::MODULE, false);
        Comet::save(host, state);
        return;
    }
    if settings.only_on_ground && !host.local_is_on_ground() {
        return;
    }
    let positions =
        surround::surround_positions(&settings, feet, |pos| block_id(host, local.level, pos));
    if positions.is_empty() {
        if settings.toggle_on_complete {
            state.registry.set_enabled(surround::MODULE, false);
            Comet::save(host, state);
        }
        return;
    }
    if !state.combat.surround.ready(&settings) {
        return;
    }
    if let Some(pos) = positions.first().copied()
        && let Some((slot, look)) =
            place_block(host, pos, surround::is_block_item, settings.rotate)
    {
        state.combat.surround_pose.schedule(slot, look);
    }
}

fn burrow_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = burrow::BurrowSettings::from_settings(
        state
            .registry
            .settings(burrow::MODULE)
            .expect("burrow module"),
    );
    if !settings.automatic {
        return;
    }
    let Some(local) = local_context(host) else {
        return;
    };
    let feet = block_pos(local.pos);
    if !burrow::headroom(feet, |pos| block_id(host, local.level, pos))
        || (settings.only_in_holes
            && !hole_filler::is_hole(feet, |pos| block_id(host, local.level, pos)))
    {
        return;
    }
    let start_y = *state.combat.burrow_start_y.get_or_insert(feet[1]);
    if !burrow::should_burrow(&settings, local.pos[1], start_y) {
        return;
    }
    if let Some((slot, look)) = place_block(
        host,
        feet,
        |id| burrow::matches_block(settings.block, id),
        settings.rotate,
    ) {
        state.combat.burrow_pose.schedule(slot, look);
        state.combat.burrow_start_y = None;
    }
}

fn hole_filler_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = hole_filler::HoleFillerSettings::from_settings(
        state
            .registry
            .settings(hole_filler::MODULE)
            .expect("hole filler module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let targets: Vec<[f64; 3]> = scan_targets(host, &local, settings.target_range, false)
        .into_iter()
        .map(|(_, t)| t.pos)
        .collect();
    let feet = block_pos(local.pos);
    let positions = hole_filler::holes(&settings, feet, local.pos, &targets, |pos| {
        block_id(host, local.level, pos)
    });
    let limit = settings.blocks_per_tick.max(1) as usize;
    let mut placed = 0;
    for pos in positions {
        if placed >= limit {
            break;
        }
        if let Some((slot, look)) =
            place_block(host, pos, hole_filler::is_block_item, settings.rotate)
        {
            state.combat.hole_filler_pose.schedule(slot, look);
            placed += 1;
        }
    }
}

fn auto_web_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = auto_web::AutoWebSettings::from_settings(
        state
            .registry
            .settings(auto_web::MODULE)
            .expect("auto web module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let Some((entity, target)) =
        pick_target(host, &local, settings.target_range, settings.priority == 1, false)
    else {
        return;
    };
    let velocity = entity.velocity(host).unwrap_or([0.0; 3]);
    let positions = auto_web::web_targets(&settings, target.pos, velocity, local.pos, |pos| {
        block_id(host, local.level, pos)
    });
    for pos in positions {
        if let Some((slot, look)) =
            place_block(host, pos, |id| id == auto_web::COBWEB_ID, settings.rotate)
        {
            state.combat.auto_web_pose.schedule(slot, look);
            break;
        }
    }
}

fn self_web_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = self_web::SelfWebSettings::from_settings(
        state
            .registry
            .settings(self_web::MODULE)
            .expect("self web module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let nearest = scan_targets(host, &local, settings.range, false)
        .into_iter()
        .map(|(_, t)| t.distance)
        .fold(None::<f64>, |best, d| Some(best.map_or(d, |b| b.min(d))));
    let feet = block_pos(local.pos);
    let positions =
        self_web::web_positions(&settings, feet, nearest, |pos| block_id(host, local.level, pos));
    if positions.is_empty() && settings.auto_toggle && settings.smart {
        state.registry.set_enabled(self_web::MODULE, false);
        Comet::save(host, state);
        return;
    }
    for pos in positions {
        if let Some((slot, look)) =
            place_block(host, pos, |id| id == self_web::COBWEB_ID, settings.rotate)
        {
            state.combat.self_web_pose.schedule(slot, look);
            break;
        }
    }
}

fn crystal_aura_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = crystal_aura::CrystalAuraSettings::from_settings(
        state
            .registry
            .settings(crystal_aura::MODULE)
            .expect("crystal aura module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let Some((target_entity, target)) =
        pick_target(host, &local, settings.target_range, true, false)
    else {
        return;
    };
    let _ = target_entity;
    let feet = block_pos(target.pos);
    let mut supports = Vec::new();
    for dx in -4..=4 {
        for dy in -3..=3 {
            for dz in -4..=4 {
                let pos = [feet[0] + dx, feet[1] + dy, feet[2] + dz];
                if let Some(id) = block_id(host, local.level, pos)
                    && crystal_aura::supports_crystal(&id)
                {
                    supports.push(pos);
                }
            }
        }
    }
    let crystals: Vec<[f64; 3]> = scan_targets(host, &local, settings.break_range, false)
        .into_iter()
        .filter_map(|(entity, _)| {
            let kind = entity.kind(host)?;
            crystal_aura::is_crystal_kind(&kind.id(host))
                .then(|| entity.position(host))
                .flatten()
        })
        .collect();
    if state.combat.crystal_aura.break_ready(&settings)
        && let Some(pos) =
            crystal_aura::best_break(&settings, target.pos, local.pos, &crystals)
    {
        aim_at(host, local.eye, pos);
        let _ = host.click_mapping("key.attack");
        return;
    }
    if settings.place
        && state.combat.crystal_aura.place_ready(&settings)
        && let Some(pos) = crystal_aura::best_place(
            &settings,
            target.pos,
            target.health,
            local.pos,
            if local.health.is_finite() { local.health } else { 20.0 },
            &supports,
        )
        && let Some((slot, look)) = place_block(
            host,
            pos,
            |id| id == crystal_aura::CRYSTAL_ID,
            settings.rotate,
        )
    {
        state.combat.crystal_aura_pose.schedule(slot, look);
    }
}

fn kill_aura_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = kill_aura::KillAuraSettings::from_settings(
        state
            .registry
            .settings(kill_aura::MODULE)
            .expect("kill aura module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let list = scan_targets(host, &local, settings.range, false);
    let targets: Vec<target::Target> = list.iter().map(|(_, t)| t.clone()).collect();
    let selected = kill_aura::select_targets(&settings, &targets);
    let Some(first) = selected.first() else {
        set_target_entity(host, None, false);
        return;
    };
    let Some((entity, _)) = list.iter().find(|(_, t)| t.id == first.id).cloned() else {
        return;
    };
    let holding_weapon = host
        .local_equipment(EquipmentSlot::MainHand)
        .is_some_and(|stack| kill_aura::is_weapon(&stack.item().id(host)));
    let attack_down = host
        .mapping("key.attack")
        .ok()
        .flatten()
        .is_some_and(|mapping| mapping.down);
    let input = kill_aura::AttackInput {
        holding_weapon,
        attack_down,
        looking_at_target: host.crosshair_living(),
        using_item: host.local_item_use().is_some(),
        attack_scale: host.local_attack_strength_scale(1.0).unwrap_or(1.0),
    };
    if !state.combat.kill_aura.can_attack(&settings, &input) {
        return;
    }
    attack_entity(host, local.eye, entity, first.pos);
}

fn bow_aimbot_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = bow_aimbot::BowAimbotSettings::from_settings(
        state
            .registry
            .settings(bow_aimbot::MODULE)
            .expect("bow aimbot module"),
    );
    let Some(local) = local_context(host) else {
        return;
    };
    let bow_drawn = host.local_item_use().filter(|item_use| {
        let stack = match item_use.hand {
            Hand::Main => host.local_held_stack(Hand::Main),
            Hand::Off => host.local_held_stack(Hand::Off),
        };
        stack.is_some_and(|stack| stack.item().id(host) == bow_spam::BOW_ID)
    });
    let Some(item_use) = bow_drawn else {
        return;
    };
    let list = scan_targets(host, &local, settings.range, true);
    let mut targets = Vec::new();
    for (entity, target) in list {
        let snapshot = host.client_living_snapshot(entity);
        if !settings.babies && snapshot.as_ref().and_then(|s| s.baby).unwrap_or(false) {
            continue;
        }
        if !settings.nametagged && entity.custom_name(host).ok().flatten().is_some() {
            continue;
        }
        targets.push(target);
    }
    let priority = match settings.priority {
        0 => 1,
        1 | 2 => 0,
        _ => 0,
    };
    let Some(target) = target::pick(&targets, priority) else {
        return;
    };
    let angles = bow_aimbot::aim_angles(
        local.eye,
        [target.pos[0], target.pos[1] + 0.9, target.pos[2]],
        item_use.ticks_used,
    );
    let _ = host.set_local_rotation(angles[0], angles[1]);
}

fn criticals_tick(host: &mut dyn ClientHost, state: &mut State) {
    if !state.registry.is_enabled(criticals::MODULE) {
        return;
    }
    let Some(local) = local_context(host) else {
        return;
    };
    let feet_id = block_id(host, local.level, block_pos(local.pos)).unwrap_or_default();
    let holding_mace = host
        .local_equipment(EquipmentSlot::MainHand)
        .is_some_and(|stack| stack.item().id(host) == "minecraft:mace");
    let input = criticals::CritInput {
        on_ground: host.local_is_on_ground(),
        in_water: feet_id.contains("water"),
        in_lava: feet_id.contains("lava"),
        on_climbable: feet_id.ends_with("ladder")
            || feet_id.ends_with("vine")
            || feet_id.contains("scaffolding"),
        in_cobweb: feet_id == "minecraft:cobweb",
        holding_mace,
        fall_flying: host.local_is_fall_flying(),
        target_living: true,
    };
    if criticals::should_crit(
        &criticals::CriticalsSettings::from_settings(
            state
                .registry
                .settings(criticals::MODULE)
                .expect("criticals module"),
        ),
        &input,
    ) {
        host.set_local_player_on_ground(false);
    }
}

fn anti_anvil_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = anti_anvil::AntiAnvilSettings::from_settings(
        state
            .registry
            .settings(anti_anvil::MODULE)
            .expect("anti anvil module"),
    );
    let target = {
        let Some(player) = host.local_player() else {
            return;
        };
        let entity = player.entity();
        let Some(pos) = entity.position(host) else {
            return;
        };
        let Some(level) = entity.level(host) else {
            return;
        };
        let base = block_pos(pos);
        anti_anvil::scan_target(base, |at| block_id(host, level, at))
    };
    if let Some(target) = target
        && let Some((slot, look)) = place_block(
            host,
            target,
            |id| id == anti_anvil::OBSIDIAN_ID,
            settings.rotate,
        )
    {
        state.combat.anti_anvil_pose.schedule(slot, look);
    }
}

fn anti_anchor_tick(host: &mut dyn ClientHost, state: &mut State) {
    let settings = anti_anchor::AntiAnchorSettings::from_settings(
        state
            .registry
            .settings(anti_anchor::MODULE)
            .expect("anti anchor module"),
    );
    let target = {
        let Some(player) = host.local_player() else {
            return;
        };
        let entity = player.entity();
        let Some(pos) = entity.position(host) else {
            return;
        };
        let Some(level) = entity.level(host) else {
            return;
        };
        let base = block_pos(pos);
        let above_two = block_id(host, level, [base[0], base[1] + 2, base[2]]);
        let above = block_id(host, level, [base[0], base[1] + 1, base[2]]);
        anti_anchor::target(base, above_two.as_deref(), above.as_deref())
    };
    if let Some(target) = target
        && let Some((slot, look)) =
            place_block(host, target, anti_anchor::is_slab, settings.rotate)
    {
        state.combat.anti_anchor_pose.schedule(slot, look);
    }
}

fn self_anvil_tick(host: &mut dyn ClientHost, state: &mut State) {
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(pos) = player.entity().position(host) else {
        return;
    };
    let target = self_anvil::placement_target(block_pos(pos));
    if let Some((slot, look)) =
        place_block(host, target, self_anvil::is_anvil_block, false)
    {
        state.combat.self_anvil_pose.schedule(slot, look);
        state.registry.set_enabled(self_anvil::MODULE, false);
        Comet::save(host, state);
    }
}

/// Runs the enabled combat modules that act every client tick.
fn combat_tick(host: &mut dyn ClientHost, state: &mut State) {
    let totem = state.registry.is_enabled(auto_totem::MODULE);
    let log = state.registry.is_enabled(auto_log::MODULE);
    let bow = state.registry.is_enabled(bow_spam::MODULE);
    let exp = state.registry.is_enabled(auto_exp::MODULE);
    let anvil = state.registry.is_enabled(anti_anvil::MODULE);
    let anchor = state.registry.is_enabled(anti_anchor::MODULE);
    let self_anvil_on = state.registry.is_enabled(self_anvil::MODULE);
    let anchor_aura_on = state.registry.is_enabled(anchor_aura::MODULE);
    let bed_aura_on = state.registry.is_enabled(bed_aura::MODULE);
    let anti_bed_on = state.registry.is_enabled(anti_bed::MODULE);
    let arrow_dodge_on = state.registry.is_enabled(arrow_dodge::MODULE);
    let attribute_swap_on = state.registry.is_enabled(attribute_swap::MODULE);
    let auto_anvil_on = state.registry.is_enabled(auto_anvil::MODULE);
    let auto_armor_on = state.registry.is_enabled(auto_armor::MODULE);
    let offhand_on = state.registry.is_enabled(offhand::MODULE);
    let quiver_on = state.registry.is_enabled(quiver::MODULE);
    let auto_city_on = state.registry.is_enabled(auto_city::MODULE);
    let auto_trap_on = state.registry.is_enabled(auto_trap::MODULE);
    let self_trap_on = state.registry.is_enabled(self_trap::MODULE);
    let surround_on = state.registry.is_enabled(surround::MODULE);
    let burrow_on = state.registry.is_enabled(burrow::MODULE);
    let hole_filler_on = state.registry.is_enabled(hole_filler::MODULE);
    let auto_web_on = state.registry.is_enabled(auto_web::MODULE);
    let self_web_on = state.registry.is_enabled(self_web::MODULE);
    let crystal_aura_on = state.registry.is_enabled(crystal_aura::MODULE);
    let bow_aimbot_on = state.registry.is_enabled(bow_aimbot::MODULE);
    let criticals_on = state.registry.is_enabled(criticals::MODULE);
    let kill_aura_on = state.registry.is_enabled(kill_aura::MODULE);
    if !log {
        state.combat.auto_log.reset();
    }
    if !exp {
        state.combat.auto_exp.reset();
    }
    if !anchor_aura_on {
        state.combat.anchor_aura.reset();
    }
    if !bed_aura_on {
        state.combat.bed_aura.reset();
    }
    if !attribute_swap_on {
        state.combat.attribute_swap.reset();
    }
    if !auto_anvil_on {
        state.combat.auto_anvil.reset();
    }
    if !offhand_on {
        state.combat.offhand.reset();
    }
    if !quiver_on {
        state.combat.quiver.reset();
    }
    if !crystal_aura_on {
        state.combat.crystal_aura.reset();
    }
    if !kill_aura_on {
        state.combat.kill_aura.reset();
    }
    if !surround_on {
        state.combat.surround.reset();
    }
    if !burrow_on {
        state.combat.burrow_start_y = None;
    }
    let playing = host.playing();
    let bow_ready = bow && playing;
    if !bow_ready && state.combat.bow_spam.was_holding() {
        let _ = host.set_mapping_down("key.use", false);
        state.combat.bow_spam.reset();
    }
    if (!quiver_on || !playing) && state.combat.quiver_holding {
        let _ = host.set_mapping_down("key.use", false);
        state.combat.quiver_holding = false;
    }
    if !kill_aura_on && host.targeting().entity.is_some() {
        set_target_entity(host, None, false);
    }
    if (!(anti_bed_on || auto_city_on) || !playing) && state.combat.attack_held {
        release_attack(host, state);
    }
    for pose in [
        &mut state.combat.auto_exp_pose,
        &mut state.combat.anti_anvil_pose,
        &mut state.combat.anti_anchor_pose,
        &mut state.combat.self_anvil_pose,
        &mut state.combat.auto_anvil_pose,
        &mut state.combat.auto_trap_pose,
        &mut state.combat.self_trap_pose,
        &mut state.combat.self_web_pose,
        &mut state.combat.surround_pose,
        &mut state.combat.burrow_pose,
        &mut state.combat.anchor_aura_pose,
        &mut state.combat.bed_aura_pose,
        &mut state.combat.auto_web_pose,
        &mut state.combat.anti_bed_pose,
        &mut state.combat.auto_city_pose,
        &mut state.combat.hole_filler_pose,
        &mut state.combat.crystal_aura_pose,
    ] {
        apply_restore(host, pose);
    }
    if let Some(slot) = state.combat.offhand_restore.tick()
        && offhand_on
    {
        let _ = host.select_hotbar_slot(slot);
    }
    let exp_ready = exp && playing;
    let anvil_ready = anvil && playing;
    let anchor_ready = anchor && playing;
    let self_anvil_ready = self_anvil_on && playing;
    let anchor_aura_ready = anchor_aura_on && playing;
    let bed_aura_ready = bed_aura_on && playing;
    let anti_bed_ready = anti_bed_on && playing;
    let arrow_dodge_ready = arrow_dodge_on && playing;
    let auto_anvil_ready = auto_anvil_on && playing;
    let auto_armor_ready = auto_armor_on && playing;
    let offhand_ready = offhand_on && playing;
    let quiver_ready = quiver_on && playing;
    let auto_city_ready = auto_city_on && playing;
    let auto_trap_ready = auto_trap_on && playing;
    let self_trap_ready = self_trap_on && playing;
    let surround_ready = surround_on && playing;
    let burrow_ready = burrow_on && playing;
    let hole_filler_ready = hole_filler_on && playing;
    let auto_web_ready = auto_web_on && playing;
    let self_web_ready = self_web_on && playing;
    let crystal_aura_ready = crystal_aura_on && playing;
    let bow_aimbot_ready = bow_aimbot_on && playing;
    let criticals_ready = criticals_on && playing;
    let kill_aura_ready = kill_aura_on && playing;
    if !(totem
        || log
        || bow_ready
        || exp_ready
        || anvil_ready
        || anchor_ready
        || self_anvil_ready
        || anchor_aura_ready
        || bed_aura_ready
        || anti_bed_ready
        || arrow_dodge_ready
        || attribute_swap_on
        || auto_anvil_ready
        || auto_armor_ready
        || offhand_ready
        || quiver_ready
        || auto_city_ready
        || auto_trap_ready
        || self_trap_ready
        || surround_ready
        || burrow_ready
        || hole_filler_ready
        || auto_web_ready
        || self_web_ready
        || crystal_aura_ready
        || bow_aimbot_ready
        || criticals_ready
        || kill_aura_ready)
    {
        return;
    }
    if totem && playing {
        auto_totem_tick(host, state);
    }
    if log {
        auto_log_tick(host, state);
    }
    if bow_ready {
        bow_spam_tick(host, state);
    }
    if exp_ready {
        auto_exp_tick(host, state);
    }
    if anvil_ready {
        anti_anvil_tick(host, state);
    }
    if anchor_ready {
        anti_anchor_tick(host, state);
    }
    if self_anvil_ready {
        self_anvil_tick(host, state);
    }
    if attribute_swap_on {
        attribute_swap_tick(host, state);
    }
    if anchor_aura_ready {
        anchor_aura_tick(host, state);
    }
    if bed_aura_ready {
        bed_aura_tick(host, state);
    }
    if anti_bed_ready {
        anti_bed_tick(host, state);
    }
    if arrow_dodge_ready {
        arrow_dodge_tick(host, state);
    }
    if auto_anvil_ready {
        auto_anvil_tick(host, state);
    }
    if auto_armor_ready {
        auto_armor_tick(host, state);
    }
    if offhand_ready {
        offhand_tick(host, state);
    }
    if quiver_ready {
        quiver_tick(host, state);
    }
    if auto_city_ready {
        auto_city_tick(host, state);
    }
    if auto_trap_ready {
        auto_trap_tick(host, state);
    }
    if self_trap_ready {
        self_trap_tick(host, state);
    }
    if surround_ready {
        surround_tick(host, state);
    }
    if burrow_ready {
        burrow_tick(host, state);
    }
    if hole_filler_ready {
        hole_filler_tick(host, state);
    }
    if auto_web_ready {
        auto_web_tick(host, state);
    }
    if self_web_ready {
        self_web_tick(host, state);
    }
    if crystal_aura_ready {
        crystal_aura_tick(host, state);
    }
    if bow_aimbot_ready {
        bow_aimbot_tick(host, state);
    }
    if criticals_ready {
        criticals_tick(host, state);
    }
    if kill_aura_ready {
        kill_aura_tick(host, state);
    }
}

fn hitboxes_tick(host: &dyn ClientHost, state: &State) {
    let expand = if state.registry.is_enabled(hitboxes::MODULE) {
        let settings = hitboxes::HitboxesSettings::from_settings(
            state
                .registry
                .settings(hitboxes::MODULE)
                .expect("hitboxes module"),
        );
        let holding_weapon = host
            .local_equipment(EquipmentSlot::MainHand)
            .is_some_and(|stack| hitboxes::is_weapon_item(&stack.item().id(host)));
        settings.expansion(holding_weapon)
    } else {
        0.0
    };
    HITBOX_EXPAND.store(expand.to_bits(), Ordering::Relaxed);
}

#[mod_api::horizon_mod]
impl Hooks for Comet {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(zoom::KEY, zoom::DEFAULT_KEY)
                .label(zoom::KEY_LABEL)
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(ui::KEY, ui::DEFAULT_KEY)
                .label(ui::KEY_LABEL)
                .context(KeyConflictContext::InGame),
        );
    }

    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        event
            .commands
            .extend(commands::USAGES.into_iter().map(Command::new));
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        if !host.on(ID) {
            return Flow::Continue;
        }
        let mut state = self.lock();
        Self::load_if_needed(host, &mut state);
        let Some(reply) = commands::handle(&mut state.registry, event.command) else {
            return Flow::Continue;
        };
        if reply.changed {
            Self::save(host, &state);
        }
        if !state.registry.is_enabled(zoom::MODULE) {
            state.zoom.clear();
        }
        drop(state);
        let _ = host.chat_line(Text::literal(reply.text));
        Flow::Cancel
    }

    fn client_level_load(&self, host: &mut dyn ClientHost, _: &mut ClientLevelLoadEvent<'_>) {
        if !host.on(ID) {
            return;
        }
        let mut state = self.lock();
        state.loaded = false;
        state.zoom.clear();
        state.combat = combat::CombatState::default();
        HITBOX_EXPAND.store(0, Ordering::Relaxed);
        Self::load_if_needed(host, &mut state);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !host.on(ID) {
            self.lock().zoom.clear();
            HITBOX_EXPAND.store(0, Ordering::Relaxed);
            return;
        }
        if self.close_menu.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
        let down = host.is_down(ID, zoom::KEY);
        let playing = host.playing();
        let mut state = self.lock();
        Self::apply_zoom_key(&mut state, down, playing);
        combat_tick(host, &mut state);
        hitboxes_tick(host, &state);
    }

    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        if !host.on(ID) || event.cancelled || event.targets.is_empty() {
            return Flow::Continue;
        }
        let selected = host.local_selected_slot();
        let mut weapon_slot = None;
        let mut swap_slot = None;
        let mut crit = None;
        {
            let mut state = self.lock();
            if state.registry.is_enabled(auto_weapon::MODULE)
                && let Some(selected) = selected
                && let Some(inventory) = host.local_inventory()
            {
                let settings = auto_weapon::AutoWeaponSettings::from_settings(
                    state
                        .registry
                        .settings(auto_weapon::MODULE)
                        .expect("auto weapon module"),
                );
                let mut weapons = Vec::new();
                for (index, stack) in inventory.iter().take(9).enumerate() {
                    let Some(stack) = stack else { continue };
                    let Some(kind) = auto_weapon::weapon_kind(&stack.item().id(host)) else {
                        continue;
                    };
                    weapons.push(auto_weapon::HotbarWeapon {
                        slot: index as u8,
                        kind,
                        damage: attack_damage(host, stack),
                        remaining_durability: host
                            .max_damage(stack.item())
                            .map(|max| max.saturating_sub(stack.damage())),
                    });
                }
                weapon_slot = auto_weapon::best_slot(selected, &weapons, &settings);
            }
            if state.registry.is_enabled(attribute_swap::MODULE)
                && let Some(selected) = selected
            {
                let settings = attribute_swap::AttributeSwapSettings::from_settings(
                    state
                        .registry
                        .settings(attribute_swap::MODULE)
                        .expect("attribute swap module"),
                );
                let holding_weapon = host
                    .local_equipment(EquipmentSlot::MainHand)
                    .is_some_and(|stack| attribute_swap::is_weapon(&stack.item().id(host)));
                match state.combat.attribute_swap.on_attack(
                    &settings,
                    selected,
                    holding_weapon,
                ) {
                    attribute_swap::AttributeSwapAction::Select { slot }
                    | attribute_swap::AttributeSwapAction::Restore { slot } => {
                        swap_slot = Some(slot);
                    }
                    attribute_swap::AttributeSwapAction::None => {}
                }
            }
            if state.registry.is_enabled(criticals::MODULE)
                && let Some(local) = local_context(host)
            {
                let settings = criticals::CriticalsSettings::from_settings(
                    state
                        .registry
                        .settings(criticals::MODULE)
                        .expect("criticals module"),
                );
                let feet_id =
                    block_id(host, local.level, block_pos(local.pos)).unwrap_or_default();
                let input = criticals::CritInput {
                    on_ground: host.local_is_on_ground(),
                    in_water: feet_id.contains("water"),
                    in_lava: feet_id.contains("lava"),
                    on_climbable: feet_id.ends_with("ladder")
                        || feet_id.ends_with("vine")
                        || feet_id.contains("scaffolding"),
                    in_cobweb: feet_id == "minecraft:cobweb",
                    holding_mace: host
                        .local_equipment(EquipmentSlot::MainHand)
                        .is_some_and(|stack| stack.item().id(host) == "minecraft:mace"),
                    fall_flying: host.local_is_fall_flying(),
                    target_living: true,
                };
                let kill_aura_on = state.registry.is_enabled(kill_aura::MODULE);
                if criticals::should_crit(&settings, &input)
                    && (!settings.only_killaura || kill_aura_on)
                {
                    crit = Some((
                        criticals::needs_airborne(&settings),
                        criticals::spoof_height(&settings),
                    ));
                }
            }
        }
        if let Some(slot) = weapon_slot {
            let _ = host.select_hotbar_slot(slot);
        }
        if let Some(slot) = swap_slot {
            let _ = host.select_hotbar_slot(slot);
        }
        if let Some((airborne, height)) = crit {
            host.set_local_player_on_ground(false);
            if airborne {
                let velocity = host
                    .local_player()
                    .and_then(|player| player.entity().velocity(host))
                    .unwrap_or([0.0; 3]);
                host.set_local_player_velocity([velocity[0], height.max(0.2), velocity[2]]);
            }
        }
        Flow::Continue
    }

    fn entity_event_received(&self, host: &mut dyn ClientHost, event: &mut EntityEventReceivedEvent) {
        if !host.on(ID) || event.event != auto_log::TOTEM_POP_EVENT {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        if event.entity != player.entity() {
            return;
        }
        let mut state = self.lock();
        if !state.registry.is_enabled(auto_log::MODULE) {
            return;
        }
        let settings = auto_log::AutoLogSettings::from_settings(
            state
                .registry
                .settings(auto_log::MODULE)
                .expect("auto log module"),
        );
        let action = state.combat.auto_log.totem_pop(&settings);
        apply_auto_log(host, &mut state, action);
    }

    fn screen_opening(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        if !host.on(ID) || !self_anvil::is_anvil_screen(event.new.menu) {
            return None;
        }
        let state = self.lock();
        (state.registry.is_enabled(self_anvil::MODULE)
            || state.registry.is_enabled(auto_anvil::MODULE))
        .then_some(ScreenOpening::Cancel)
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<mod_api::Zoom> {
        if !host.on(ID) {
            self.lock().zoom.clear();
            return None;
        }
        let down = host.is_down(ID, zoom::KEY);
        let playing = host.playing();
        let mut state = self.lock();
        if !Self::apply_zoom_key(&mut state, down, playing) {
            return None;
        }
        state.zoom.view()
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        if !host.on(ID) {
            self.lock().zoom.clear();
            return Flow::Continue;
        }
        let down = host.is_down(ID, zoom::KEY);
        let playing = host.playing();
        let mut state = self.lock();
        if !Self::apply_zoom_key(&mut state, down, playing) {
            return Flow::Continue;
        }
        if state.zoom.scroll(event.scroll[1] as f32) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_gui_pre(&self, host: &dyn ClientHost, _: &mut RenderGuiPreEvent) -> Flow {
        if !host.on(ID) {
            return Flow::Continue;
        }
        if self.lock().zoom.hides_hud() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_hand(&self, host: &dyn ClientHost, _: &mut RenderHandEvent<'_, '_>) -> Flow {
        if !host.on(ID) {
            return Flow::Continue;
        }
        if self.lock().zoom.hides_hands() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) {
            return;
        }
        let Some(snapshot) = Self::hud_snapshot(&self.lock()) else {
            return;
        };
        if let Some(options) = snapshot.coords
            && host.native_corner_shown(options.corner)
            && let Some((pos, yaw)) = player(host)
        {
            let draw = &mut *event.draw;
            let corners = &mut *event.corners;
            hud::draw_coords(draw, corners, options, pos[0], pos[1], pos[2], yaw);
        }
        if let Some(options) = snapshot.active
            && !snapshot.names.is_empty()
            && host.native_corner_shown(options.corner)
        {
            let draw = &mut *event.draw;
            let corners = &mut *event.corners;
            hud::draw_active(draw, corners, options, &snapshot.names);
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if !host.on(ID)
            || event.action != KeyAction::Press
            || host.mod_screen() == Some(ID)
            || !host.playing()
        {
            return;
        }
        let Some((bound, _)) = host.mod_key(ID, ui::KEY) else {
            return;
        };
        if event.key != bound {
            return;
        }
        {
            let mut state = self.lock();
            Self::load_if_needed(host, &mut state);
        }
        host.mod_screen_open(ID);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if !host.on(ID) || host.mod_screen() != Some(ID) {
            return;
        }
        let mouse = event.screen.mouse;
        let mut guard = self.lock();
        Self::load_if_needed(host, &mut guard);
        let state = &mut *guard;
        ui::draw(&mut *event.draw, &mut state.menu, &state.registry, mouse);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if !host.on(ID) || host.mod_screen() != Some(ID) || event.button != 0 {
            return Flow::Continue;
        }
        let at = event.screen.mouse;
        let click = {
            let mut guard = self.lock();
            let state = &mut *guard;
            let click = ui::click(&mut state.menu, &mut state.registry, at);
            if click == ui::Click::Changed {
                Self::save(host, state);
                if !state.registry.is_enabled(zoom::MODULE) {
                    state.zoom.clear();
                }
            }
            click
        };
        match click {
            ui::Click::Miss => Flow::Continue,
            ui::Click::Close => {
                self.close_menu.store(true, Ordering::Relaxed);
                Flow::Cancel
            }
            ui::Click::Hit | ui::Click::Changed => Flow::Cancel,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if !host.on(ID) || host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let step = if event.scroll[1] > 0.0 {
            -1
        } else if event.scroll[1] < 0.0 {
            1
        } else {
            return Flow::Continue;
        };
        let mut guard = self.lock();
        let state = &mut *guard;
        if ui::scroll(&mut state.menu, &state.registry, step) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

mod core;
mod modules;
mod ui;
