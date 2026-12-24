//! The native mod: the launcher compiles this crate against the pinned game and calls `hooks()`.
//! Each method of `Hooks` is one moment in the game; implement the ones the mod needs. Pure logic
//! lives under `core/` and `modules/` and is tested with `cargo test`.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{
    ClientHost, ClientLevelLoadEvent, ClientTickPostEvent, Command, CommandEvent, ConfigPath, Flow,
    Hooks, InputKeyEvent, KeyAction, KeyConflictContext, KeyRegistration, MouseScrollingEvent,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderGuiPostEvent,
    RenderGuiPreEvent, RenderHandEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, Text, ZoomEvent,
};

use crate::core::commands;
use crate::core::registry::ModuleRegistry;
use crate::modules::render::{hud, zoom};

/// The mod's id: its folder, its key lines and the id the launcher knows it by.
pub const ID: &str = "comet_rs";
/// The config file holding module toggles and settings, under `config/comet_rs/`.
const STATE_FILE: &str = "state.txt";

struct State {
    registry: ModuleRegistry,
    zoom: zoom::ZoomState,
    menu: ui::Menu,
    loaded: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            registry: modules::registry(),
            zoom: zoom::ZoomState::default(),
            menu: ui::Menu::default(),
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
        Self::load_if_needed(host, &mut state);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !host.on(ID) {
            self.lock().zoom.clear();
            return;
        }
        if self.close_menu.swap(false, Ordering::Relaxed) {
            host.mod_screen_close(ID);
        }
        let down = host.is_down(ID, zoom::KEY);
        let playing = host.playing();
        let mut state = self.lock();
        Self::apply_zoom_key(&mut state, down, playing);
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
