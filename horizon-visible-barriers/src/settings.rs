//! Settings/Configuration for Visible Barriers mod

use mod_api::Registrar;

/// Setting keys for easy access
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    Visibility,
    HideParticles,
    Fullbright,
    FullbrightPower,
    BaseZoom,
    ZoomHeld,
    ForcedTimeEnabled,
    ForcedTime,
    ForcedGameTimeEnabled,
    ForcedGameTime,
    ForcedWeather,
    ZoomScroll,
}

impl SettingKey {
    pub fn as_str(&self) -> &'static str {
        match self {
            SettingKey::Visibility => "visibility",
            SettingKey::HideParticles => "hide_particles",
            SettingKey::Fullbright => "fullbright",
            SettingKey::FullbrightPower => "fullbright_power",
            SettingKey::BaseZoom => "base_zoom",
            SettingKey::ZoomHeld => "zoom_held",
            SettingKey::ForcedTimeEnabled => "forced_time_enabled",
            SettingKey::ForcedTime => "forced_time",
            SettingKey::ForcedGameTimeEnabled => "forced_game_time_enabled",
            SettingKey::ForcedGameTime => "forced_game_time",
            SettingKey::ForcedWeather => "forced_weather",
            SettingKey::ZoomScroll => "zoom_scroll",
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

    // Fullbright
    r.register(mod_api::Setting::new_bool(
        "fullbright",
        false,
        "visible_barriers.settings.fullbright",
        "visible_barriers.settings.fullbright.desc",
    ));

    // Fullbright power (0-255)
    r.register(mod_api::Setting::new_int(
        "fullbright_power",
        255,
        0,
        255,
        "visible_barriers.settings.fullbrightPower",
        "visible_barriers.settings.fullbrightPower.desc",
    ));

    // Base zoom level (0.1-8.0)
    r.register(mod_api::Setting::new_float(
        "base_zoom",
        2.8,
        0.1,
        8.0,
        "visible_barriers.settings.baseZoom",
        "visible_barriers.settings.baseZoom.desc",
    ));

    // Zoom scroll amount
    r.register(mod_api::Setting::new_float(
        "zoom_scroll",
        1.0,
        0.01,
        1000.0,
        "visible_barriers.settings.zoomScroll",
        "visible_barriers.settings.zoomScroll.desc",
    ));

    // Forced time
    r.register(mod_api::Setting::new_bool(
        "forced_time_enabled",
        false,
        "visible_barriers.settings.forcedTimeEnabled",
        "visible_barriers.settings.forcedTimeEnabled.desc",
    ));

    r.register(mod_api::Setting::new_int(
        "forced_time",
        6000,
        0,
        24000,
        "visible_barriers.settings.forcedTime",
        "visible_barriers.settings.forcedTime.desc",
    ));

    // Forced game time
    r.register(mod_api::Setting::new_bool(
        "forced_game_time_enabled",
        false,
        "visible_barriers.settings.forcedGameTimeEnabled",
        "visible_barriers.settings.forcedGameTimeEnabled.desc",
    ));

    r.register(mod_api::Setting::new_int(
        "forced_game_time",
        6000,
        0,
        24000,
        "visible_barriers.settings.forcedGameTime",
        "visible_barriers.settings.forcedGameTime.desc",
    ));

    // Forced weather (0: unchanged, 1: clear, 2: rain, 3: thunder)
    r.register(mod_api::Setting::new_int(
        "forced_weather",
        0,
        0,
        3,
        "visible_barriers.settings.forcedWeather",
        "visible_barriers.settings.forcedWeather.desc",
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

/// Get a generic setting value (type-erased)
pub fn get_setting<T: 'static>() -> T {
    let settings = mod_api::Settings::get();
    settings.get(T::type_name())
}

/// Handle setting changes
pub fn settings_changed(host: &mut dyn ClientHost, event: &mod_api::SettingChangedEvent<'_>) {
    if event.key == "visibility" {
        host.reload();
    }
}
