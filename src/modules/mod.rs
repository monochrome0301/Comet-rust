//! Built-in modules and their pure logic.
pub mod combat;
pub mod movement;
pub mod render;

use crate::core::module::{Category, Module};
use crate::core::registry::ModuleRegistry;
use crate::core::settings::Setting;
use crate::modules::combat::{
    anchor_aura, anti_anchor, anti_anvil, anti_bed, arrow_dodge, attribute_swap, auto_anvil,
    auto_armor, auto_city, auto_exp, auto_log, auto_totem, auto_trap, auto_weapon, auto_web,
    bed_aura, bow_aimbot, bow_spam, burrow, criticals, crystal_aura, hitboxes, hole_filler,
    kill_aura, offhand, quiver, self_anvil, self_trap, self_web, surround,
};
use crate::modules::render::{hud, zoom};

/// Every built-in module, registered once.
pub fn registry() -> ModuleRegistry {
    let mut registry = ModuleRegistry::new();
    for module in builtins() {
        registry
            .register(module)
            .expect("built-in module ids are unique");
    }
    registry
}

pub fn builtins() -> Vec<Module> {
    let mut modules = vec![
        Module::new(
            hud::COORDS_MODULE,
            "Coordinates",
            Category::Render,
            "Shows your position and facing on the HUD.",
        )
        .hud()
        .with_setting("corner", Setting::choice(&hud::CORNERS, 0))
        .with_setting("shadow", Setting::toggle(true)),
        Module::new(
            hud::ACTIVE_MODULE,
            "Active Modules",
            Category::Render,
            "Lists your active modules on the HUD.",
        )
        .hud()
        .with_setting("corner", Setting::choice(&hud::CORNERS, 1))
        .with_setting("shadow", Setting::toggle(true)),
        Module::new(
            zoom::MODULE,
            "Zoom",
            Category::Render,
            "Zooms your view.",
        )
        .with_setting("zoom", Setting::range(1.0, 10.0, 0.5, 6.0))
        .with_setting(
            "scroll-sensitivity",
            Setting::range(0.0, 5.0, 0.1, 1.0),
        )
        .with_setting("smooth", Setting::toggle(true))
        .with_setting("sensitivity", Setting::toggle(true))
        .with_setting("hide-hud", Setting::toggle(false))
        .with_setting("show-hands", Setting::toggle(false)),
        Module::new(
            auto_totem::MODULE,
            "Auto Totem",
            Category::Combat,
            "Automatically equips a totem in your offhand.",
        )
        .with_setting("mode", Setting::choice(&auto_totem::MODES, 0))
        .with_setting("delay", Setting::range(0.0, 20.0, 1.0, 0.0))
        .with_setting("health", Setting::range(0.0, 36.0, 1.0, 10.0)),
        Module::new(
            auto_weapon::MODULE,
            "Auto Weapon",
            Category::Combat,
            "Finds the best weapon to use in your hotbar.",
        )
        .with_setting("weapon", Setting::choice(&auto_weapon::WEAPONS, 0))
        .with_setting("threshold", Setting::range(0.0, 20.0, 1.0, 4.0))
        .with_setting("anti-break", Setting::toggle(false)),
        Module::new(
            auto_log::MODULE,
            "Auto Log",
            Category::Combat,
            "Automatically disconnects you when certain requirements are met.",
        )
        .with_setting("health", Setting::range(0.0, 19.0, 1.0, 6.0))
        .with_setting("totem-pops", Setting::range(0.0, 20.0, 1.0, 0.0))
        .with_setting("toggle-off", Setting::toggle(true)),
        Module::new(
            bow_spam::MODULE,
            "Bow Spam",
            Category::Combat,
            "Spams bows and crossbows.",
        )
        .with_setting("charge", Setting::range(4.0, 20.0, 1.0, 5.0))
        .with_setting("when-holding-right-click", Setting::toggle(false))
        .with_setting("spam-crossbows", Setting::toggle(true))
        .with_setting("crossbow-delay", Setting::range(0.0, 20.0, 1.0, 10.0))
        .with_setting("search-inventory", Setting::toggle(true)),
        Module::new(
            auto_exp::MODULE,
            "Auto EXP",
            Category::Combat,
            "Automatically repairs your armor and tools in pvp.",
        )
        .with_setting("mode", Setting::choice(&auto_exp::MODES, 2))
        .with_setting("replenish", Setting::toggle(true))
        .with_setting("only-on-ground", Setting::toggle(false))
        .with_setting("exp-slot", Setting::range(1.0, 9.0, 1.0, 6.0))
        .with_setting("min-threshold", Setting::range(1.0, 100.0, 1.0, 30.0))
        .with_setting("max-threshold", Setting::range(1.0, 100.0, 1.0, 80.0)),
        Module::new(
            anti_anvil::MODULE,
            "Anti Anvil",
            Category::Combat,
            "Automatically prevents Auto Anvil by placing between you and the anvil.",
        )
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            anti_anchor::MODULE,
            "Anti Anchor",
            Category::Combat,
            "Automatically prevents Anchor Aura by placing a slab on your head.",
        )
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            self_anvil::MODULE,
            "Self Anvil",
            Category::Combat,
            "Automatically places an anvil on you to prevent other players from going into your hole.",
        ),
        Module::new(
            hitboxes::MODULE,
            "Hitboxes",
            Category::Combat,
            "Expands entity hitboxes for picking and attacking.",
        )
        .with_setting("expand", Setting::range(0.0, 2.0, 0.05, 0.5))
        .with_setting("only-on-weapon", Setting::toggle(false)),
        Module::new(
            anchor_aura::MODULE,
            "Anchor Aura",
            Category::Combat,
            "Automatically places, charges and detonates respawn anchors.",
        )
        .with_setting("target-range", Setting::range(0.0, 10.0, 0.5, 10.0))
        .with_setting("target-priority", Setting::choice(&anchor_aura::PRIORITIES, 0))
        .with_setting("min-damage", Setting::range(0.0, 20.0, 0.5, 7.0))
        .with_setting("max-self-damage", Setting::range(0.0, 20.0, 0.5, 7.0))
        .with_setting("anti-suicide", Setting::toggle(true))
        .with_setting("swap-back", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("place", Setting::toggle(true))
        .with_setting("place-delay", Setting::range(0.0, 20.0, 1.0, 5.0))
        .with_setting("break-delay", Setting::range(0.0, 20.0, 1.0, 1.0))
        .with_setting("break-range", Setting::range(0.0, 6.0, 0.1, 4.5)),
        Module::new(
            bed_aura::MODULE,
            "Bed Aura",
            Category::Combat,
            "Automatically places and explodes beds near targets.",
        )
        .with_setting("delay", Setting::range(0.0, 20.0, 1.0, 9.0))
        .with_setting("target-range", Setting::range(0.0, 10.0, 0.5, 4.0))
        .with_setting("target-priority", Setting::choice(&bed_aura::PRIORITIES, 0))
        .with_setting("min-damage", Setting::range(0.0, 20.0, 0.5, 7.0))
        .with_setting("max-self-damage", Setting::range(0.0, 20.0, 0.5, 7.0))
        .with_setting("anti-suicide", Setting::toggle(true))
        .with_setting("auto-move", Setting::toggle(false))
        .with_setting("auto-switch", Setting::toggle(true)),
        Module::new(
            anti_bed::MODULE,
            "Anti Bed",
            Category::Combat,
            "Places string above your head to prevent bed explosions.",
        )
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("place-string", Setting::toggle(true))
        .with_setting("break-bed", Setting::toggle(true)),
        Module::new(
            arrow_dodge::MODULE,
            "Arrow Dodge",
            Category::Combat,
            "Dodges incoming projectiles.",
        )
        .with_setting("move-type", Setting::choice(&arrow_dodge::MOVE_TYPES, 0))
        .with_setting("move-speed", Setting::range(0.1, 5.0, 0.1, 1.0))
        .with_setting("distance-check", Setting::range(0.0, 5.0, 0.1, 1.0))
        .with_setting("ground-check", Setting::toggle(true))
        .with_setting("all-projectiles", Setting::toggle(false))
        .with_setting("ignore-own", Setting::toggle(true))
        .with_setting("simulation-steps", Setting::range(10.0, 500.0, 10.0, 500.0)),
        Module::new(
            attribute_swap::MODULE,
            "Attribute Swap",
            Category::Combat,
            "Swaps to an attribute-boosting item when attacking.",
        )
        .with_setting("mode", Setting::choice(&attribute_swap::MODES, 0))
        .with_setting("target-slot", Setting::range(1.0, 9.0, 1.0, 1.0))
        .with_setting("swap-on-miss", Setting::toggle(false))
        .with_setting("swap-back", Setting::toggle(true))
        .with_setting("swap-back-delay", Setting::range(0.0, 20.0, 1.0, 2.0))
        .with_setting("only-on-weapon", Setting::toggle(false)),
        Module::new(
            auto_anvil::MODULE,
            "Auto Anvil",
            Category::Combat,
            "Places anvils above targets.",
        )
        .with_setting("target-range", Setting::range(0.0, 10.0, 0.5, 4.0))
        .with_setting("target-priority", Setting::choice(&auto_anvil::PRIORITIES, 0))
        .with_setting("height", Setting::range(2.0, 10.0, 1.0, 2.0))
        .with_setting("delay", Setting::range(0.0, 20.0, 1.0, 10.0))
        .with_setting("place-at-feet", Setting::toggle(true))
        .with_setting("multi-place", Setting::toggle(true))
        .with_setting("toggle-on-break", Setting::toggle(false))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            auto_armor::MODULE,
            "Auto Armor",
            Category::Combat,
            "Automatically equips the best armor.",
        )
        .with_setting("preferred-protection", Setting::choice(&auto_armor::PROTECTIONS, 0))
        .with_setting("swap-delay", Setting::range(0.0, 20.0, 1.0, 1.0))
        .with_setting("blast-prot-leggings", Setting::toggle(true))
        .with_setting("anti-break", Setting::toggle(false))
        .with_setting("ignore-elytra", Setting::toggle(true)),
        Module::new(
            offhand::MODULE,
            "Offhand",
            Category::Combat,
            "Automatically switches your offhand item.",
        )
        .with_setting("item", Setting::choice(&offhand::ITEMS, 0))
        .with_setting("hotbar", Setting::toggle(false))
        .with_setting("min-health", Setting::range(0.0, 20.0, 0.5, 10.0))
        .with_setting("elytra", Setting::toggle(false))
        .with_setting("falling", Setting::toggle(false))
        .with_setting("explosion", Setting::toggle(true))
        .with_setting("item-switch-delay", Setting::range(0.0, 20.0, 1.0, 0.0)),
        Module::new(
            quiver::MODULE,
            "Quiver",
            Category::Combat,
            "Shoots tipped arrows at your own feet to apply effects.",
        )
        .with_setting("cooldown", Setting::range(0.0, 40.0, 1.0, 10.0))
        .with_setting("check-effects", Setting::toggle(true))
        .with_setting("silent-bow", Setting::toggle(true))
        .with_setting("only-in-holes", Setting::toggle(true))
        .with_setting("only-on-ground", Setting::toggle(true))
        .with_setting("min-health", Setting::range(0.0, 20.0, 0.5, 10.0)),
        Module::new(
            auto_city::MODULE,
            "Auto City",
            Category::Combat,
            "Mines the block supporting a target.",
        )
        .with_setting("target-range", Setting::range(0.0, 10.0, 0.5, 5.5))
        .with_setting("break-range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("switch-mode", Setting::choice(&auto_city::SWITCH_MODES, 0))
        .with_setting("support", Setting::toggle(true))
        .with_setting("place-range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            auto_trap::MODULE,
            "Auto Trap",
            Category::Combat,
            "Traps targets in obsidian.",
        )
        .with_setting("place-range", Setting::range(0.0, 6.0, 0.1, 4.0))
        .with_setting("target-range", Setting::range(0.0, 10.0, 0.5, 3.0))
        .with_setting("target-priority", Setting::choice(&auto_trap::PRIORITIES, 0))
        .with_setting("place-delay", Setting::range(0.0, 20.0, 1.0, 1.0))
        .with_setting("blocks-per-tick", Setting::range(1.0, 10.0, 1.0, 1.0))
        .with_setting("top-blocks", Setting::choice(&auto_trap::TOP_MODES, 0))
        .with_setting("bottom-blocks", Setting::choice(&auto_trap::BOTTOM_MODES, 1))
        .with_setting("self-toggle", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            self_trap::MODULE,
            "Self Trap",
            Category::Combat,
            "Traps yourself in obsidian.",
        )
        .with_setting("top-mode", Setting::choice(&self_trap::TOP_MODES, 1))
        .with_setting("bottom-mode", Setting::choice(&self_trap::BOTTOM_MODES, 0))
        .with_setting("place-delay", Setting::range(0.0, 20.0, 1.0, 1.0))
        .with_setting("center", Setting::toggle(true))
        .with_setting("turn-off", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            surround::MODULE,
            "Surround",
            Category::Combat,
            "Surrounds your feet with obsidian.",
        )
        .with_setting("delay", Setting::range(0.0, 20.0, 1.0, 0.0))
        .with_setting("blocks-per-tick", Setting::range(1.0, 10.0, 1.0, 1.0))
        .with_setting("center", Setting::choice(&surround::CENTERS, 1))
        .with_setting("double-height", Setting::toggle(false))
        .with_setting("only-on-ground", Setting::toggle(true))
        .with_setting("air-place", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("protect", Setting::toggle(true))
        .with_setting("toggle-on-y-change", Setting::toggle(true))
        .with_setting("toggle-on-complete", Setting::toggle(false)),
        Module::new(
            burrow::MODULE,
            "Burrow",
            Category::Combat,
            "Places a block inside yourself.",
        )
        .with_setting("block-to-use", Setting::choice(&burrow::BLOCKS, 0))
        .with_setting("instant", Setting::toggle(true))
        .with_setting("automatic", Setting::toggle(true))
        .with_setting("trigger-height", Setting::range(0.0, 5.0, 0.01, 1.12))
        .with_setting("rubberband-height", Setting::range(0.0, 20.0, 1.0, 12.0))
        .with_setting("only-in-holes", Setting::toggle(false))
        .with_setting("center", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            hole_filler::MODULE,
            "Hole Filler",
            Category::Combat,
            "Fills safe holes near targets.",
        )
        .with_setting("search-radius", Setting::range(1.0, 10.0, 1.0, 5.0))
        .with_setting("place-range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("doubles", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(false))
        .with_setting("place-delay", Setting::range(0.0, 20.0, 1.0, 1.0))
        .with_setting("blocks-per-tick", Setting::range(1.0, 10.0, 1.0, 3.0))
        .with_setting("smart", Setting::toggle(true))
        .with_setting("target-range", Setting::range(0.0, 12.0, 0.5, 7.0))
        .with_setting("feet-range", Setting::range(0.0, 5.0, 0.1, 1.5)),
        Module::new(
            auto_web::MODULE,
            "Auto Web",
            Category::Combat,
            "Places cobwebs on targets.",
        )
        .with_setting("place-range", Setting::range(0.0, 6.0, 0.1, 4.0))
        .with_setting("target-range", Setting::range(0.0, 12.0, 0.5, 10.0))
        .with_setting("target-priority", Setting::choice(&auto_web::PRIORITIES, 0))
        .with_setting("predict-movement", Setting::toggle(true))
        .with_setting("ticks-to-predict", Setting::range(0.0, 20.0, 0.5, 10.0))
        .with_setting("doubles", Setting::toggle(false))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            self_web::MODULE,
            "Self Web",
            Category::Combat,
            "Places cobwebs on yourself.",
        )
        .with_setting("mode", Setting::choice(&self_web::MODES, 0))
        .with_setting("range", Setting::range(0.0, 10.0, 0.5, 3.0))
        .with_setting("double-place", Setting::toggle(false))
        .with_setting("auto-toggle", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true)),
        Module::new(
            crystal_aura::MODULE,
            "Crystal Aura",
            Category::Combat,
            "Automatically places and breaks end crystals.",
        )
        .with_setting("target-range", Setting::range(0.0, 12.0, 0.5, 10.0))
        .with_setting("min-damage", Setting::range(0.0, 20.0, 0.5, 6.0))
        .with_setting("max-damage", Setting::range(0.0, 20.0, 0.5, 6.0))
        .with_setting("anti-suicide", Setting::toggle(true))
        .with_setting("ignore-nakeds", Setting::toggle(false))
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("auto-switch", Setting::choice(&crystal_aura::AUTO_SWITCH, 0))
        .with_setting("place", Setting::toggle(true))
        .with_setting("place-delay", Setting::range(0.0, 20.0, 1.0, 0.0))
        .with_setting("place-range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("face-place", Setting::toggle(true))
        .with_setting("face-place-health", Setting::range(0.0, 20.0, 0.5, 8.0))
        .with_setting("break", Setting::toggle(true))
        .with_setting("break-delay", Setting::range(0.0, 20.0, 1.0, 0.0))
        .with_setting("break-range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("only-own", Setting::toggle(false)),
        Module::new(
            bow_aimbot::MODULE,
            "Bow Aimbot",
            Category::Combat,
            "Aims your bow at targets.",
        )
        .with_setting("range", Setting::range(0.0, 50.0, 1.0, 20.0))
        .with_setting("priority", Setting::choice(&bow_aimbot::PRIORITIES, 0))
        .with_setting("babies", Setting::toggle(true))
        .with_setting("nametagged", Setting::toggle(false)),
        Module::new(
            criticals::MODULE,
            "Criticals",
            Category::Combat,
            "Makes every attack a critical hit.",
        )
        .with_setting("mode", Setting::choice(&criticals::MODES, 1))
        .with_setting("only-killaura", Setting::toggle(false))
        .with_setting("smash-attack", Setting::toggle(true))
        .with_setting("additional-height", Setting::range(0.0, 5.0, 0.1, 0.0)),
        Module::new(
            kill_aura::MODULE,
            "Kill Aura",
            Category::Combat,
            "Automatically attacks entities around you.",
        )
        .with_setting("attack-when-holding", Setting::choice(&kill_aura::HOLDING_MODES, 0))
        .with_setting("rotate", Setting::choice(&["none", "always"], 0))
        .with_setting("auto-switch", Setting::toggle(false))
        .with_setting("range", Setting::range(0.0, 6.0, 0.1, 4.5))
        .with_setting("walls-range", Setting::range(0.0, 6.0, 0.1, 3.5))
        .with_setting("max-targets", Setting::range(1.0, 10.0, 1.0, 1.0))
        .with_setting("priority", Setting::choice(&kill_aura::PRIORITIES, 0))
        .with_setting("only-on-click", Setting::toggle(false))
        .with_setting("only-on-look", Setting::toggle(false))
        .with_setting("pause-on-use", Setting::toggle(false))
        .with_setting("custom-delay", Setting::toggle(false))
        .with_setting("hit-delay", Setting::range(0.0, 20.0, 1.0, 11.0)),
    ];
    modules.extend(extra_render_modules());
    modules
}

fn extra_render_modules() -> Vec<Module> {
    let mut modules = vec![
        Module::new(
            render::better_tab::MODULE,
            "BetterTab",
            Category::Render,
            "Various improvements to the tab list.",
        )
        .with_setting("tablist-size", Setting::range(0.0, 1000.0, 1.0, 100.0))
        .with_setting("column-height", Setting::range(1.0, 100.0, 1.0, 20.0))
        .with_setting("highlight-self", Setting::toggle(true))
        .with_setting("self-color", Setting::color(0xFA821E))
        .with_setting("highlight-friends", Setting::toggle(true))
        .with_setting("accurate-latency", Setting::toggle(true))
        .with_setting("gamemode", Setting::toggle(false)),
        Module::new(
            render::better_tooltips::MODULE,
            "BetterTooltips",
            Category::Render,
            "Displays more useful tooltips for certain items.",
        )
        .with_setting(
            "display-when",
            Setting::choice(&render::better_tooltips::DISPLAY_MODES, 0),
        )
        .with_setting("open-contents", Setting::toggle(true))
        .with_setting("pause-in-creative", Setting::toggle(true))
        .with_setting("containers", Setting::toggle(true))
        .with_setting("compact-shulker-tooltip", Setting::toggle(true))
        .with_setting("echests", Setting::toggle(true))
        .with_setting("maps", Setting::toggle(true))
        .with_setting("map-scale", Setting::range(1.0, 10.0, 1.0, 1.0))
        .with_setting("books", Setting::toggle(true))
        .with_setting("banners", Setting::toggle(true))
        .with_setting("entities-in-buckets", Setting::toggle(true))
        .with_setting("bundles", Setting::toggle(true))
        .with_setting("food-info", Setting::toggle(true))
        .with_setting("byte-size", Setting::toggle(true))
        .with_setting(
            "byte-size-format",
            Setting::choice(&render::better_tooltips::SIZE_FORMATS, 3),
        )
        .with_setting("status-effects", Setting::toggle(true))
        .with_setting("tooltip", Setting::toggle(false))
        .with_setting("tooltip-components", Setting::toggle(false)),
        Module::new(
            render::block_esp::MODULE,
            "BlockESP",
            Category::Render,
            "Renders specified blocks through walls.",
        )
        .with_setting(
            "blocks",
            Setting::choice(&render::block_esp::BLOCK_MODES, 0),
        )
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 0))
        .with_setting("line-color", Setting::color(0x00FFC8))
        .with_setting("side-color", Setting::color(0x00FFC8))
        .with_setting("tracer", Setting::toggle(true))
        .with_setting("tracer-color", Setting::color(0x00FFC8))
        .with_setting("tracers", Setting::toggle(false)),
        Module::new(
            render::block_selection::MODULE,
            "BlockSelection",
            Category::Render,
            "Displays the targeted block outline.",
        )
        .with_setting("advanced", Setting::toggle(true))
        .with_setting("single-side", Setting::toggle(false))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xFFFFFF))
        .with_setting("line-color", Setting::color(0xFFFFFF))
        .with_setting("hide-when-inside-block", Setting::toggle(true)),
        Module::new(
            render::blur::MODULE,
            "Blur",
            Category::Render,
            "Blurs the menu background.",
        )
        .with_setting("strength", Setting::range(1.0, 20.0, 1.0, 5.0))
        .with_setting("fade-time", Setting::range(0.0, 1000.0, 10.0, 100.0))
        .with_setting("meteor", Setting::toggle(true))
        .with_setting("inventories", Setting::toggle(true))
        .with_setting("chat", Setting::toggle(false))
        .with_setting("other", Setting::toggle(true)),
        Module::new(
            render::boss_stack::MODULE,
            "BossStack",
            Category::Render,
            "Stacks boss bars.",
        )
        .with_setting("stack", Setting::toggle(true))
        .with_setting("hide-name", Setting::toggle(false))
        .with_setting("spacing", Setting::range(0.0, 50.0, 1.0, 10.0)),
        Module::new(
            render::breadcrumbs::MODULE,
            "Breadcrumbs",
            Category::Render,
            "Displays a trail behind where you have walked.",
        )
        .with_setting("color", Setting::color(0xE11919))
        .with_setting("max-sections", Setting::range(1.0, 5000.0, 1.0, 1000.0))
        .with_setting("section-length", Setting::range(0.05, 2.0, 0.05, 0.5)),
        Module::new(
            render::break_indicators::MODULE,
            "BreakIndicators",
            Category::Render,
            "Renders the progress of a block being broken.",
        )
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("packet-mine", Setting::toggle(true))
        .with_setting("start-side-color", Setting::color(0x19FC19))
        .with_setting("start-line-color", Setting::color(0x19FC19))
        .with_setting("end-side-color", Setting::color(0xFF1919))
        .with_setting("end-line-color", Setting::color(0xFF1919)),
        Module::new(
            render::camera_tweaks::MODULE,
            "CameraTweaks",
            Category::Render,
            "Tweaks the camera.",
        )
        .with_setting("clip", Setting::toggle(true))
        .with_setting("camera-distance", Setting::range(0.0, 20.0, 0.5, 4.0))
        .with_setting("scrolling", Setting::toggle(true))
        .with_setting("sensitivity", Setting::range(0.0, 10.0, 0.1, 1.0)),
        Module::new(
            render::chams::MODULE,
            "Chams",
            Category::Render,
            "Tweaks rendering of entities.",
        )
        .with_setting("shader", Setting::choice(&render::chams::SHADERS, 0))
        .with_setting("color", Setting::color(0xFFFFFF))
        .with_setting("ignore-self", Setting::toggle(true))
        .with_setting("players", Setting::toggle(false))
        .with_setting("players-ignore-self", Setting::toggle(false))
        .with_setting("players-texture", Setting::toggle(false))
        .with_setting("players-color", Setting::color(0xC687FE))
        .with_setting("players-scale", Setting::range(0.1, 3.0, 0.05, 1.0))
        .with_setting("crystals", Setting::toggle(false))
        .with_setting("crystals-scale", Setting::range(0.1, 3.0, 0.05, 0.6))
        .with_setting("crystals-bounce", Setting::range(0.0, 2.0, 0.05, 0.6))
        .with_setting("crystals-rotation-speed", Setting::range(0.0, 5.0, 0.05, 0.3))
        .with_setting("crystals-texture", Setting::toggle(true))
        .with_setting("crystals-color", Setting::color(0xC687FE))
        .with_setting("hand", Setting::toggle(false))
        .with_setting("hand-texture", Setting::toggle(false))
        .with_setting("hand-color", Setting::color(0xC687FE)),
        Module::new(
            render::city_esp::MODULE,
            "CityESP",
            Category::Render,
            "Displays blocks that can be broken in order to city another player.",
        )
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xE10000))
        .with_setting("line-color", Setting::color(0xE10000)),
        Module::new(
            render::entity_owner::MODULE,
            "EntityOwner",
            Category::Render,
            "Displays the name of the player who owns the entity you're looking at.",
        )
        .with_setting("scale", Setting::range(0.0, 5.0, 0.1, 1.0)),
        Module::new(
            render::esp::MODULE,
            "ESP",
            Category::Render,
            "Renders entities through walls.",
        )
        .with_setting("mode", Setting::choice(&render::esp::MODES, 2))
        .with_setting("highlight-target", Setting::toggle(false))
        .with_setting("target-hitbox", Setting::toggle(true))
        .with_setting("outline-width", Setting::range(0.0, 10.0, 0.5, 2.0))
        .with_setting("glow-multiplier", Setting::range(0.0, 10.0, 0.5, 3.5))
        .with_setting("ignore-self", Setting::toggle(true))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("fill-opacity", Setting::range(0.0, 1.0, 0.05, 0.3))
        .with_setting("fade-distance", Setting::range(0.0, 64.0, 0.5, 3.0))
        .with_setting("entities", Setting::choice(&render::esp::ENTITY_MODES, 0))
        .with_setting("color-mode", Setting::choice(&render::esp::COLOR_MODES, 0))
        .with_setting("show-friend-colors", Setting::toggle(true))
        .with_setting("non-living-entity-color", Setting::color(0x191919))
        .with_setting("players-color", Setting::color(0xFFFFFF))
        .with_setting("animals-color", Setting::color(0x19FF19))
        .with_setting("water-animals-color", Setting::color(0x1919FF))
        .with_setting("monsters-color", Setting::color(0xFF1919))
        .with_setting("ambient-color", Setting::color(0x191919))
        .with_setting("misc-color", Setting::color(0xAFAFAF))
        .with_setting("target-color", Setting::color(0xC8C8C8))
        .with_setting("target-hitbox-color", Setting::color(0x64C8C8)),
        Module::new(
            render::freecam::MODULE,
            "Freecam",
            Category::Render,
            "Allows the camera to move away from the player.",
        )
        .with_setting("speed", Setting::range(0.0, 10.0, 0.1, 1.0))
        .with_setting("speed-scroll-sensitivity", Setting::range(0.0, 10.0, 0.1, 0.0))
        .with_setting("stay-sneaking", Setting::toggle(true))
        .with_setting("toggle-on-damage", Setting::toggle(false))
        .with_setting("toggle-on-death", Setting::toggle(false))
        .with_setting("toggle-on-log", Setting::toggle(true))
        .with_setting("reload-chunks", Setting::toggle(true))
        .with_setting("show-hands", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(false))
        .with_setting("static", Setting::toggle(true))
        .with_setting("click-to-path", Setting::toggle(false))
        .with_setting("double-click", Setting::toggle(false)),
        Module::new(
            render::free_look::MODULE,
            "FreeLook",
            Category::Render,
            "Allows more rotation options in third person.",
        )
        .with_setting("mode", Setting::choice(&render::free_look::MODES, 0))
        .with_setting("toggle-perspective", Setting::toggle(true))
        .with_setting("camera-sensitivity", Setting::range(0.0, 100.0, 1.0, 8.0))
        .with_setting("arrows-control-opposite", Setting::toggle(true))
        .with_setting("arrow-speed", Setting::range(0.0, 20.0, 0.5, 4.0)),
        Module::new(
            render::fullbright::MODULE,
            "Fullbright",
            Category::Render,
            "Makes everything brighter.",
        )
        .with_setting("mode", Setting::choice(&render::fullbright::MODES, 0))
        .with_setting(
            "light-type",
            Setting::choice(&render::fullbright::LIGHT_TYPES, 0),
        )
        .with_setting("minimum-light-level", Setting::range(0.0, 15.0, 1.0, 8.0)),
        Module::new(
            render::hand_view::MODULE,
            "HandView",
            Category::Render,
            "Alters the way items are rendered in your hands.",
        )
        .with_setting("server-rotations", Setting::toggle(false))
        .with_setting("old-animations", Setting::toggle(false))
        .with_setting("skip-swapping-animation", Setting::toggle(false))
        .with_setting("disable-food-animation", Setting::toggle(false))
        .with_setting("sword-slash", Setting::toggle(false))
        .with_setting(
            "swing-mode",
            Setting::choice(&render::hand_view::SWING_MODES, 2),
        )
        .with_setting("swing-speed", Setting::range(0.0, 20.0, 1.0, 6.0))
        .with_setting("main-hand-progress", Setting::range(0.0, 25.0, 1.0, 0.0))
        .with_setting("off-hand-progress", Setting::range(0.0, 25.0, 1.0, 0.0)),
        Module::new(
            render::hole_esp::MODULE,
            "HoleESP",
            Category::Render,
            "Displays holes that you will take less damage in.",
        )
        .with_setting("horizontal-radius", Setting::range(0.0, 64.0, 1.0, 10.0))
        .with_setting("vertical-radius", Setting::range(0.0, 32.0, 1.0, 5.0))
        .with_setting("min-height", Setting::range(1.0, 20.0, 1.0, 3.0))
        .with_setting("doubles", Setting::toggle(true))
        .with_setting("ignore-own", Setting::toggle(false))
        .with_setting("webs", Setting::toggle(false))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("height", Setting::range(0.0, 3.0, 0.05, 0.2))
        .with_setting("top-quad", Setting::toggle(true))
        .with_setting("bottom-quad", Setting::toggle(false))
        .with_setting("bedrock-top", Setting::color(0x64FF00))
        .with_setting("bedrock-bottom", Setting::color(0x64FF00))
        .with_setting("obsidian-top", Setting::color(0xFF0000))
        .with_setting("obsidian-bottom", Setting::color(0xFF0000))
        .with_setting("mixed-top", Setting::color(0xFF7F00))
        .with_setting("mixed-bottom", Setting::color(0xFF7F00)),
        Module::new(
            render::item_highlight::MODULE,
            "ItemHighlight",
            Category::Render,
            "Highlights items in inventories.",
        )
        .with_setting("color", Setting::color(0xE119FF)),
        Module::new(
            render::item_physics::MODULE,
            "ItemPhysics",
            Category::Render,
            "Applies physics to items on the ground.",
        )
        .with_setting("random-rotation", Setting::toggle(true)),
        Module::new(
            render::light_overlay::MODULE,
            "LightOverlay",
            Category::Render,
            "Shows blocks where mobs can spawn.",
        )
        .with_setting("horizontal-range", Setting::range(0.0, 32.0, 1.0, 8.0))
        .with_setting("vertical-range", Setting::range(0.0, 16.0, 1.0, 4.0))
        .with_setting("see-through-blocks", Setting::toggle(false))
        .with_setting("light-level", Setting::range(0.0, 15.0, 1.0, 0.0))
        .with_setting("color", Setting::color(0xE11919))
        .with_setting("potential-color", Setting::color(0xE1E119)),
        Module::new(
            render::logout_spots::MODULE,
            "LogoutSpots",
            Category::Render,
            "Displays a box where another player has logged out at.",
        )
        .with_setting("scale", Setting::range(0.0, 5.0, 0.1, 1.0))
        .with_setting("full-height", Setting::toggle(true))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xFF00FF))
        .with_setting("line-color", Setting::color(0xFF00FF))
        .with_setting("name-color", Setting::color(0xFFFFFF))
        .with_setting("name-background-color", Setting::color(0x000000)),
        Module::new(
            render::marker::MODULE,
            "Marker",
            Category::Render,
            "Renders shapes. Useful for large scale projects",
        )
        .with_setting("active", Setting::toggle(false))
        .with_setting(
            "dimension",
            Setting::choice(&render::marker::DIMENSIONS, 0),
        )
        .with_setting("mode", Setting::choice(&render::marker::MODES, 0))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0x0064FF))
        .with_setting("line-color", Setting::color(0x0064FF)),
        Module::new(
            render::nametags::MODULE,
            "Nametags",
            Category::Render,
            "Displays customizable nametags above players, items and other entities.",
        )
        .with_setting(
            "entities",
            Setting::choice(&render::nametags::ENTITY_MODES, 1),
        )
        .with_setting("scale", Setting::range(0.0, 5.0, 0.05, 1.1))
        .with_setting("ignore-self", Setting::toggle(true))
        .with_setting("ignore-friends", Setting::toggle(false))
        .with_setting("ignore-bots", Setting::toggle(true))
        .with_setting("culling", Setting::toggle(false))
        .with_setting("culling-range", Setting::range(0.0, 128.0, 1.0, 20.0))
        .with_setting("culling-count", Setting::range(0.0, 500.0, 1.0, 50.0))
        .with_setting("health", Setting::toggle(true))
        .with_setting("use-display-name", Setting::toggle(false))
        .with_setting("gamemode", Setting::toggle(false))
        .with_setting("distance", Setting::toggle(false))
        .with_setting("ping", Setting::toggle(true))
        .with_setting("items", Setting::toggle(true))
        .with_setting("item-spacing", Setting::range(0.0, 20.0, 1.0, 2.0))
        .with_setting("ignore-empty-slots", Setting::toggle(true))
        .with_setting(
            "durability",
            Setting::choice(&render::nametags::DURABILITIES, 0),
        )
        .with_setting("display-enchantments", Setting::toggle(false))
        .with_setting(
            "enchantment-position",
            Setting::choice(&render::nametags::ENCHANT_POSITIONS, 0),
        )
        .with_setting("enchant-name-length", Setting::range(1.0, 100.0, 1.0, 3.0))
        .with_setting("enchant-text-scale", Setting::range(0.0, 5.0, 0.05, 1.0))
        .with_setting("show-count", Setting::toggle(true))
        .with_setting("background-color", Setting::color(0x000000))
        .with_setting("name-color", Setting::color(0xFFFFFF))
        .with_setting("ping-color", Setting::color(0x14AAAA))
        .with_setting("gamemode-color", Setting::color(0xE8B923))
        .with_setting(
            "distance-color-mode",
            Setting::choice(&render::nametags::DISTANCE_MODES, 0),
        )
        .with_setting("distance-color", Setting::color(0x969696)),
        Module::new(
            render::pop_chams::MODULE,
            "PopChams",
            Category::Render,
            "Renders a ghost where players pop totem.",
        )
        .with_setting("only-one", Setting::toggle(false))
        .with_setting("render-time", Setting::range(0.1, 6.0, 0.1, 1.0))
        .with_setting("y-modifier", Setting::range(-4.0, 4.0, 0.1, 0.75))
        .with_setting("scale-modifier", Setting::range(-4.0, 4.0, 0.1, -0.25))
        .with_setting("fade-out", Setting::toggle(true))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xFFFFFF))
        .with_setting("line-color", Setting::color(0xFFFFFF)),
        Module::new(
            render::storage_esp::MODULE,
            "StorageESP",
            Category::Render,
            "Renders all specified storage blocks.",
        )
        .with_setting("mode", Setting::choice(&render::storage_esp::MODES, 1))
        .with_setting("tracers", Setting::toggle(false))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("fill-opacity", Setting::range(0.0, 255.0, 1.0, 50.0))
        .with_setting("width", Setting::range(0.0, 10.0, 0.5, 1.0))
        .with_setting("glow-multiplier", Setting::range(0.0, 10.0, 0.5, 3.5))
        .with_setting("chest", Setting::color(0xFFA000))
        .with_setting("trapped-chest", Setting::color(0xFF0000))
        .with_setting("barrel", Setting::color(0xFFA000))
        .with_setting("shulker", Setting::color(0xFFA000))
        .with_setting("ender-chest", Setting::color(0x7800FF))
        .with_setting("other", Setting::color(0x8C8C8C))
        .with_setting("fade-distance", Setting::range(0.0, 64.0, 0.5, 6.0))
        .with_setting("hide-opened", Setting::toggle(false))
        .with_setting("opened-color", Setting::color(0xCB5ACB)),
        Module::new(
            render::time_changer::MODULE,
            "TimeChanger",
            Category::Render,
            "Changes the time of day.",
        )
        .with_setting("time", Setting::range(0.0, 24000.0, 1.0, 0.0)),
        Module::new(
            render::tracers::MODULE,
            "Tracers",
            Category::Render,
            "Displays tracer lines to specified entities.",
        )
        .with_setting(
            "entities",
            Setting::choice(&render::tracers::ENTITY_MODES, 0),
        )
        .with_setting("ignore-self", Setting::toggle(false))
        .with_setting("ignore-friends", Setting::toggle(false))
        .with_setting("show-invisible", Setting::toggle(true))
        .with_setting("style", Setting::choice(&render::tracers::STYLES, 0))
        .with_setting("target", Setting::choice(&render::tracers::TARGETS, 1))
        .with_setting("stem", Setting::toggle(true))
        .with_setting("max-distance", Setting::range(0.0, 256.0, 1.0, 256.0))
        .with_setting("distance-offscreen", Setting::range(0.0, 1000.0, 1.0, 200.0))
        .with_setting("size-offscreen", Setting::range(0.0, 50.0, 1.0, 10.0))
        .with_setting("blink-offscreen", Setting::toggle(true))
        .with_setting("blink-offscreen-speed", Setting::range(0.0, 20.0, 1.0, 4.0))
        .with_setting("distance-colors", Setting::toggle(false))
        .with_setting("show-friend-colors", Setting::toggle(true))
        .with_setting("players-colors", Setting::color(0xCDCDCD))
        .with_setting("animals-color", Setting::color(0x91FF91))
        .with_setting("water-animals-color", Setting::color(0x9191FF))
        .with_setting("monsters-color", Setting::color(0xFF9191))
        .with_setting("ambient-color", Setting::color(0x4B4B4B))
        .with_setting("misc-color", Setting::color(0x919191)),
        Module::new(
            render::trail::MODULE,
            "Trail",
            Category::Render,
            "Renders a customizable trail behind your player.",
        )
        .with_setting(
            "particles",
            Setting::choice(&render::trail::PARTICLE_MODES, 2),
        )
        .with_setting("pause-when-stationary", Setting::toggle(true)),
        Module::new(
            render::trajectories::MODULE,
            "Trajectories",
            Category::Render,
            "Predicts the trajectory of throwable items.",
        )
        .with_setting("other-players", Setting::toggle(true))
        .with_setting("fired-projectiles", Setting::toggle(false))
        .with_setting("ignore-wither-skulls", Setting::toggle(false))
        .with_setting("accurate", Setting::toggle(false))
        .with_setting("simulation-steps", Setting::range(1.0, 5000.0, 1.0, 500.0))
        .with_setting(
            "ignore-rendering-first-ticks",
            Setting::range(0.0, 20.0, 1.0, 3.0),
        )
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xFF9600))
        .with_setting("line-color", Setting::color(0xFF9600))
        .with_setting("render-position-boxes", Setting::toggle(false))
        .with_setting("position-box-size", Setting::range(0.01, 0.1, 0.01, 0.02))
        .with_setting("position-side-color", Setting::color(0xFF9600))
        .with_setting("position-line-color", Setting::color(0xFF9600)),
        Module::new(
            render::tunnel_esp::MODULE,
            "TunnelESP",
            Category::Render,
            "Highlights tunnels.",
        )
        .with_setting("height", Setting::range(0.01, 1.0, 0.01, 0.1))
        .with_setting("connected", Setting::toggle(true))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("side-color", Setting::color(0xFFAF19))
        .with_setting("line-color", Setting::color(0xFFAF19)),
        Module::new(
            render::void_esp::MODULE,
            "VoidESP",
            Category::Render,
            "Renders holes in bedrock layers that lead to the void.",
        )
        .with_setting("air-only", Setting::toggle(false))
        .with_setting("horizontal-radius", Setting::range(0.0, 256.0, 1.0, 64.0))
        .with_setting("hole-height", Setting::range(1.0, 5.0, 1.0, 1.0))
        .with_setting("nether-roof", Setting::toggle(true))
        .with_setting("shape-mode", Setting::choice(&render::shape::SHAPE_MODES, 2))
        .with_setting("fill-color", Setting::color(0xE11919))
        .with_setting("line-color", Setting::color(0xE119FF)),
        Module::new(
            render::wall_hack::MODULE,
            "WallHack",
            Category::Render,
            "Makes blocks see-through.",
        )
        .with_setting("opacity", Setting::range(0.0, 255.0, 1.0, 0.0))
        .with_setting("blocks", Setting::choice(&render::wall_hack::TARGETS, 0))
        .with_setting("occlude-chunks", Setting::toggle(false)),
        Module::new(
            render::waypoints::MODULE,
            "Waypoints",
            Category::Render,
            "Allows you to create waypoints.",
        )
        .with_setting("text-render-distance", Setting::range(0.0, 500.0, 1.0, 100.0))
        .with_setting("waypoint-fade-distance", Setting::range(0.0, 100.0, 1.0, 20.0))
        .with_setting("max-death-positions", Setting::range(0.0, 100.0, 1.0, 0.0))
        .with_setting("chat", Setting::toggle(false)),
        Module::new(
            render::weather_changer::MODULE,
            "WeatherChanger",
            Category::Render,
            "Changes the weather.",
        )
        .with_setting("rain-level", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("thunder-level", Setting::range(0.0, 1.0, 0.01, 0.0)),
        Module::new(
            render::xray::MODULE,
            "Xray",
            Category::Render,
            "Shows only selected blocks.",
        )
        .with_setting("blocks", Setting::choice(&render::xray::WHITELISTS, 0))
        .with_setting("opacity", Setting::range(0.0, 100.0, 1.0, 25.0))
        .with_setting(
            "fluid-opacity",
            Setting::choice(&render::xray::FLUID_MODES, 3),
        )
        .with_setting("exposed-only", Setting::toggle(false)),
        Module::new(
            movement::air_jump::MODULE,
            "AirJump",
            Category::Movement,
            "Jump in mid air.",
        )
        .with_setting("maintain-level", Setting::toggle(false)),
        Module::new(
            movement::anchor::MODULE,
            "Anchor",
            Category::Movement,
            "Helps you anchor down to the ground.",
        )
        .with_setting("max-height", Setting::range(0.0, 50.0, 1.0, 10.0))
        .with_setting("min-pitch", Setting::range(-90.0, 90.0, 1.0, 0.0))
        .with_setting("cancel-jump-in-hole", Setting::toggle(false))
        .with_setting("pull", Setting::toggle(false))
        .with_setting("pull-speed", Setting::range(0.0, 5.0, 0.1, 0.3)),
        Module::new(
            movement::anti_void::MODULE,
            "AntiVoid",
            Category::Movement,
            "Prevents you from falling into the void.",
        )
        .with_setting("mode", Setting::choice(&movement::anti_void::MODES, 1)),
        Module::new(
            movement::auto_jump::MODULE,
            "AutoJump",
            Category::Movement,
            "Automatically jumps.",
        )
        .with_setting("mode", Setting::choice(&movement::auto_jump::MODES, 0))
        .with_setting("jump-if", Setting::choice(&movement::auto_jump::JUMP_IF, 2))
        .with_setting("velocity-height", Setting::range(0.0, 10.0, 0.05, 0.25)),
        Module::new(
            movement::auto_walk::MODULE,
            "AutoWalk",
            Category::Movement,
            "Automatically walks.",
        )
        .with_setting("mode", Setting::choice(&movement::auto_walk::MODES, 1))
        .with_setting(
            "simple-direction",
            Setting::choice(&movement::auto_walk::DIRECTIONS, 0),
        )
        .with_setting("disable-on-input", Setting::toggle(false))
        .with_setting("disable-on-y-change", Setting::toggle(false))
        .with_setting("no-unloaded-chunks", Setting::toggle(true)),
        Module::new(
            movement::auto_wasp::MODULE,
            "AutoWasp",
            Category::Movement,
            "Automatically flies towards players with an elytra.",
        )
        .with_setting("horizontal-speed", Setting::range(0.0, 50.0, 0.1, 2.0))
        .with_setting("vertical-speed", Setting::range(0.0, 50.0, 0.1, 3.0))
        .with_setting("avoid-landing", Setting::toggle(true))
        .with_setting("predict-movement", Setting::toggle(true))
        .with_setting("only-friends", Setting::toggle(false))
        .with_setting(
            "action-on-target-loss",
            Setting::choice(&movement::auto_wasp::ACTIONS, 0),
        )
        .with_setting("offset-x", Setting::range(-10.0, 10.0, 0.1, 0.0))
        .with_setting("offset-y", Setting::range(-10.0, 10.0, 0.1, 0.0))
        .with_setting("offset-z", Setting::range(-10.0, 10.0, 0.1, 0.0)),
        Module::new(
            movement::blink::MODULE,
            "Blink",
            Category::Movement,
            "Teleports you forward by holding packets.",
        )
        .with_setting("render-original", Setting::toggle(true))
        .with_setting("pulse-delay", Setting::range(0.0, 20.0, 1.0, 0.0)),
        Module::new(
            movement::click_tp::MODULE,
            "ClickTP",
            Category::Movement,
            "Teleports you to the block you click.",
        ),
        Module::new(
            movement::elytra_boost::MODULE,
            "ElytraBoost",
            Category::Movement,
            "Boosts you when using fireworks with an elytra.",
        )
        .with_setting("anti-consume", Setting::toggle(true))
        .with_setting("firework-duration", Setting::range(0.0, 10.0, 1.0, 0.0))
        .with_setting("play-sound", Setting::toggle(true)),
        Module::new(
            movement::elytra_fly::MODULE,
            "ElytraFly",
            Category::Movement,
            "Gives you more control over your elytra.",
        )
        .with_setting("mode", Setting::choice(&movement::elytra_fly::MODES, 0))
        .with_setting("auto-take-off", Setting::toggle(false))
        .with_setting("fall-multiplier", Setting::range(0.0, 10.0, 0.01, 0.01))
        .with_setting("horizontal-speed", Setting::range(0.0, 100.0, 0.1, 1.0))
        .with_setting("vertical-speed", Setting::range(0.0, 100.0, 0.1, 1.0))
        .with_setting("acceleration", Setting::toggle(false))
        .with_setting("acceleration-step", Setting::range(0.1, 5.0, 0.1, 1.0))
        .with_setting("acceleration-start", Setting::range(0.0, 10.0, 0.1, 0.0))
        .with_setting("stop-in-water", Setting::toggle(true))
        .with_setting("no-unloaded-chunks", Setting::toggle(true))
        .with_setting("auto-hover", Setting::toggle(false))
        .with_setting("no-crash", Setting::toggle(false))
        .with_setting("crash-look-ahead", Setting::range(1.0, 15.0, 1.0, 5.0))
        .with_setting("insta-drop", Setting::toggle(false))
        .with_setting("pitch40-lower-bounds", Setting::range(-128.0, 360.0, 1.0, 180.0))
        .with_setting("pitch40-upper-bounds", Setting::range(-128.0, 360.0, 1.0, 220.0))
        .with_setting("pitch40-rotate-speed-up", Setting::range(1.0, 20.0, 0.01, 5.45))
        .with_setting("pitch40-rotate-speed-down", Setting::range(0.5, 2.0, 0.01, 0.90))
        .with_setting("auto-jump", Setting::toggle(true))
        .with_setting(
            "yaw-lock",
            Setting::choice(&movement::elytra_fly::YAW_LOCK_MODES, 0),
        )
        .with_setting("yaw", Setting::range(0.0, 360.0, 1.0, 0.0))
        .with_setting("pitch-lock", Setting::toggle(true))
        .with_setting("pitch", Setting::range(0.0, 90.0, 1.0, 85.0))
        .with_setting("restart", Setting::toggle(true))
        .with_setting("restart-delay", Setting::range(0.0, 20.0, 1.0, 7.0))
        .with_setting("sprint-constantly", Setting::toggle(true))
        .with_setting("manual-takeoff", Setting::toggle(false))
        .with_setting("elytra-replace", Setting::toggle(false))
        .with_setting("replace-durability", Setting::range(1.0, 500.0, 1.0, 2.0))
        .with_setting(
            "chest-swap",
            Setting::choice(&movement::elytra_fly::CHEST_SWAPS, 1),
        )
        .with_setting("replenish-fireworks", Setting::toggle(false))
        .with_setting("replenish-slot", Setting::range(1.0, 9.0, 1.0, 9.0))
        .with_setting("auto-pilot", Setting::toggle(false))
        .with_setting("use-fireworks", Setting::toggle(false))
        .with_setting("firework-delay", Setting::range(1.0, 20.0, 0.1, 8.0))
        .with_setting("minimum-height", Setting::range(-128.0, 260.0, 1.0, 120.0)),
        Module::new(
            movement::entity_control::MODULE,
            "EntityControl",
            Category::Movement,
            "Lets you control entities without a saddle.",
        )
        .with_setting("spoof-saddle", Setting::toggle(false))
        .with_setting("max-jump", Setting::toggle(true))
        .with_setting("lock-yaw", Setting::toggle(true))
        .with_setting("cancel-server-packets", Setting::toggle(false))
        .with_setting("speed", Setting::toggle(false))
        .with_setting("horizontal-speed", Setting::range(0.0, 100.0, 0.1, 10.0))
        .with_setting("only-on-ground", Setting::toggle(false))
        .with_setting("in-water", Setting::toggle(true))
        .with_setting("fly", Setting::toggle(false))
        .with_setting("vertical-speed", Setting::range(0.0, 100.0, 0.1, 6.0))
        .with_setting("fall-speed", Setting::range(0.0, 100.0, 0.1, 0.0))
        .with_setting("anti-fly-kick", Setting::toggle(true))
        .with_setting("delay", Setting::range(0.0, 100.0, 1.0, 40.0)),
        Module::new(
            movement::fast_climb::MODULE,
            "FastClimb",
            Category::Movement,
            "Allows you to climb ladders faster.",
        )
        .with_setting("timer-mode", Setting::toggle(false))
        .with_setting("climb-speed", Setting::range(0.0, 5.0, 0.0001, 0.2872))
        .with_setting("timer", Setting::range(0.01, 10.0, 0.001, 1.436)),
        Module::new(
            movement::flight::MODULE,
            "Flight",
            Category::Movement,
            "Allows you to fly.",
        )
        .with_setting("mode", Setting::choice(&movement::flight::MODES, 0))
        .with_setting("speed", Setting::range(0.0, 10.0, 0.01, 0.1))
        .with_setting("vertical-speed-match", Setting::toggle(false))
        .with_setting("no-sneak", Setting::toggle(false))
        .with_setting(
            "anti-kick-mode",
            Setting::choice(&movement::flight::ANTI_KICK_MODES, 1),
        )
        .with_setting("anti-kick-delay", Setting::range(0.0, 100.0, 1.0, 20.0))
        .with_setting("anti-kick-off-time", Setting::range(0.0, 100.0, 1.0, 1.0)),
        Module::new(
            movement::gui_move::MODULE,
            "GUIMove",
            Category::Movement,
            "Lets you move while in a GUI.",
        )
        .with_setting(
            "guis",
            Setting::choice(&movement::gui_move::SCREENS, 1),
        )
        .with_setting("jump", Setting::toggle(true))
        .with_setting("sneak", Setting::toggle(true))
        .with_setting("sprint", Setting::toggle(true))
        .with_setting("arrows-rotate", Setting::toggle(true))
        .with_setting("rotate-speed", Setting::range(0.0, 20.0, 0.1, 4.0)),
        Module::new(
            movement::high_jump::MODULE,
            "HighJump",
            Category::Movement,
            "Allows you to jump higher.",
        )
        .with_setting("jump-multiplier", Setting::range(0.0, 100.0, 0.1, 1.0)),
        Module::new(
            movement::jesus::MODULE,
            "Jesus",
            Category::Movement,
            "Walk on water.",
        )
        .with_setting("powder-snow", Setting::toggle(true))
        .with_setting("ncp-bypass", Setting::toggle(false))
        .with_setting("slow-down", Setting::toggle(false))
        .with_setting("water-mode", Setting::choice(&movement::jesus::MODES, 0))
        .with_setting("water-dip-if-burning", Setting::toggle(true))
        .with_setting("water-dip-on-sneak", Setting::toggle(true))
        .with_setting("water-dip-on-fall", Setting::toggle(true))
        .with_setting("water-dip-fall-height", Setting::range(0.0, 50.0, 1.0, 4.0))
        .with_setting("lava-mode", Setting::choice(&movement::jesus::MODES, 0))
        .with_setting("lava-dip-if-resistant", Setting::toggle(true))
        .with_setting("lava-dip-on-sneak", Setting::toggle(true))
        .with_setting("lava-dip-on-fall", Setting::toggle(true))
        .with_setting("lava-dip-fall-height", Setting::range(0.0, 50.0, 1.0, 4.0)),
        Module::new(
            movement::long_jump::MODULE,
            "LongJump",
            Category::Movement,
            "Jumps further than normal.",
        )
        .with_setting("mode", Setting::choice(&movement::long_jump::MODES, 0))
        .with_setting("vanilla-boost-factor", Setting::range(0.0, 10.0, 0.001, 1.261))
        .with_setting("burst-initial-speed", Setting::range(0.0, 20.0, 0.1, 6.0))
        .with_setting("burst-boost-factor", Setting::range(0.0, 10.0, 0.001, 2.149))
        .with_setting("only-on-ground", Setting::toggle(true))
        .with_setting("on-jump", Setting::toggle(false))
        .with_setting("glide-multiplier", Setting::range(0.0, 10.0, 0.1, 1.0))
        .with_setting("timer", Setting::range(0.01, 10.0, 0.01, 1.0))
        .with_setting("auto-disable", Setting::toggle(true))
        .with_setting("disable-on-rubberband", Setting::toggle(true)),
        Module::new(
            movement::no_fall::MODULE,
            "NoFall",
            Category::Movement,
            "Prevents you from taking fall damage.",
        )
        .with_setting("mode", Setting::choice(&movement::no_fall::MODES, 0))
        .with_setting("reset-on-disable", Setting::toggle(true))
        .with_setting(
            "placed-item",
            Setting::choice(&movement::no_fall::PLACED_ITEMS, 0),
        )
        .with_setting(
            "air-place-mode",
            Setting::choice(&movement::no_fall::PLACE_MODES, 1),
        )
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("anchor", Setting::toggle(true))
        .with_setting("anti-bounce", Setting::toggle(true))
        .with_setting("pause-on-mace", Setting::toggle(true)),
        Module::new(
            movement::no_slow::MODULE,
            "NoSlow",
            Category::Movement,
            "Stops you from being slowed down.",
        )
        .with_setting("items", Setting::toggle(true))
        .with_setting("web", Setting::choice(&movement::no_slow::WEB_MODES, 0))
        .with_setting("web-timer", Setting::range(0.0, 20.0, 0.1, 10.0))
        .with_setting("honey-block", Setting::toggle(true))
        .with_setting("soul-sand", Setting::toggle(true))
        .with_setting("slime-block", Setting::toggle(true))
        .with_setting("berry-bush", Setting::toggle(true))
        .with_setting("air-strict", Setting::toggle(false))
        .with_setting("fluid-drag", Setting::toggle(false))
        .with_setting("sneaking", Setting::toggle(false))
        .with_setting("hunger", Setting::toggle(false))
        .with_setting("slowness", Setting::toggle(false)),
        Module::new(
            movement::parkour::MODULE,
            "Parkour",
            Category::Movement,
            "Automatically jumps when you are about to fall.",
        )
        .with_setting("edge-distance", Setting::range(0.0, 1.0, 0.001, 0.001)),
        Module::new(
            movement::reverse_step::MODULE,
            "ReverseStep",
            Category::Movement,
            "Lets you fall down blocks faster.",
        )
        .with_setting("fall-speed", Setting::range(0.0, 20.0, 0.1, 3.0))
        .with_setting("fall-distance", Setting::range(0.0, 20.0, 0.1, 3.0))
        .with_setting("vehicles", Setting::toggle(false)),
        Module::new(
            movement::safe_walk::MODULE,
            "SafeWalk",
            Category::Movement,
            "Prevents you from falling off blocks.",
        )
        .with_setting("minimum-fall-distance", Setting::range(0.0, 10.0, 1.0, 1.0))
        .with_setting("sneak", Setting::toggle(false))
        .with_setting("safe-sneak", Setting::toggle(true))
        .with_setting("sneak-on-sprint", Setting::toggle(true))
        .with_setting("edge-distance", Setting::range(0.0, 0.5, 0.01, 0.3))
        .with_setting("render", Setting::toggle(false))
        .with_setting("render-player-box", Setting::toggle(false)),
        Module::new(
            movement::scaffold::MODULE,
            "Scaffold",
            Category::Movement,
            "Automatically places blocks under you.",
        )
        .with_setting("blocks", Setting::choice(&movement::scaffold::BLOCKS, 0))
        .with_setting(
            "blocks-filter",
            Setting::choice(&movement::scaffold::BLOCK_FILTERS, 0),
        )
        .with_setting("fast-tower", Setting::toggle(false))
        .with_setting("tower-speed", Setting::range(0.0, 1.0, 0.01, 0.5))
        .with_setting("while-moving", Setting::toggle(false))
        .with_setting("only-on-click", Setting::toggle(false))
        .with_setting("swing", Setting::toggle(false))
        .with_setting("auto-switch", Setting::toggle(true))
        .with_setting("rotate", Setting::toggle(true))
        .with_setting("air-place", Setting::toggle(false))
        .with_setting("ahead-distance", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("closest-block-range", Setting::range(0.0, 8.0, 0.1, 4.0))
        .with_setting("radius", Setting::range(0.0, 6.0, 0.1, 0.0))
        .with_setting("blocks-per-tick", Setting::range(1.0, 10.0, 1.0, 3.0))
        .with_setting("render", Setting::toggle(true))
        .with_setting(
            "shape-mode",
            Setting::choice(&render::shape::SHAPE_MODES, 2),
        )
        .with_setting("side-color", Setting::color(0xC589E8))
        .with_setting("line-color", Setting::color(0xC589E8)),
        Module::new(
            movement::slippy::MODULE,
            "Slippy",
            Category::Movement,
            "Changes the base friction level of blocks.",
        )
        .with_setting("friction", Setting::range(0.01, 1.10, 0.01, 1.0))
        .with_setting(
            "list-mode",
            Setting::choice(&movement::slippy::LIST_MODES, 0),
        ),
        Module::new(
            movement::sneak::MODULE,
            "Sneak",
            Category::Movement,
            "Sneaks for you.",
        )
        .with_setting("mode", Setting::choice(&movement::sneak::MODES, 1)),
        Module::new(
            movement::speed::MODULE,
            "Speed",
            Category::Movement,
            "Modifies your movement speed when moving on the ground.",
        )
        .with_setting("mode", Setting::choice(&movement::speed::MODES, 1))
        .with_setting("vanilla-speed", Setting::range(0.0, 20.0, 0.1, 5.6))
        .with_setting("strafe-speed", Setting::range(0.0, 3.0, 0.01, 1.6))
        .with_setting("speed-limit", Setting::toggle(false))
        .with_setting("timer", Setting::range(0.01, 10.0, 0.01, 1.0))
        .with_setting("in-liquids", Setting::toggle(false))
        .with_setting("when-sneaking", Setting::toggle(false))
        .with_setting("only-on-ground", Setting::toggle(false)),
        Module::new(
            movement::spider::MODULE,
            "Spider",
            Category::Movement,
            "Allows you to climb walls like a spider.",
        )
        .with_setting("climb-speed", Setting::range(0.0, 5.0, 0.01, 0.2)),
        Module::new(
            movement::sprint::MODULE,
            "Sprint",
            Category::Movement,
            "Automatically sprints.",
        )
        .with_setting("sprint-mode", Setting::choice(&movement::sprint::MODES, 0))
        .with_setting("keep-sprint", Setting::toggle(false))
        .with_setting("unsprint-on-hit", Setting::toggle(false))
        .with_setting("unsprint-in-water", Setting::toggle(true))
        .with_setting("sprint-while-stationary", Setting::toggle(false)),
        Module::new(
            movement::step::MODULE,
            "Step",
            Category::Movement,
            "Allows you to walk up full blocks instantly.",
        )
        .with_setting("height", Setting::range(0.0, 10.0, 0.01, 1.25))
        .with_setting("active-when", Setting::choice(&movement::step::ACTIVE_WHEN, 0))
        .with_setting("safe-step", Setting::toggle(false))
        .with_setting("step-health", Setting::range(1.0, 36.0, 1.0, 5.0)),
        Module::new(
            movement::trident_boost::MODULE,
            "TridentBoost",
            Category::Movement,
            "Boosts you when using riptide with a trident.",
        )
        .with_setting("boost", Setting::range(0.1, 100.0, 0.1, 2.0))
        .with_setting("out-of-water", Setting::toggle(true)),
        Module::new(
            movement::velocity::MODULE,
            "Velocity",
            Category::Movement,
            "Prevents you from being moved by external forces.",
        )
        .with_setting("knockback", Setting::toggle(true))
        .with_setting("knockback-horizontal", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("knockback-vertical", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("explosions", Setting::toggle(true))
        .with_setting("explosions-horizontal", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("explosions-vertical", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("liquids", Setting::toggle(true))
        .with_setting("liquids-horizontal", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("liquids-vertical", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("entity-push", Setting::toggle(true))
        .with_setting("entity-push-amount", Setting::range(0.0, 1.0, 0.01, 0.0))
        .with_setting("blocks", Setting::toggle(true))
        .with_setting("sinking", Setting::toggle(false))
        .with_setting("fishing", Setting::toggle(false)),
    ];
    modules.push(no_render_module());
    modules
}

fn no_render_module() -> Module {
    let mut module = Module::new(
        render::no_render::MODULE,
        "NoRender",
        Category::Render,
        "Disables certain game rendering.",
    );
    for key in render::no_render::TOGGLES {
        module = module.with_setting(key, Setting::toggle(false));
    }
    module.with_setting(
        "banners",
        Setting::choice(&render::no_render::BANNER_MODES, 0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_register_and_start_disabled() {
        let registry = registry();
        assert_eq!(registry.len(), 101);
        assert!(!registry.is_any_enabled());
        assert!(registry.get("coordinates").is_some_and(Module::is_hud));
        assert!(registry.get("active_modules").is_some_and(Module::is_hud));
        assert!(registry.get("zoom").is_some_and(|m| !m.is_hud()));
        for id in [
            "auto_totem",
            "auto_weapon",
            "auto_log",
            "bow_spam",
            "auto_exp",
            "anti_anvil",
            "anti_anchor",
            "self_anvil",
            "hitboxes",
            "anchor_aura",
            "bed_aura",
            "anti_bed",
            "arrow_dodge",
            "attribute_swap",
            "auto_anvil",
            "auto_armor",
            "offhand",
            "quiver",
            "auto_city",
            "auto_trap",
            "self_trap",
            "surround",
            "burrow",
            "hole_filler",
            "auto_web",
            "self_web",
            "crystal_aura",
            "bow_aimbot",
            "criticals",
            "kill_aura",
        ] {
            assert!(
                registry
                    .get(id)
                    .is_some_and(|m| m.category() == Category::Combat && !m.is_hud()),
                "{id}"
            );
        }
        for id in [
            "better_tab",
            "better_tooltips",
            "block_esp",
            "block_selection",
            "blur",
            "boss_stack",
            "breadcrumbs",
            "break_indicators",
            "camera_tweaks",
            "chams",
            "city_esp",
            "entity_owner",
            "esp",
            "free_look",
            "freecam",
            "fullbright",
            "hand_view",
            "hole_esp",
            "item_highlight",
            "item_physics",
            "light_overlay",
            "logout_spots",
            "marker",
            "nametags",
            "no_render",
            "pop_chams",
            "storage_esp",
            "time_changer",
            "tracers",
            "trail",
            "trajectories",
            "tunnel_esp",
            "void_esp",
            "wall_hack",
            "waypoints",
            "weather_changer",
            "xray",
        ] {
            assert!(
                registry
                    .get(id)
                    .is_some_and(|m| m.category() == Category::Render && !m.is_hud()),
                "{id}"
            );
        }
    }

    #[test]
    fn zoom_defaults_match_the_pure_settings() {
        let registry = registry();
        let settings = registry.settings("zoom").unwrap();
        assert_eq!(
            zoom::ZoomSettings::from_settings(settings),
            zoom::ZoomSettings::default()
        );
    }

    #[test]
    fn builtin_state_round_trips() {
        let mut registry = registry();
        registry.toggle("zoom").unwrap();
        registry.toggle("coordinates").unwrap();
        registry
            .settings_mut("coordinates")
            .unwrap()
            .set_choice("corner", 3);
        let text = registry.encode_state();

        let mut restored = registry::empty_like();
        assert!(restored.apply_state(&text) > 0);
        assert!(restored.is_enabled("zoom"));
        assert!(restored.is_enabled("coordinates"));
        assert_eq!(
            restored.settings("coordinates").unwrap().choice("corner"),
            Some(3)
        );
    }

    mod registry {
        use crate::modules;

        pub fn empty_like() -> modules::ModuleRegistry {
            let mut r = modules::ModuleRegistry::new();
            for module in modules::builtins() {
                r.register(module).unwrap();
            }
            r
        }
    }
}
