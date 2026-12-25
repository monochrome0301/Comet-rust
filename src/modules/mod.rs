//! Built-in modules and their pure logic.
pub mod combat;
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
use crate::modules::render::hud;
use crate::modules::render::zoom;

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
    vec![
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
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_register_and_start_disabled() {
        let registry = registry();
        assert_eq!(registry.len(), 33);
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
