# PORTING_PLAN — meteor-client → mod nativo `.hmod` cliente para Horizon 26.4.1

Fase 1 (auditoría de solo lectura). **No se ha creado código, manifiesto ni Cargo.toml aún.**
Este documento es la puerta de aprobación para pasar a Fase 2/3.

Fecha de auditoría: 2026-12-24
Workspace: `C:\Users\cristobal ovalle\Comet-rust`

---

## 0. Fuentes auditadas y pin de versión

| Fuente | Commit / dato | Uso en la auditoría |
| --- | --- | --- |
| `refs/horizon` (`horizon-rust/horizon`) | HEAD `b176b843f105348007fa183cc88842165b5b6479` (docs/README declaran MC 26.4.1) | Catálogo real de hooks (`crates/horizon-mod-vocab/src/hooks/`), traits de host (`.../host/`), docs de modding |
| SDK publicado 26.4.1 | release `sdk-ee172b7b26ebc080a62d0914363e5e3c4de68c84` → `sdk.json`: game `26.4.1`, rust `1.99.1`, mixins `4b21053b491513f3991272cca1898e39889de06c`, fecha 2026-12-24 | Valores para `[native]` |
| `refs/horizon-mods` | HEAD `574b37e7…`; `native/zoom` sigue pinneado a 26.3/wasm | Patrón de referencia de HUD/config/zoom (no copiar su pin) |
| `refs/horizon-mod-template` | manifiesto `side = "server"`, pin 26.3 | Patrón de `horizon-mod.toml` y `Cargo.toml` |
| `refs/meteor-client` | HEAD `4de8146f…`, `gradle/libs.versions.toml`: `minecraft = 26.4.1`, JDK 25, Fabric API `0.170.0+26.4.1`, Orbit `0.2.4`, Starscript `0.2.5`, Baritone `26.3-SNAPSHOT`, Sodium/Lithium/Iris/ModMenu | Arquitectura y módulos a portar |

Nota: el repo `refs/horizon` HEAD puede ir por delante del SDK publicado; el pin de trabajo debe ser el del SDK (abajo). Verificar en Hito 1 con `cargo horizon-mod check` que cada hook usado existe en `ee172b7b…`.

### Pin propuesto para `[native]`

```toml
[native]
game = "26.4.1"
horizon = "ee172b7b26ebc080a62d0914363e5e3c4de68c84"
mixins = "4b21053b491513f3991272cca1898e39889de06c"
```

### Verificaciones de contrato ya confirmadas en la doc del repo

- `api = "0.2"`, `side = "client"`; `id` `[a-z0-9_]{1,64}`.
- `[native]` acepta exactamente `game`, `horizon`, `mixins`, `module` y opt-ins documentados (`world_control`, `level_reset`, `level_unload`, `http`, `udp_socket`, …). Campos desconocidos se rechazan.
- **`[[inject]]` fue eliminado del manifiesto (#19576) y su presencia se rechaza** (`[[inject]] was removed`). En 26.4.1 la única vía para tocar código del juego es la ruta nativa: `[[native.mixin]]`, `[[native.bridge]]`, `[[native.loop]]`, `[[native.module]]` (`[[native.state]]` prohibido).
- Los mods con `[[native.mixin]]` requieren `horizon-launcher native-build . --trust-native-code` (el `cargo horizon-mod build` simple es para mods API; produce el `.hmod` igualmente).
- `Cargo.toml`: `horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }`; nunca crates del motor; sin `rust-toolchain.toml`.
- Con `[[native.mixin]]` el `.hmod` se valida con `cargo horizon-mod check`; la compilación real del parche ocurre en el launcher.

---

## 1. Superficie cliente real de `horizon-mod-api` (evidencia)

Catálogo de hooks (`crates/horizon-mod-vocab/src/hooks/`): 938 declaraciones totales; **296 con `side = "client"`** y 404 contando `both`. `ClientHost` se compone de traits por área (`host/client_*.rs`, `players.rs`, `entities.rs`, `levels.rs`, `draw.rs`, `screens.rs`, `menus.rs` (`MenusClientHost`), `network.rs` (`NetworkClientHost`), `title_request.rs`, `config.rs`, `effects.rs`, `boss_bars.rs`, `toasts.rs`, `hud_layers.rs`, `audio.rs`, etc.).

Capacidades cliente más relevantes para Meteor (nombres exactos auditados):

- **Ciclo de vida/tick**: `client_setup`, `client_resources_reloaded`, `client_tick_pre/post`, `client_stopping/stopped`, `client_player_logging_in/out`, `client_player_clone`, `client_disconnecting`, `client_level_load/unload`, `client_connection_init`, `game_shutting_down`, `client_pause_change`.
- **Input**: `input_key`, `key_mapping_pre`, `mouse_button_pre/post`, `mouse_scrolling`, `mouse_grab_pre`, `client_click_input` (reemplaza `ClickInput`), `client_pick`, `client_attack_target` (reemplaza/cancela targets de ataque), `client_targeting`, `client_mining_predict`, `client_break_progress`; host: `mod_key`, `is_down`, `key_mapping_matches`, `mapping`, `set_mapping_down`, `click_mapping`, `playing`, `mouse_grabbed`, `cursor`, `modifiers`, `all_keybinds`/`set_keybind`.
- **Jugador/acción (cliente)**: `select_hotbar_slot`, `swap_inventory_slots`, `swap_chest_armor`, `send_use_item_on(pos, face, offhand)`, `send_spectator_teleport`, `set_local_player_position/velocity/on_ground`, `move_local_player_by`, `push_player`, `start_local_player_gliding`, `set_local_rotation`, `set_local_head_yaw`, `set_local_body_yaw`, `local_rotation`, `local_inventory`, `local_equipment`, `local_selected_slot`, `set_collision_exclusions`, `set_targeting(ClientTargeting)` (rango/oclusión de objetivo del cliente; el servidor revalida), `send_packet(ServerboundPlayPacket)` (cualquier paquete play vanilla con cuerpo wire manual), `send_chat`, `chat_line`/`chat_line_tagged`, `disconnect`, `open_udp_socket`, `request_title` (incluye `Connect` solo con `[native] world_control`).
- **Menús**: `MenusClientHost::{local_player, screen_menu}` + `MenusClientBackendMut::{menu_click, menu_click_button, menu_close, menu_quick_move_landing, menu_cancel_quick_craft, menu_destroy_carried}` + `MenusBackend` (lectura de slots/carried); hooks `container_click_sent`, `container_mouse_input_pre`, `menu_slot_pickup`, `menu_slot_rules`, `client_menu_contents_synced`.
- **Red**: `client_packet` (solo id + custom payload), `client_packet_body` (bytes re-encodificados, solo lectura), `client_packet_send` (`Flow::Cancel`), `client_packet_send_body` (solo lectura). Fase de configuración/keep-alives no se oyen.
- **Render/HUD**: `render_frame_pre/post`, `render_frame` (cancel → frame solo GUI), `gui_render_post`, `render_gui_pre/post`, `register_gui_layers`, `gui_layer_pre/draw/post`, `register_hud_elements`, `hud_status_layout`, `submit_custom_geometry`, `render_level_stage`, `world_drawn`, `world_view_drawn`, `debug_renderer_draw`, `register_debug_renderers`, `entity_outline`, `block_highlight`, `block_render_visibility`, `render_living_pre/post`, `render_player_pre/post`, `render_non_living_pre/post`, `render_hand`, `hand_drawn`, `get_arm_pose`, `render_arm`, `arm_pose_transform`, `render_name_tag`/`_style`, `item_icon_draw`, `item_decorations`, `render_item_in_frame`, `slot_highlight_draw`, `tooltip*`, `item_tooltip`, `customize_chat_overlay`, `tab_list_players`, `tab_list_latency_draw`, `health_hud`, `customize_boss_event_progress`, `toast_add`, `screenshot`, `framerate_limit`, `register_render_pipelines`, `shader_params`; host `DrawContext` (2D/3D), `draw.rs` (quad/text/scissor/translate/rotate/model part), `level_*` lecturas, `block_entities`, `client_render` (texturas dinámicas, `mod_image`, sprites, modelos), `screens.rs` (`mod_screen_open`, `mod_screen_close`, `mod_screen_grab_pointer`, `mod_screen_mouse_motion`, `mod_screen`, `open_mod_settings`, `open_inventory`, `close_screen`, `sign_editor`, `editor_overlay`, `request_screenshot`).
- **Cámara/entorno**: `camera_pose`, `camera_distance`, `camera_type`, `camera_roll`, `camera_shake`, `camera_submersion`, `camera_detached`, `compute_fov`, `compute_fov_modifier`, `compute_hand_fov`, `zoom`, `sky_environment`, `compute_fog_color`, `render_fog`, `render_weather`, `tick_weather_effects`, `celestial_sky`, `world_clouds`, `build_stars`, `render_stars`, `night_vision_scale`, `is_paused`, host `fullbright`/`set_fullbright`, `set_hud_mode`, `set_camera_entity`.
- **Pantallas/comandos**: `register_client_commands` + `command`, `screen_init_pre/post`, `screen_render_post`, `screen_draw`, `screen_click`, `screen_key_pressed_pre`, `screen_mouse_*_pre`, `screen_char_typed_pre`, `screen_action_pre`, `screen_opening`, `screen_closing`, `screen_transparent_background`, `screen_render_stages`, `panel_event`.
- **Datos/config**: `config_files()` (`config/<mod_id>/…`) y `data_files()` (`horizon-mod-data/<mod_id>/…`), `on(mod_id)`, settings declaradas (`setting_bool/choice/f64/color`, `mod_configs`), `setting_changed`.
- **Solo servidor (NO disponibles en `side = "client"`)**: `serverbound_packet*`, `server_packet`, `player_move`, `player_input`, `player_move_packet`, `player_tick*`, `attack_entity`, `container_click`, `interaction_key_mapping_triggered`, `NetworkServerHost`, `MenusServerHost` (la parte cliente es `MenusClientHost`/`*ClientBackend*`).

---

## 2. Tabla de equivalencias — Subsistemas núcleo de Meteor

Leyenda de viabilidad:
- **Alta** = se cubre con hooks `horizon-mod-api`/`ClientHost` tal cual.
- **Media** = cubrible con hooks + trabajo propio (simulación de input, parseo/encodificación wire manual, UI propia) o verificación en runtime.
- **Baja** = requiere `[[native.mixin]]` acotado (no existe `[[inject]]` en 0.2) o funcionalidad externa.
- **Pausa** = sin API cliente razonable; requiere issue `mod API:` o queda fuera.

| Subsistema en Meteor | Hook real en `horizon-mod-api` / `ClientHost` | ¿Requiere `[[inject]]` / `[[native.mixin]]`? | Viabilidad |
| --- | --- | --- | --- |
| `MeteorClient` (init, ticks, shutdown, reload) | `client_setup`, `client_resources_reloaded`, `client_tick_pre/post`, `client_stopping/stopped`, `game_shutting_down`; `on(mod_id)` | No | Alta |
| Bus de eventos `Orbit` (`EventBus`, ~50 eventos en `events/`) | Dispatcher propio en Rust; los hooks del motor son adaptadores. Eventos sin hook equivalente (p. ej. tick de jugador, packets con campos, movimiento por tick) quedan fuera o requieren mixin | Parcial (solo para eventos sin hook) | Media |
| `systems/modules` (`Module`, `Modules`, `Categories`, 170 módulos, 6 categorías) | `ModuleRegistry` propio; registro estático de módulos; `client_tick_pre/post` como tick; toggles por comandos/`input_key`/`key_mapping_pre`; `setting_changed` | No | Alta |
| `settings/` (37 tipos: bool, int, double, color, listas de blocks/items/entities/potions/sounds, keybind, vector, file, enum…) | Settings declaradas en `config.rs` (`setting_bool/choice/f64/color`, `mod_configs`) + validación/serialización propia con serde en `config_files()`; `setting_changed` para reactividad. Listas: ids validados contra registros del host (`items.rs`, `block_states.rs`, `tags.rs`) | No | Alta (los tipos enumerados son trabajo propio de validación/UI) |
| `systems/config` (`Config`: visual, módulos, chat, rotaciones, misc) | `config_files()` + `setting_changed` + hooks de UI/render/chat | No | Alta |
| `systems/profiles` (perfiles de config) | `data_files()` + `config_files()` (serde TOML/JSON), comandos propios | No | Alta |
| `systems/hud` (31 archivos: `Hud`, `HudElement`, `HudBox`, anchors, 30+ elementos, editor, presets) | `register_hud_elements` (`HudElement` + `GuiLayerPlacement`), `gui_layer_pre/draw/post`, `hud_status_layout`, `DrawContext`, `hud_layer_bounds`; editor como pantalla propia (`mod_screen_open` + `screen_*`) | No | Alta (editor HUD es UI propia sobre `DrawContext`) |
| `gui` (ClickGUI, temas, widgets, tabs, screens, `WidgetScreen`) | `mod_screen_open`/`mod_screen_close`/`mod_screen_grab_pointer`, `screen_render_post`, hooks de input de pantalla, `DrawContext` (2D), `panel_event`; sin widgets nativos de Meteor → toolkit propio | No | Alta/Media (reimplementación de widgets) |
| `commands` (`Commands` + ~35 comandos + 16 argument types) | `register_client_commands` (`Command` por uso) + `command`; para ejecutar comandos de servidor `send_chat("/…")` | No | Alta (los argument types ricos se reconstruyen con validación propia) |
| `systems/waypoints` | `data_files()`, comandos, `render_level_stage`/`submit_custom_geometry` + `project` | No | Alta |
| `systems/friends` | `data_files()`, comandos, `player_name_format`/`render_name_tag` | No | Alta |
| `systems/macros` | `data_files()`, `input_key`/`key_mapping_pre`/`mouse_button_pre/post` | No | Alta |
| `systems/accounts` (12 archivos: login/sesión) | Sin API de cuentas/sesión en el host cliente | No (no hay hook que lo cubra) | Pausa (issue `mod API:` o no portar) |
| `systems/proxies` (3 archivos) | Sin API de proxy/socket de conexión | No | Pausa |
| `pathing` (integración Baritone) | Sin API de pathfinding; base propia de A* sobre lecturas `levels.rs` + `set_local_player_position`/`movement_input`/`move_local_player_by` | No (lógica propia), no puede leer chunks no cargados | Media/Baja (reemplazo propio, alcance limitado) |
| `renderer` (fuentes, shaders, pipelines, color, texturas) | `DrawContext` texto/quad, `text_*` (medidas), `register_render_pipelines`, `shader_params`, `register_color_resolvers`, `create_dynamic_texture`, `mod_image`, `sprite_*`, `prepare_world_text` | No | Alta/Media (fuente bitmap/runtime propia; sin CustomFont TTF nativo) |
| `mixin` (202 mixins cliente) | Ruta nativa: `[[native.mixin]]` (kinds `HEAD/RETURN/OVERWRITE/BEFORE_CALL/AFTER_CALL/AFTER_ASSIGN/MODIFY_*/WRAP_OPERATION`), `[[native.bridge]]`, `[[native.loop]]`, `[[native.module]]` | Sí, solo donde el mapeo de abajo lo exija | Baja (por diseño; inventario en §4) |
| `mixininterface` (accesos tipo `IEntity`, `ICamera`) | Se sustituye por `ClientHost`/handles (`EntityRef`, `PlayerRef`, `LevelRef`) | No | Alta (rediseño idiomático) |
| `addons` (`MeteorAddon`, `AddonManager`) | No aplica: cada `.hmod` es un mod; usar AUC propia o releases separados | No | N/A |
| `modintegration` (Baritone, Sodium, Lithium, Iris, ModMenu) | `open_mod_settings`, `shader_pack_active`, `register_render_pipelines`; Baritone/ModMenu sin equivalente | No | Pausa (integraciones externas) |
| Keybinds (`utils/misc/Keybind`, `KeybindSetting`) | `mod_key`, `key_mapping_matches`, `mapping`, `set_mapping_down`, `click_mapping`, `all_keybinds`/`set_keybind`, `input_key`, `key_mapping_pre` | No | Alta |
| Chat/notificaciones (`ChatUtils`, `Notifier`) | `chat_line`/`chat_line_tagged`, `add_toast` + `toast_add`, `play_local_sound`, `open_chat` | No | Alta |

---

## 3. Tabla de equivalencias — 170 módulos por categoría

Notas comunes:
- «hooks de interacción» = `send_use_item_on`, `right_click_block`/`use_item_on_block`/`use_item` (`both`), `swap_inventory_slots`, `select_hotbar_slot`, `menu_click`, `set_local_rotation`, `client_tick_pre`.
- «lecturas de mundo» = `levels.rs` (`level_block*`, `level_all_entities`, `level_entities_in*`, `chunk*`), `entities.rs`, `players.rs`.
- «geometría custom» = `render_level_stage` / `submit_custom_geometry` + `WorldDrawContext` + `project`.
- Todo lo marcado «Mixin» significa `[[native.mixin]]` (NO `[[inject]]`, eliminado en 0.2).

### 3.1 combat (30)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| AnchorAura, BedAura | hooks de interacción + lecturas de mundo + `client_attack_target` (romper ancla/cama) | No | Media (secuencia uso/ataque y timing) |
| AntiAnchor, AntiAnvil, AntiBed | `right_click_block`/`use_item_on_block` (cancelar), `client_tick_pre`, lectura de bloques/entidades | No | Media (verificar reglas exactas de cada uno contra el original) |
| ArrowDodge | `client_tick_pre`, `movement_input`, `push_player`/`set_local_player_velocity`, lecturas de proyectiles | No | Alta/Media |
| AttributeSwap | `swap_inventory_slots`, `menu_click`, `local_inventory` | No | Alta |
| AutoAnvil, SelfAnvil | hooks de interacción + `menu_click` (yunque) + lecturas de mundo | No | Media |
| AutoArmor, AutoTotem, AutoWeapon, Offhand, Quiver, AutoReplenish, AutoMend | `local_inventory`, `swap_inventory_slots`, `swap_chest_armor`, `menu_click`, `select_hotbar_slot` | No | Alta |
| AutoCity | `client_mining_predict`, `client_click_input`, `client_break_progress`, `set_local_rotation`, lecturas de mundo | No | Media |
| AutoEXP, EXPThrower | `swap_inventory_slots`/`select_hotbar_slot`, `use_item`/`right_click_block`, `client_click_input` | No | Media/Alta |
| AutoLog | `client_chat_received`/`client_tick_pre`, `disconnect`, `chat_line` | No | Alta |
| AutoTrap, SelfTrap, AutoWeb, SelfWeb, Surround, Burrow, HoleFiller | hooks de interacción + lecturas de mundo + `select_hotbar_slot`/`swap_inventory_slots` | No | Media (encodificación de colocación y secuencias) |
| BowAimbot | lecturas `entities.rs`/`projectiles.rs`, `set_local_rotation`, `player_turn` | No | Alta/Media |
| BowSpam | `use_item` (both, replace), `use_duration`, `use_animation`, `client_click_input` | No | Media |
| Criticals | marcar onGround en paquetes de movimiento: `set_local_player_on_ground` (workaround) o mixin en envío de `PlayerMove` | Probable | Baja/Media |
| CrystalAura | `client_attack_target`, hooks de interacción, `set_local_rotation`, lecturas de entidades/bloques | No | Media |
| Hitboxes | `entity_size [both/collect:size]` (dudoso para entidades ya creadas); si no aplica: mixin en `Entity.getBoundingBox`/dimensions | Probable | Baja |
| KillAura | `client_attack_target` (reemplazar/cancelar targets), `set_local_rotation`, `player_turn`, `client_tick_pre`, `client_click_input` | No | Alta |
| Reach | `set_targeting(ClientTargeting)` (rango/oclusión del cliente; el servidor revalida) + `view_hit` | No (workaround; opcional mixin para alcance visual) | Media |

### 3.2 player (31)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| AirPlace | `send_use_item_on(pos, face, offhand)` (posición arbitraria) + `view_hit` | No | Alta |
| AntiAFK | `movement_input`, `click_mapping`/`set_mapping_down`, `player_turn`/`camera_pose`, `client_tick_pre` | No | Alta |
| AntiHunger | cancelar/alterar paquetes de movimiento: `client_packet_send` (cancelar) + `send_packet` (reenvío manual) o mixin | Workaround o Mixin | Baja/Media |
| AutoClicker | `client_click_input` (replace `ClickInput`), `mouse_button_pre/post` | No | Alta |
| AutoEat, AutoGap | `local_inventory`/`local_held_stack`, `select_hotbar_slot`, `use_item`/`client_click_input`, `swap_inventory_slots` | No | Alta/Media |
| AutoFish | `local_held_stack`, `client_tick_pre`, `right_click_empty`/`click_mapping`/`set_mapping_down`, `local_item_use` | No | Media |
| AutoRespawn | `client_packet_send` (cancelar) + `send_packet(ClientCommand)` (cuerpo wire manual) o hooks `screen_*` de la pantalla de muerte | No (workaround) | Media |
| AutoTool | `client_mining_predict`, `local_inventory`, `swap_inventory_slots`/`select_hotbar_slot`, lecturas de bloques | No | Alta |
| BreakDelay | `client_mining_predict`, `client_click_input`, `client_packet_send` (cancelar `StartDestroyBlock`), `send_packet` | Workaround | Media |
| ChestSwap | `swap_chest_armor`, `local_chest_armor`/`local_inventory` | No | Alta |
| FakePlayer | `player_spawn_client_entity` (`entities.rs`), `client_tick_pre` | No (verificar en Hito 4) | Media |
| FastUse | `use_duration [both]`, `living_entity_use_item_tick/tick*`, `client_click_input` | No | Alta/Media |
| GhostHand | `send_use_item_on`, `screen_menu`/`local_player().container_menu` | No | Media |
| InstantRebreak | `client_mining_predict`, `send_packet` (`PlayerAction` manual), `client_player_destroyed_block` | Workaround | Media |
| LiquidInteract | `right_click_block`/`use_item_on_block` (both), `send_use_item_on` | No | Media |
| MiddleClickExtra | `client_pick` (redirige block/entity/stack), `click_mapping`, `right_click_block` | No | Alta/Media |
| Multitask | `client_click_input`, `use_item`, `right_click_block` | No | Media |
| NameProtect | `render_name_tag`, `player_name_format`, `render_living_pre/post`, hooks de chat/tab | No | Media (chat/scoreboard parcial) |
| NoInteract | `container_mouse_input_pre` (cancelar), `screen_mouse_*_pre`, `right_click_block`/`use_item_on_block` | No | Alta |
| NoMiningTrace | visual del crack de minado: `client_break_progress` (evento) no cancela el render; mixin o `render_level_stage` propio | Mixin | Baja |
| NoRotate | `client_packet_body` (parsear `PlayerPosition`/`EntityLook` del body), `set_local_rotation`, `local_rotation`, `player_turn` | No (workaround de parseo) | Media |
| NoStatusEffects | efectos del jugador son solo lectura (`client_living_snapshot`, `effects.rs`); ocultar HUD con `hud_status_layout` no elimina el efecto | Mixin | Baja |
| Portals | hooks `screen_*`/`render_*` + `client_tick_pre` (verificar comportamiento exacto del módulo) | A confirmar | Media |
| PotionSaver | requiere preservar/alterar efectos → mixin en `LivingEntity`/efectos | Mixin | Baja |
| Reach | ver combat/Reach (`set_targeting` + `view_hit`) | No/opcional | Media |
| Rotation | `player_turn` (cancelar), `calculate_player_turn`, `set_local_rotation`, `local_rotation`, `camera_pose` | No | Alta |
| SpeedMine | `client_mining_predict`, `client_break_progress`, `send_packet`/`client_packet_send`, `should_cause_block_break_reset` | Workaround | Media |

### 3.3 movement (31)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| AirJump, HighJump, LongJump, ReverseStep, Spider, FastClimb | `movement_input`, `set_local_player_velocity`, `set_local_player_on_ground`, `client_tick_pre` | No | Media (física cliente; servidor puede corregir) |
| Anchor | `set_local_player_velocity` / mixin de movimiento | No/Mixin | Media |
| AntiVoid | `set_local_player_velocity`, `move_local_player_by`, `client_tick_pre` | No | Media |
| AutoJump, AutoWalk, Parkour, Sneak, Sprint | `movement_input` (forward/jump/sneak/sprint), `set_mapping_down` | No | Alta |
| AutoWasp | `set_local_player_position` (≤128 bloques, chunk cargado), `client_tick_pre` | No (limitado) | Media |
| Blink | `client_packet_send` (retener paquetes) pero no hay forma de reenviar la cola retenida salvo reconstruir con `send_packet`; probable mixin sobre envío de movimiento | Probable | Baja |
| ClickTP | `set_local_player_position` (≤128 bloques y chunk cargado) o `send_packet(PlayerPosition)` manual | No (workaround) | Media |
| ElytraBoost, ElytraFly | `start_local_player_gliding`, `set_local_player_velocity`, `use_item`/`client_click_input`, `set_local_rotation` | No | Media |
| EntityControl | control de entidad montada: `set_local_player_velocity` no gobierna la entidad; probable mixin en `travel` de montura | Mixin | Baja |
| Flight | `set_local_player_velocity`/`move_local_player_by` + `movement_input` + `set_local_player_on_ground`; desync de `abilities` no expuesto | No (workaround) / Mixin si se busca vanilla-like | Media |
| GUIMove | hooks `screen_key_pressed_pre`/`screen_*` + `set_mapping_down`/`movement_input` (verificar si el motor procesa input con pantalla abierta) | No/verificar | Media |
| Jesus | `set_local_player_velocity`, `set_local_player_on_ground`, lecturas de bloques/fluidos | No | Media |
| NoFall | `set_local_player_on_ground(true)` por tick (workaround) o mixin sobre `PlayerMove` | Workaround o Mixin | Media/Baja |
| NoSlow | `set_local_player_velocity`/`movement_input` o mixin `getUseItemSlowdown` | Workaround/Mixin | Media |
| SafeWalk | `movement_input` (sneak), `player_stays_on_ground_surface [both]`, lecturas de bloques | No | Media |
| Scaffold | `send_use_item_on`, `set_local_rotation`, `select_hotbar_slot`/`swap_inventory_slots`, `movement_input`, lecturas de mundo | No | Media |
| Slippy | `friction [both]` (ajuste de fricción) o mixin si no cubre | No/Mixin | Media |
| Step | altura de paso no expuesta; `set_local_player_velocity` workaround o mixin `maxUpStep` | Probable Mixin | Baja/Media |
| TridentBoost | `use_item`, `client_click_input`, `set_local_player_velocity` | No | Media |
| Velocity | `client_packet_body` (parsear `SetEntityMotion`) + `set_local_player_velocity` | No (workaround) o Mixin | Media |
| Speed (`movement/speed/Speed`) | `set_local_player_velocity`, `movement_input`, `set_local_player_on_ground` | No (modos base); modos avanzados → Mixin | Media |

### 3.4 render (38)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| BetterTab | `tab_list_players`, `tab_list_latency_draw`, `tab_list_latency_width`, `tab_list_latency_*` | No | Alta |
| BetterTooltips | `item_tooltip`, `tooltip`, `tooltip_component*`, `render_tooltip_pre`, `screen_tooltip` | No | Alta |
| BlockSelection | `block_highlight` (cancelar) + geometría custom | No | Alta |
| Blur | `menu_background` (radio de blur), `screen_transparent_background`, `menu_blur_radius`, `apply_screen_blur` | No | Alta |
| BossStack | `customize_boss_event_progress`, `boss_bars`, `render_gui_pre/post`, `register_gui_layers` | No/Mixin (avanzado) | Media |
| Breadcrumbs, Trail | `client_tick_pre`, geometría custom, `data_files` | No | Alta |
| BreakIndicators | `client_break_progress`, `project`, geometría custom | No | Alta |
| CameraTweaks | `camera_pose`, `camera_distance`, `camera_type`, `camera_roll`, `camera_shake`, `camera_submersion`, `compute_fov` | No | Alta |
| Chams | `render_living_pre/post`, `render_player_pre/post`, `render_hand`, `register_entity_layers`, `entity_outline`, `render_level_stage` | No | Alta/Media |
| CityESP, HoleESP, TunnelESP, VoidESP, StorageESP, BlockESP (`render/blockesp`) | lecturas de mundo/blocks/block_entities + geometría custom + `project` | No | Alta |
| EntityOwner | lecturas de entidades/personas (UUID del dueño) + `render_name_tag`/geometría custom | No | Media |
| ESP | `level_all_entities`, `entity_outline`, geometría custom, `project` | No | Alta |
| Freecam | `camera_pose`, `camera_distance`, `camera_type`, `player_turn` (cancelar), `set_local_player_velocity`, `set_local_player_position` | No | Alta/Media |
| FreeLook | `player_turn` (cancelar) + `camera_pose` + `local_rotation` | No | Alta |
| Fullbright | `fullbright`/`set_fullbright`, `night_vision_scale` | No | Alta |
| HandView | `render_hand`, `get_arm_pose`, `render_arm`, `arm_pose_transform`, `hand_drawn` | No | Alta |
| ItemHighlight | `item_icon_draw`, `item_decorations`, `render_item_in_frame`, `slot_highlight_draw` | No | Alta |
| ItemPhysics | `render_non_living_pre/post`, `register_entity_renderers`, geometría custom; física de rotación visual propia | No/Mixin | Media/Baja |
| LightOverlay | lecturas de luz/bloques + geometría custom | No | Alta/Media |
| LogoutSpots | `client_player_logging_out`, lecturas de jugadores, geometría custom | No | Alta |
| Nametags | `render_name_tag`, `render_name_tag_style`, `render_living_pre/post`, `register_entity_layers` | No | Alta |
| NoRender | `render_weather`, `render_hand`, `render_tooltip_pre`, `entity_outline`, `render_living_pre`, `block_highlight`, `toast_add`, `client_particle_added`, `hurt_camera`, `camera_overlay_pre`, `should_display_fluid_overlay`, `screen_render_stages`, `sky_environment`, `render_fog`, `render_stars`, `world_clouds`, `tab_list_players` | Parcial (fuego/tótem/overlays específicos pueden faltar) | Alta/Media |
| PopChams | `render_living_post`, `client_living_hurt`, geometría custom (instantánea de pose al morir) | No | Media |
| TimeChanger | `sky_environment` (`day_time`) | No | Alta |
| Tracers | geometría custom (through walls), `project`, `level_all_entities` | No | Alta |
| Trajectories | `local_held_stack`, `local_item_use`, lecturas de mundo, geometría custom | No | Alta |
| WallHack | `block_render_visibility [client/collect:hidden]`, `register_entity_layers`/`render_living_*` | No | Alta/Media |
| WaypointsModule | geometría custom + `project`, `data_files`, comandos | No | Alta |
| WeatherChanger | `sky_environment` (`rain`/`thunder`), `render_weather` (cancelar), `tick_weather_effects` | No | Alta |
| Xray | `block_render_visibility` + `block_factors`/`light_emission`/`block_render_*` | No | Alta/Media |
| Zoom | `zoom` (oficial), `compute_fov`, `compute_fov_modifier`, `mouse_scrolling` | No | Alta |
| Marker (`render/marker`) | `render_level_stage`/geometría custom + `data_files` | No | Alta |

### 3.5 world (24)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| Ambience | `sky_environment`, `compute_fog_color`, `render_fog`, `celestial_sky`, `world_clouds`, `night_vision_scale`, `music` | Parcial (colores de agua/bioma por dimensión) | Media |
| AutoBreed, AutoMount, AutoShearer | `send_use_item_on`/`right_click_block`, lecturas de entidades, `swap_inventory_slots`/`select_hotbar_slot` | No | Media |
| AutoBrewer, AutoSmelter | `right_click_block`, `menu_click` (menús de yunque/alquimia/horno), swaps | No | Media |
| AutoNametag | `send_use_item_on`, `swap_inventory_slots`, `menu_click` (yunque) | No | Media |
| AutoSign | `sign_editor()` es solo lectura (`SignEditView { pos, front }`) y `editor_overlay()` es snapshot; no hay setter de líneas → mixin o issue | Mixin/issue | Baja (pausa hasta API) |
| BuildHeight | lecturas de mundo + `chat_line`/notificador | No | Alta |
| Collisions | `vanilla_block_shapes [both/collect]`, `block_factors [both]`, `set_collision_exclusions`, `player_stays_on_ground_surface` | No/Mixin | Media |
| EChestFarmer | `send_use_item_on`, `menu_click`, swaps, `client_tick_pre` | No | Media |
| EndermanLook | `set_local_rotation`, `player_turn`, lecturas de entidades | No | Alta |
| Excavator | `client_click_input`/`client_mining_predict`, `client_packet_send`+`send_packet`, `set_local_rotation`, lecturas | Workaround | Media |
| Flamethrower | `client_click_input`, `use_item`, `set_local_rotation`, `client_tick_pre` | No | Media |
| HighwayBuilder | `send_use_item_on`, `movement_input`/`set_local_rotation`, lecturas; sin Baritone → pathing propio | No (lógica propia) | Media/Baja |
| InfinityMiner | `client_mining_predict`, `send_packet`, swaps, `set_local_rotation` | Workaround | Media |
| LiquidFiller | `send_use_item_on`, swaps, lecturas | No | Media |
| NoGhostBlocks | `client_player_destroyed_block`, `send_packet(PlayerAction)` manual, lecturas de bloques | Workaround | Media |
| Nuker | `client_mining_predict`, `client_click_input`, `client_packet_send`/`send_packet`, lecturas | Workaround | Media |
| PacketMine | `send_packet(StartDestroyBlock/StopDestroyBlock)` manual, `client_packet_send`, `client_mining_predict` | Workaround | Media |
| SpawnProofer | `send_use_item_on`, swaps, lecturas de mundo | No | Media |
| StashFinder | lecturas de bloques/block_entities, `chat_line`/notificador, `data_files` | No | Alta |
| Timer | `tick_target_millis` (client) | No | Alta |
| VeinMiner | lecturas de bloques, `client_mining_predict`, `send_packet`, `set_local_rotation` | Workaround | Media |

### 3.6 misc (16)

| Módulo | Hook real / ClientHost | ¿Mixin? | Viabilidad |
| --- | --- | --- | --- |
| AntiPacketKick | No hay hook que suprima el cierre de conexión por paquete; `client_disconnecting` + `request_title(Connect)` (con `world_control`) es workaround imperfecto | Mixin/issue | Baja |
| AutoReconnect | `client_disconnecting`, `request_title(Connect)` (requiere `[native] world_control = true`), `screens.rs` | No (necesita permiso) | Media |
| BetterBeacons | `beacon_color_multiplier [both/collect:color]`, hooks `block_entity*`, `menu_screen`/`screen_*`, `beacon` host | No | Media/Alta |
| BetterChat | `client_chat_received`, `client_chat`, `client_chat_clear`, `customize_chat_overlay`, `chat_history_capacity`, `chat_suggestions`, `chat_suggestion_applied`, `render_gui_pre/post` | No | Alta |
| BookBot | `screen_menu`/`menu_click`, hooks de pantalla, `send_packet` | No/verificar | Media |
| DiscordPresence | Sin API de IPC local (solo `websocket_event`, `client_http_response` con opt-in `http`, `open_udp_socket`) | No aplica | Pausa (issue `mod API:` o no portar) |
| InventoryTweaks | `container_mouse_input_pre`, `menu_click`/`menu_slot_*`, `screen_mouse_*_pre`, `screen_render_post`, `item_tooltip` | No | Alta/Media |
| MessageAura | `send_chat`, `client_tick_pre`, `data_files` | No | Alta |
| Notebot | lecturas de block entities (note blocks), `send_use_item_on`, `play_local_sound`, `data_files` | No | Media |
| Notifier | `toast_add`, `add_toast`, `play_local_sound`, `chat_line`, `client_chat_received`, `register_gui_layers` | No | Alta |
| PacketCanceller | `client_packet_send` (`Flow::Cancel` por id de tipo), `client_packet` | No | Alta |
| PacketLogger | `client_packet`, `client_packet_body`, `client_packet_send`, `client_packet_send_body`, `data_files` | No | Alta |
| ServerSpoof | `send_packet` (cuerpos wire manuales, p. ej. `ClientInformation`) + `client_packet_send` (cancelar original); sin codec tipado | Workaround | Media |
| SoundBlocker | `level_sounds [both/cancel]`, `viewed_level_sound`, `play_break_sound`, `play_hit_sound`, `music`; `sound_play` solo aparece como notas sin declaración tipada en el catálogo cliente | Parcial/verificar | Media |
| Spam | `send_chat`, `client_tick_pre`, `data_files` | No | Alta |
| Swarm (`misc/swarm`) | Sin API para conexiones/cuentas paralelas | No aplica | Pausa |

Totales verificados por código: combat 30, player 31, movement 29 + `speed/Speed` + `elytrafly/ElytraFly` = 31, render 36 + `blockesp/BlockESP` + `marker/Marker` = 38, world 24, misc 15 + `swarm/Swarm` = 16 → **170 módulos**.

---

## 4. APIs que faltan en `horizon-mod-api` (cliente) y recomendación

Ordenadas por impacto. «Issue `mod API:`» = proponer en `horizon-rust/horizon`; mientras tanto, workaround o pausa.

1. **Modificar paquetes salientes en vuelo** (no solo cancelar).
   - Evidencia: `client_packet_send` solo `Flow::Cancel`; `client_packet_send_body` es read-only; `send_packet(ServerboundPlayPacket)` exige construir el cuerpo wire a mano sin codec.
   - Afecta: ServerSpoof, AntiHunger, Blink, Criticals, NoFall, PacketMine, InstantRebreak, Nuker, AutoRespawn.
   - Recomendación: workaround con `send_packet` + `client_packet_send` para los casos con id claro; `[[native.mixin]]` solo para Blink/Criticals si el workaround no basta; issue `mod API:` para codec/overwrite de paquetes salientes.
2. **Acceso a campos decodificados de paquetes play** (entrantes y salientes).
   - Evidencia: `client_packet` expone solo `id` + `custom_payload`; `client_packet_body` da bytes re-encodificados; no hay decodificador de play packets en el API.
   - Afecta: NoRotate, Velocity, AntiAnchor, filtros por campos de PacketCanceller, PacketLogger legible.
   - Recomendación: workaround parseando `body` en Rust por versión de protocolo (validar en Hito 4); issue `mod API:` para hooks tipados (`entity_velocity`, `player_position_from_server`, etc.).
3. **Tick del jugador local en cliente** (`player_tick_pre/post`).
   - Evidencia: en el catálogo auditado no existe `player_tick_pre` cliente (`player_tick*` es servidor); las notas de `move_local_player_by` y `set_local_player_*` lo mencionan como momento típico de llamada. Solo hay `client_tick_pre/post`.
   - Afecta: timing de Flight/Velocity/NoFall/Speed/Scaffold/rotaciones.
   - Recomendación: usar `client_tick_pre/post` (verificar orden respecto al tick del jugador en `ee172b7b…`); si el orden no sirve, issue `mod API:`.
4. **Alcance (reach) y raycast modificables del jugador**.
   - Evidencia: `raycast`/`view_hit`/`crosshair_target` son lectura; `set_targeting(ClientTargeting)` permite rango/oclusión del cliente, pero el servidor revalida y no cambia atributos de interacción.
   - Afecta: Reach, Hitboxes, KillAura/CrystalAura a distancia extendida.
   - Recomendación: usar `set_targeting` (funciona como Reach cliente); Hitboxes requiere `[[native.mixin]]`; issue para override de `EntityDimensions`/hitbox cliente.
5. **Escritura de efectos de estado y su ocultamiento**.
   - Evidencia: efectos vía `client_living_snapshot`/`effects.rs` solo lectura; sin hook `has_effect`/`remove_effect` cliente.
   - Afecta: NoStatusEffects, PotionSaver.
   - Recomendación: `[[native.mixin]]` en `LivingEntity.hasEffect`/`removeEffect` cliente, o pausa.
6. **Física de movimiento ampliable** (stepHeight, `travel`, gravedad, slowdown por uso, control de montura).
   - Evidencia: solo hay `movement_input`, `set_local_player_velocity/on_ground/position`, `move_local_player_by`, `push_player`, hooks both `friction`/`block_factors`/`bounce_restitution`/`can_swim_in_fluid`/`fluid_flow`.
   - Afecta: Step, EntityControl, NoSlow, Jesus, Slippy, Flight/Speed modos avanzados.
   - Recomendación: workarounds con velocidad donde alcance; `[[native.mixin]]` acotado para Step/EntityControl/NoSlow; issue `mod API:` para `set_step_height`/`set_slowdown`.
7. **Supresión de desconexión por paquete / kick** (AntiPacketKick).
   - Evidencia: sin hook para ignorar `Disconnect`/errores de paquete; `client_disconnecting` es notificación.
   - Recomendación: issue `mod API:`; si no, pausa o `[[native.mixin]]` en el manejador de disconnect.
8. **Discord IPC / Rich Presence**.
   - Evidencia: solo websocket/http(opt-in)/UDP; no hay IPC local por pipe.
   - Recomendación: pausa / no portar; issue `mod API:` si se quiere.
9. **Multicuenta / conexiones adicionales (Swarm)** y **cuentas/proxies** (`systems/accounts`, `systems/proxies`).
   - Evidencia: el host representa una única ventana/cliente; sin API de cuentas ni de sockets de conexión saliente.
   - Recomendación: pausa / no portar.
10. **Editor de carteles y libros (escritura)** — AutoSign, BookBot.
    - Evidencia: `sign_editor()` devuelve `SignEditView { pos, front }`; `editor_overlay()` es snapshot de solo lectura.
    - Recomendación: `send_packet(SignUpdate)` con cuerpo manual (workaround) o issue `mod API:`.
11. **Hook general de sonido en cliente para cancelar** — SoundBlocker.
    - Evidencia: `sound_play` aparece solo como `Notes` sin declaración tipada en el catálogo cliente; sí existen `level_sounds [both/cancel]`, `viewed_level_sound`, `play_break_sound`, `play_hit_sound`, `music`.
    - Recomendación: cubrir con los hooks existentes lo posible; verificar `sound_play` en el SDK `ee172b7b…`; issue si falta.
12. **`request_title(Connect)` de AutoReconnect**.
    - Evidencia: requiere `[native] world_control = true` y devuelve `NotPermitted` si no está declarado en el bundle.
    - Recomendación: declarar `world_control = true` en `[native]` si se aprueba AutoReconnect (implica revisar implicaciones de confianza del launcher); si no, pausa.
13. **`[[inject]]` eliminado**.
    - Evidencia: manifiesto 0.2 lo rechaza (`[[inject]] was removed`, #19576).
    - Recomendación: cualquier cambio de código del juego va por `[[native.mixin]]` (y el build nativo del launcher); nada de `[[inject]]`.
14. **Pathfinding (Baritone)**.
    - Evidencia: sin API; solo lecturas de mundo cargado y primitivas de movimiento/posición.
    - Recomendación: pathfinder propio limitado a chunks cargados (Fase 3/Hito 4 tardío); no prometer paridad con Baritone.

---

## 5. Inventario de mixins de Meteor → ruta nativa

`meteor-client.mixins.json`: **202 mixins cliente**. Agrupados por área (nombres reales del proyecto):

- **Paquetes / jugador / cliente (14)**: `ClientPacketListenerMixin`, `ClientLevelMixin`, `LocalPlayerMixin`, `MultiPlayerGameModeMixin`, `ConnectionMixin`, `AbstractClientPlayerMixin/Accessor`, `ClientChunkCacheAccessor/MapAccessor`, `ClientboundSetEntityMotionPacketAccessor`, `AttackRangeMixin`, `CameraMixin`, `BlockHitResultAccessor`, etc.
- **Render de entidades / block entities (24)**: `ArmorStandRendererMixin`, `AvatarRendererMixin`, `BeaconRendererMixin`, `BannerRendererMixin`, `BlockEntityRenderDispatcherMixin`, `CapeLayerMixin`, `AbstractSignRendererMixin`, `AbstractBoatMixin`, `LivingEntityRenderer`-adyacentes, etc.
- **Mundo / bloques / chunks (11)**: `BlockMixin`, `BlockBehaviourMixin/Accessor`, `BlockStateMixin`, `AbstractBlockStateMixin`, `BlockCollisionsMixin`, `ChunkAccessAccessor`, `ClientChunkCache*`, `BiomeColorsMixin`, etc.
- **GUI / HUD / pantallas (19)**: `ChatComponentMixin/Accessor`, `ChatHud*Mixin`, `ChatScreenMixin`, `ChatListenerMixin`, `BossHealthOverlayMixin`, `AbstractContainerScreenMixin/Accessor`, `BeaconScreenMixin`, `BrewingStandScreenMixin`, `BookEditScreenMixin`, `BookViewScreenMixin`, `BundleMouseActionsMixin`, etc.
- **Render de mundo / cámara / clima (9)**: `CameraMixin`, `ChunkBorderRendererMixin`, `BiomeColorsMixin`, `BlindnessFogEnvironmentMixin`, `BrightnessGetterMixin`, etc.
- **Otros (8)**: `AABBMixin`, `AddressCheckMixin`, `BlockItemMixin`, `BundleItemMixin`, `ItemStack`-adyacentes, etc.

Lectura para el plan: la mayoría de mixins de Meteor existen porque Fabric no tenía eventos; en Horizon **una parte grande se cubre con hooks** (§3). Los candidatos reales a `[[native.mixin]]` en Fase 3 son pocos y acotados:

1. `NoStatusEffects`/`PotionSaver` (efectos de estado cliente).
2. `Hitboxes` (dimensiones de entidad cliente).
3. `Step`/`EntityControl`/`NoSlow` (física cliente) si los workarounds no alcanzan.
4. `NoMiningTrace` (render del crack de minado).
5. `Blink`/`Criticals` (envío de movimiento) si `send_packet` no basta.
6. `AntiPacketKick` (manejo de desconexión).

Cada uno exige justificación por escrito, prueba de que el API no lo cubre, y aprobación explícita antes de escribirlo.

---

## 6. Esqueleto de proyecto propuesto (Fase 2, aún NO creado)

```text
Comet-rust/
├── horizon-mod.toml
├── Cargo.toml
├── src/
│   ├── lib.rs                # único #[mod_api::horizon_mod] impl mod_api::Hooks
│   ├── core/                 # registry, module trait, dispatcher, settings, storage
│   ├── modules/
│   │   ├── combat/ player/ movement/ render/ world/ misc/
│   ├── ui/                   # HUD elements + click GUI sobre DrawContext
│   └── util/                 # math, packet wire helpers, world scans
├── assets/                   # icono, fuentes/recursos propios si aplican
└── data/
```

`horizon-mod.toml` (propuesto; se crea en Hito 1 tras aprobación):

```toml
id = "meteor_rs"
name = "Meteor Client (Rust)"
version = "0.1.0"
api = "0.2"
side = "client"

[native]
game = "26.4.1"
horizon = "ee172b7b26ebc080a62d0914363e5e3c4de68c84"
mixins = "4b21053b491513f3991272cca1898e39889de06c"
```

`Cargo.toml` (propuesto): `name = "mod-meteor-rs"`, `edition = "2024"`, única dependencia SDK `horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }`; `serde` solo si el launcher lo permite pinneado con `horizon-launcher native-lock .` (si no, serialización manual de ajustes en `config_files()`/`data_files()`). Sin `rust-toolchain.toml`.

Arquitectura Fase 2 (resumen):
- `Module` trait (`id`, `category`, `settings`, `on_tick`, `on_render`, `on_key`, …) + `ModuleRegistry` con bitmask/índices activos para saltar trabajo cuando nada está encendido.
- `Settings` tipado (`Bool`, `Int`, `Double`, `Color`, `Enum`, `Keybind`, `StringList`, `BlockList`, `ItemList`, …) con rangos validados y serde (o codec propio).
- Dispatcher interno: cada método de `mod_api::Hooks` reenvía a `Registry` solo si el hook está suscrito; `#[mod_api::horizon_mod]` registra exactamente los hooks implementados.
- Cero `unsafe`; sin crates del motor; sin mecanismos legacy (`.hnmod`, `[[state]]`, `native-hooks.json`, `[[crate]]`, `[[post_build]]`, `native-data/`).

---

## 7. Plan de ejecución propuesto (Fase 3) y verificación

| Hito | Contenido | Módulos de prueba | Mixins |
| --- | --- | --- | --- |
| 1 — Skeleton & Core | `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `Module`/`ModuleRegistry`/`Settings` + tests unitarios, comandos (`register_client_commands`) y toggles + keybinds | ninguno aún | Ninguno |
| 2 — Vertical Slice | 1 elemento HUD (p. ej. Coordinates/ActiveModules con `register_hud_elements` + `DrawContext`) y 1 utilidad de cámara/tecla (Zoom con hook `zoom`, o Fullbright con `set_fullbright`) | 2 | Ninguno |
| 3 — GUI/HUD + 1er mixin (solo si se aprueba) | Menú propio sobre `mod_screen_open`/`screen_*` + editor HUD; primer `[[native.mixin]]` estrictamente acotado (candidato: `NoMiningTrace` o `Hitboxes`) con `horizon-launcher native-build` | 1-2 | 1 máximo |
| 4 — Escalado por categorías | Lotes pequeños por categoría según §3: primero render/player de viabilidad Alta (Nametags, Tracers, Fullbright, CameraTweaks, AutoClicker, Rotation, AutoArmor, KillAura, PacketLogger, Timer, BetterChat…), luego Media, y solo al final los que dependen de workarounds de paquetes/física | lotes de 5-10 | Solo aprobados |

Verificación obligatoria al cierre de cada hito:
1. `cargo test`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo horizon-mod check` y `cargo horizon-mod build` → `target/horizon-mod/meteor_rs.hmod`
4. `cargo horizon-mod check target/horizon-mod/meteor_rs.hmod`
5. Si hay launcher configurado: `horizon-launcher native-build . --instance "<NOMBRE_INSTANCIA>" --trust-native-code`

Restricción de entorno detectada: en esta máquina no hay `cargo-horizon-mod`, `horizon-launcher` ni `.horizon/sdk/` instalados; el primer paso del Hito 1 será instalar `cargo-horizon-mod` y dejar que fetché el SDK `ee172b7b…` (o reportar si no se puede y qué falta).

---

## 8. Riesgos y decisiones que necesito antes de escribir código

1. **Aprobación del pin `[native]`** (`ee172b7b…`, `game 26.4.1`, mixins `4b21053b…`). Alternativa: usar HEAD del repo y generar pin con `cargo horizon-mod update`.
2. **Alcance de `[[native.mixin]]`**: mantenerlo prohibido hasta Hito 3 (recomendado) o autorizar desde ya los 6 candidatos de §5.
3. **Módulos en pausa propuestos**: `systems/accounts`, `systems/proxies`, `DiscordPresence`, `Swarm`, `AutoSign` (hasta API de escritura de cartel), `AntiPacketKick` (hasta hook de desconexión). ¿Se aceptan como pausa/issue `mod API:` o se fuerza workaround/mixin?
4. **AutoReconnect**: ¿autorizas `world_control = true` en `[native]` para `request_title(Connect)`?
5. **Idioma de la UI/comandos** (inglés como Meteor o español) y **id del mod** (`meteor_rs`).
6. **Dependencias extra**: ¿preferir codec/serialización manual (cero deps fuera del SDK) o `serde` pinneado con `native-lock`?
7. **Hito 2**: confirmar los 2 módulos de prueba (propongo `Coordinates/ActiveModules HUD` + `Zoom`).

**Estado: Fase 1 completa. Detenido a la espera de aprobación explícita; no se escribirá código ni se creará el proyecto hasta recibirla.**
