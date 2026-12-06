//! Settings/Configuration for Visible Barriers mod

use mod_api::Registrar;

/// Setting keys for easy access
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    Visibility,
    HideParticles,
}

impl SettingKey {
    pub fn as_str(&self) -> &'static str {
        match self {
            SettingKey::Visibility => "visibility",
            SettingKey::HideParticles => "hide_particles",
        }
    }
}

/// Register all settings with the game
pub fn register(r: &mut dyn Registrar) {
    // Main visibility toggle
    r.register(mod_api::Setting::new_bool(
        "visibility",
        true,
        "visible_barriers.settings.visibility",
        "visible_barriers.settings.visibility.desc",
    ));

    // Hide particles option
    r.register(mod_api::Setting::new_bool(
        "hide_particles",
        true,
        "visible_barriers.settings.hideParticles",
        "visible_barriers.settings.hideParticles.desc",
    ));
}

/// Get a boolean setting value
pub fn get_bool(key: SettingKey) -> bool {
    let value = mod_api::Settings::get().get_bool(key.as_str());
    value
}

/// Set a boolean setting value
pub fn set_bool(key: SettingKey, value: bool) {
    let settings = mod_api::Settings::get_mut();
    settings.set_bool(key.as_str(), value);
}

/// Get an integer setting value
pub fn get_int(key: SettingKey) -> i64 {
    let value = mod_api::Settings::get().get_int(key.as_str());
    value
}

/// Set an integer setting value
pub fn set_int(key: SettingKey, value: i64) {
    let settings = mod_api::Settings::get_mut();
    settings.set_int(key.as_str(), value);
}

/// Get a float setting value
pub fn get_float(key: SettingKey) -> f64 {
    let value = mod_api::Settings::get().get_float(key.as_str());
    value
}

/// Set a float setting value
pub fn set_float(key: SettingKey, value: f64) {
    let settings = mod_api::Settings::get_mut();
    settings.set_float(key.as_str(), value);
}