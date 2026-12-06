//! Horizon Visible Barriers - A port of the Fabric mod for mapmaking
//!
//! This mod provides tools for Minecraft mapmakers and playtesters:
//! - Toggle visibility of barrier blocks
//! - Zoom controls
//! - Fullbright
//! - Forced time controls
//! - Forced weather controls

#![allow(unused)]

use mod_api::{
    ChatLine, ClientHost, CommandEvent, ExitEvent, GameTime, GuiRenderPostEvent, Hook, Hooks,
    InputKeyEvent, KeyAction, KeyRegistration, Light, MapColor, Maybe, MinecraftAction,
    MouseButtonPreEvent, MouseScrollingEvent, NativeBlockEntity, NativeBlockPos, NativeBlockState,
    NativePlayer, NativePlayerPos, NativeWorld, Player, PlayerEvent, Registrar,
    RegistrationContext, RenderLayer, Setting, SettingChangedEvent, Settings, Text, World,
};

pub const ID: &str = "horizon_visible_barriers";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// ============================================================================
// Settings (Configuration)
// ============================================================================

mod settings;
use settings::{get_bool, get_float, set_bool, set_float, set_int, SettingKey};

// ============================================================================
// Keybind Handling
// ============================================================================

mod keybinds;
use keybinds::{handle_input_key, handle_mouse_scroll, register_keybinds};

// ============================================================================
// Block visibility utilities
// ============================================================================

fn is_block_visible_in_map_mode(state: &mod_api::NativeBlockState) -> bool {
    let block = state.get_block();
    let name = block.get_registry_name();

    matches!(
        name.as_str(),
        "minecraft:barrier"           // The main target block
            | "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:end_portal"
            | "minecraft:end_gateway"
            | "minecraft:structure_void"
            | "minecraft:bubble_column"
            | "minecraft:nether_portal"
            | "minecraft:moving_piston"
            | "minecraft:sticky_piston"
            | "minecraft:frosted_ice"
            | "minecraft:light"
    )
}

// ============================================================================
// Main Mod Implementation
// ============================================================================

#[derive(Default)]
struct VisibleBarriers;

impl VisibleBarriers {
    fn new() -> Self {
        Self::default()
    }
}

#[mod_api::horizon_mod]
impl Hooks for VisibleBarriers {
    fn exit(&self, _host: &mut dyn ClientHost, _event: &mut ExitEvent) {
        // Cleanup on mod exit
    }

    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        // Register settings
        settings::register(r);

        // Register keybinds
        register_keybinds(r);
    }

    fn register_client_commands(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::RegisterClientCommandsEvent<'_>,
    ) {
        let _ = host;
        let _ = event;
        // Command registration would go here
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> mod_api::Flow {
        let _ = host;
        let _ = event;
        mod_api::Flow::Continue
    }

    fn client_tick_post(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut mod_api::ClientTickPostEvent,
    ) {
        let world = World::new(&*host);
        keybinds::tick(&world, host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "visibility" {
            host.reload();
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        handle_input_key(host, event);
    }

    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseScrollingEvent,
    ) -> mod_api::Flow {
        handle_mouse_scroll(host, event);
        mod_api::Flow::Continue
    }

    fn gui_render_post(&self, _host: &dyn ClientHost, _event: &mut GuiRenderPostEvent<'_>) {
        // Render zoom overlay if needed
    }

    fn world_tick_post(&self, _host: &mut dyn ClientHost, world: &mut mod_api::World) {
        // Apply forced time and weather
        let time_enabled = get_bool(SettingKey::ForcedTimeEnabled);
        if time_enabled {
            let time = get_int(SettingKey::ForcedTime) as i32;
            world.set_time(GameTime(time as i64));
        }
    }

    fn render_block(
        &self,
        _host: &dyn ClientHost,
        state: NativeBlockState,
        _pos: NativeBlockPos,
    ) -> Maybe<RenderLayer> {
        let visibility = get_bool(SettingKey::Visibility);

        if visibility && is_block_visible_in_map_mode(&state) {
            return Maybe::Some(RenderLayer::Cutout);
        }

        Maybe::None
    }

    fn get_light(&self, _host: &dyn ClientHost, pos: NativeBlockPos, world: &NativeWorld) -> Light {
        if get_bool(SettingKey::Fullbright) {
            return Light::max();
        }
        world.get_light(pos)
    }

    fn modify_fov(&self, _host: &dyn ClientHost, base_fov: f32) -> f32 {
        if get_bool(SettingKey::ZoomHeld) {
            let base_zoom = get_float(SettingKey::BaseZoom) as f32;
            return base_fov / base_zoom;
        }
        base_fov
    }
}

// Helper function (not used directly but kept for potential future use)
fn get_int(key: SettingKey) -> i64 {
    let value = mod_api::Settings::get().get_int(key.as_str());
    value
}
