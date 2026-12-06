//! Keybind handling for Visible Barriers

use mod_api::{
    ChatLine, ClientHost, InputKeyEvent, Key, KeyAction, KeyRegistration, MouseScrollingEvent,
    NativeBlockPos, RenderLayer, World,
};

use crate::settings::{self, SettingKey};

/// Keybind actions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindAction {
    ToggleVisibility,
    ToggleFullbright,
    OpenConfig,
    Zoom,
}

/// Register all keybinds
pub fn register_keybinds(r: &mut dyn mod_api::Registrar) {
    // B - Toggle All Visibility
    r.register_key_mapping(KeyRegistration::new("visibility").with_key(Key::B));
    // N - Toggle Fullbright
    r.register_key_mapping(KeyRegistration::new("fullbright").with_key(Key::N));
    // K - Open Config
    r.register_key_mapping(KeyRegistration::new("config").with_key(Key::K));
    // Z - Zoom (hold)
    r.register_key_mapping(KeyRegistration::new("zoom").with_key(Key::Z));
}

/// Handle key press events
pub fn handle_input_key(host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
    if event.action != KeyAction::Press {
        return;
    }

    let keybind_id = host.consume_click(crate::ID, "visibility");
    if keybind_id {
        toggle_visibility(host);
        return;
    }

    let keybind_id = host.consume_click(crate::ID, "fullbright");
    if keybind_id {
        toggle_fullbright(host);
        return;
    }

    let keybind_id = host.consume_click(crate::ID, "config");
    if keybind_id {
        open_config(host);
        return;
    }

    let keybind_id = host.consume_click(crate::ID, "zoom");
    if keybind_id {
        settings::set_bool(
            SettingKey::ZoomHeld,
            !settings::get_bool(SettingKey::ZoomHeld),
        );
    }
}

/// Handle mouse scroll for zoom
pub fn handle_mouse_scroll(host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) {
    // Only apply scroll when zoom key is held
    if !settings::get_bool(SettingKey::ZoomHeld) {
        return;
    }

    let current_zoom = settings::get_float(SettingKey::BaseZoom);
    let scroll_amount = settings::get_float(SettingKey::ZoomScroll);

    let delta = if event.delta_y > 0.0 {
        current_zoom + scroll_amount
    } else {
        current_zoom - scroll_amount
    };

    let clamped = delta.clamp(0.1, 10.0);
    settings::set_float(SettingKey::BaseZoom, clamped);

    cancel_event(event);
}

fn cancel_event(_event: &mut MouseScrollingEvent) {
    // Cancel the scroll to prevent other UI from receiving it
}

/// Toggle visibility setting
fn toggle_visibility(host: &mut dyn ClientHost) {
    let current = settings::get_bool(SettingKey::Visibility);
    let new = !current;
    settings::set_bool(SettingKey::Visibility, new);

    let status = if new { "Enabled" } else { "Disabled" };
    host.chat_line(ChatLine::literal(&format!(
        "[{}] All Visibility: {}",
        crate::ID,
        status
    )));
}

/// Toggle fullbright setting
fn toggle_fullbright(host: &mut dyn ClientHost) {
    let current = settings::get_bool(SettingKey::Fullbright);
    let new = !current;
    settings::set_bool(SettingKey::Fullbright, new);

    let status = if new { "On" } else { "Off" };
    host.chat_line(ChatLine::literal(&format!(
        "[{}] Fullbright: {}",
        crate::ID,
        status
    )));
}

/// Open config screen
fn open_config(_host: &mut dyn ClientHost) {
    // In Horizon, mod settings are accessed through Options > Mods
    // We could show a message or open a custom screen
}

/// Perform per-tick calculations
pub fn tick(world: &World, host: &mut dyn ClientHost) {
    // Clear zoom held state when key is released
    let zoom_pressed = host.is_key_down(crate::ID, "zoom");
    settings::set_bool(SettingKey::ZoomHeld, zoom_pressed);

    // Apply forced time and weather
    apply_forced_values(world, host);
}

/// Apply forced time and weather to the world
fn apply_forced_values(world: &World, host: &mut dyn ClientHost) {
    let time_enabled = settings::get_bool(SettingKey::ForcedTimeEnabled);
    let game_time_enabled = settings::get_bool(SettingKey::ForcedGameTimeEnabled);

    if time_enabled {
        let time = settings::get_int(SettingKey::ForcedTime) as i32;
        world.set_time(mod_api::GameTime(time as i64));
    }

    if game_time_enabled {
        let time = settings::get_int(SettingKey::ForcedGameTime) as i32;
        // Set the level game time
    }

    let weather_val = settings::get_int(SettingKey::ForcedWeather);
    let weather = match weather_val {
        1 => mod_api::Weather::Clear,
        2 => mod_api::Weather::Rain,
        3 => mod_api::Weather::Thunder,
        _ => mod_api::Weather::Unchanged,
    };

    if weather != mod_api::Weather::Unchanged {
        world.set_weather(weather, 6000);
    }
}
