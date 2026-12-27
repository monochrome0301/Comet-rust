//! Render-category modules: HUD overlays, ESP helpers and visual tweaks.
//!
//! Some pure helpers are kept for tests and SDK features that are not yet
//! exposed by the hook surface.
#![allow(dead_code)]

pub mod better_tab;
pub mod better_tooltips;
pub mod block_esp;
pub mod block_selection;
pub mod blur;
pub mod boss_stack;
pub mod breadcrumbs;
pub mod break_indicators;
pub mod camera_tweaks;
pub mod chams;
pub mod city_esp;
pub mod entity_owner;
pub mod esp;
pub mod free_look;
pub mod freecam;
pub mod fullbright;
pub mod hand_view;
pub mod hole_esp;
pub mod hud;
pub mod item_highlight;
pub mod item_physics;
pub mod light_overlay;
pub mod logout_spots;
pub mod marker;
pub mod nametags;
pub mod no_render;
pub mod pop_chams;
pub mod shape;
pub mod storage_esp;
pub mod time_changer;
pub mod tracers;
pub mod trail;
pub mod trajectories;
pub mod tunnel_esp;
pub mod void_esp;
pub mod wall_hack;
pub mod waypoints;
pub mod weather_changer;
pub mod xray;
pub mod zoom;

/// Stateful render modules keep their per-world state here.
#[derive(Default)]
pub struct RenderState {
    pub breadcrumbs: breadcrumbs::BreadcrumbsState,
    pub logout_spots: logout_spots::LogoutSpotsState,
    pub pop_chams: pop_chams::PopChamsState,
    pub marker: marker::MarkerState,
    /// Active break progress: `(pos, stage, ticks left without an update)`.
    pub breaks: Vec<([i32; 3], i32, u8)>,
}
