//! Keybind handling for Visible Barriers

use mod_api::{ChatLine, ClientHost, InputKeyEvent, Key, KeyAction, KeyRegistration};

use crate::settings::{self, SettingKey};

/// Keybind actions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindAction {
    ToggleVisibility,
}

/// Register all keybinds
pub fn register_keybinds(r: &mut dyn mod_api::Registrar) {
    // Keybind is registered with settings - users can change in Options > Mods
    r.register_key_mapping(KeyRegistration::new("visibility").with_key(Key::B));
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