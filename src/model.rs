use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use url::{Host, Url};
use uuid::Uuid;

pub const DISABLED_CONTAINER: &str = "DISABLED_BY_HESTIA";
pub const UNREAL_DISABLED_MODS_DIR: &str = "~mods-disabledByHestia";
pub const MOD_META_DIR: &str = "⬢HESTIA";
pub const MOD_META_FILE: &str = "metadata.json";
pub const PERSONAL_NOTE_FILE: &str = "Personal Note.txt";
pub const MODS_PROFILES_DIR: &str = "Mods_Profiles";

fn serde_default_true() -> bool {
    true
}

fn serde_default_interface_zoom() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadHotkeyTrigger {
    EnablingMods,
    DisablingMods,
    InstallingMods,
    DeletingMods,
    UpdatingMods,
    RenamingMods,
    ArchivingMods,
    RestoringMods,
    CustomizingMods,
    ProfileSwitch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReloadHotkeyTriggers {
    #[serde(default = "serde_default_true")]
    pub enabling_mods: bool,
    #[serde(default = "serde_default_true")]
    pub disabling_mods: bool,
    #[serde(default = "serde_default_true")]
    pub installing_mods: bool,
    #[serde(default = "serde_default_true")]
    pub deleting_mods: bool,
    #[serde(default = "serde_default_true")]
    pub updating_mods: bool,
    #[serde(default = "serde_default_true")]
    pub renaming_mods: bool,
    #[serde(default = "serde_default_true")]
    pub archiving_mods: bool,
    #[serde(default = "serde_default_true")]
    pub restoring_mods: bool,
    #[serde(default = "serde_default_true")]
    pub customizing_mods: bool,
    #[serde(default = "serde_default_true")]
    pub profile_switch: bool,
}

impl Default for ReloadHotkeyTriggers {
    fn default() -> Self {
        Self {
            enabling_mods: true,
            disabling_mods: true,
            installing_mods: true,
            deleting_mods: true,
            updating_mods: true,
            renaming_mods: true,
            archiving_mods: true,
            restoring_mods: true,
            customizing_mods: true,
            profile_switch: true,
        }
    }
}

impl ReloadHotkeyTriggers {
    pub fn enabled(&self, trigger: ReloadHotkeyTrigger) -> bool {
        match trigger {
            ReloadHotkeyTrigger::EnablingMods => self.enabling_mods,
            ReloadHotkeyTrigger::DisablingMods => self.disabling_mods,
            ReloadHotkeyTrigger::InstallingMods => self.installing_mods,
            ReloadHotkeyTrigger::DeletingMods => self.deleting_mods,
            ReloadHotkeyTrigger::UpdatingMods => self.updating_mods,
            ReloadHotkeyTrigger::RenamingMods => self.renaming_mods,
            ReloadHotkeyTrigger::ArchivingMods => self.archiving_mods,
            ReloadHotkeyTrigger::RestoringMods => self.restoring_mods,
            ReloadHotkeyTrigger::CustomizingMods => self.customizing_mods,
            ReloadHotkeyTrigger::ProfileSwitch => self.profile_switch,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloatingWindowRect {
    pub offset: [f32; 2],
    pub size: [f32; 2],
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FloatingWindowLayouts {
    #[serde(default)]
    pub log_size: Option<[f32; 2]>,
    #[serde(default)]
    pub tasks_size: Option<[f32; 2]>,
    #[serde(default)]
    pub tools_size: Option<[f32; 2]>,
    #[serde(default)]
    pub settings: Option<FloatingWindowRect>,
    #[serde(default)]
    pub library_detail: Option<FloatingWindowRect>,
    #[serde(default)]
    pub browse_detail: Option<FloatingWindowRect>,
    #[serde(default)]
    pub log_user_layout: bool,
    #[serde(default)]
    pub tasks_user_layout: bool,
    #[serde(default)]
    pub tools_user_layout: bool,
    #[serde(default)]
    pub settings_user_layout: bool,
    #[serde(default)]
    pub library_detail_user_layout: bool,
    #[serde(default)]
    pub browse_detail_user_layout: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticPreferences {
    #[serde(default)]
    pub modded_launcher_path_override: Option<PathBuf>,
    #[serde(default = "serde_default_true")]
    pub use_default_mods_path: bool,
    #[serde(default)]
    pub hide_disabled: bool,
    #[serde(default)]
    pub hide_archived: bool,
    #[serde(default = "serde_default_true")]
    pub hotkeys_simplified: bool,
    #[serde(default)]
    pub scan_rabbitfx_requirement: bool,
    #[serde(default)]
    pub font_style: AppFontStyle,
    #[serde(default = "serde_default_interface_zoom")]
    pub interface_zoom: f32,
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default)]
    pub launch_behavior: LaunchBehavior,
    #[serde(default)]
    pub tool_launch_behavior: LaunchBehavior,
    #[serde(default)]
    pub one_click_arrival: OneClickArrival,
    #[serde(default)]
    pub after_install_behavior: AfterInstallBehavior,
    #[serde(default)]
    pub mod_install_state: ModInstallState,
    #[serde(default)]
    pub unsafe_content_mode: UnsafeContentMode,
    #[serde(default)]
    pub cache_size_tier: CacheSizeTier,
    #[serde(default)]
    pub renderer: RendererPreference,
    #[serde(default)]
    pub import_resolution: ImportResolution,
    #[serde(default)]
    pub delete_behavior: DeleteBehavior,
    #[serde(default = "serde_default_true")]
    pub preserve_mod_settings: bool,
    /// Legacy global default for per-game XXMI reload settings. Kept for migration and
    /// backward-compatible config parsing; live reload enablement is stored on `GameInstall`.
    #[serde(default = "serde_default_true")]
    pub send_reload_hotkey: bool,
    #[serde(default)]
    pub reload_hotkey_triggers: ReloadHotkeyTriggers,
    #[serde(default = "serde_default_true")]
    pub game_overlay: bool,
    #[serde(default)]
    pub game_overlay_opacity: Option<u8>,
    #[serde(default)]
    pub game_overlay_hotkey: OverlayHotkey,
    #[serde(default = "serde_default_true")]
    pub game_overlay_arrival_strip: bool,
    #[serde(default = "serde_default_true")]
    pub game_overlay_gamebanana: bool,
    #[serde(default)]
    pub game_overlay_all_characters: bool,
    #[serde(default = "serde_default_true")]
    pub game_overlay_key_hints: bool,
    #[serde(default = "serde_default_true")]
    pub game_overlay_opacity_slider: bool,
    #[serde(default = "serde_default_true")]
    pub game_overlay_pin_button: bool,
    #[serde(default)]
    pub game_overlay_character_layout: OverlayCharacterLayout,
    #[serde(default)]
    pub game_overlay_panel_spot: Option<[f32; 2]>,
    #[serde(default)]
    pub window_pos: Option<[f32; 2]>,
    #[serde(default)]
    pub window_size: Option<[f32; 2]>,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default)]
    pub floating_windows: FloatingWindowLayouts,
    #[serde(default)]
    pub browse_sort: BrowseSort,
    #[serde(default)]
    pub search_sort: SearchSort,
    #[serde(default)]
    pub library_sort: LibrarySort,
    #[serde(default)]
    pub library_group_mode: LibraryGroupMode,
    #[serde(default)]
    pub library_category_display_mode: LibraryCategoryDisplayMode,
    #[serde(default = "serde_default_true")]
    pub library_sort_status_first: bool,
    #[serde(default = "serde_default_true")]
    pub library_status_group_show_category: bool,
    #[serde(default = "serde_default_true")]
    pub library_category_group_show_status: bool,
    #[serde(default)]
    pub library_sort_category_first: bool,
    #[serde(default)]
    pub library_uncategorized_first: bool,
    #[serde(default = "serde_default_true")]
    pub library_show_empty_category_folders: bool,
    #[serde(default = "ModStatusTargets::every_status")]
    pub update_check_statuses: ModStatusTargets,
    #[serde(default)]
    pub auto_update_statuses: ModStatusTargets,
    #[serde(default)]
    pub modified_update_behavior: ModifiedUpdateBehavior,
    #[serde(default = "serde_default_true")]
    pub always_replace_on_update: bool,
    #[serde(default = "serde_default_true")]
    pub automatically_check_for_update: bool,
    #[serde(default)]
    pub always_translate_mod_details: bool,
    #[serde(default)]
    pub use_custom_proxy: bool,
    #[serde(default)]
    pub custom_proxy_url: String,
    #[serde(default)]
    pub custom_proxy_resolved_url: String,
    #[serde(default)]
    pub tool_blacklist: HashMap<String, Vec<String>>,
}

pub const HIDE_LEGACY_LIBRARY_GROUPING: bool = true;

impl StaticPreferences {
    pub fn effective_library_group_mode(&self) -> LibraryGroupMode {
        match self.library_category_display_mode {
            LibraryCategoryDisplayMode::Folders | LibraryCategoryDisplayMode::GroupedSections => {
                LibraryGroupMode::Category
            }
            LibraryCategoryDisplayMode::StatusSections => LibraryGroupMode::Status,
        }
    }

    pub fn effective_library_category_display_mode(&self) -> LibraryCategoryDisplayMode {
        self.library_category_display_mode
    }

    pub fn library_category_order_applies(&self) -> bool {
        self.effective_library_group_mode() == LibraryGroupMode::Category
            || self.library_sort_category_first
    }
}

impl Default for StaticPreferences {
    fn default() -> Self {
        Self {
            modded_launcher_path_override: None,
            use_default_mods_path: true,
            hide_disabled: false,
            hide_archived: false,
            hotkeys_simplified: true,
            scan_rabbitfx_requirement: false,
            font_style: AppFontStyle::default(),
            interface_zoom: 1.0,
            language: AppLanguage::detect_system_supported().unwrap_or_default(),
            launch_behavior: LaunchBehavior::default(),
            tool_launch_behavior: LaunchBehavior::default(),
            one_click_arrival: OneClickArrival::default(),
            after_install_behavior: AfterInstallBehavior::default(),
            mod_install_state: ModInstallState::default(),
            unsafe_content_mode: UnsafeContentMode::default(),
            cache_size_tier: CacheSizeTier::default(),
            renderer: RendererPreference::default(),
            import_resolution: ImportResolution::default(),
            delete_behavior: DeleteBehavior::default(),
            preserve_mod_settings: true,
            send_reload_hotkey: true,
            reload_hotkey_triggers: ReloadHotkeyTriggers::default(),
            game_overlay: true,
            game_overlay_opacity: None,
            game_overlay_hotkey: OverlayHotkey::default(),
            game_overlay_arrival_strip: true,
            game_overlay_gamebanana: true,
            game_overlay_all_characters: false,
            game_overlay_key_hints: true,
            game_overlay_opacity_slider: true,
            game_overlay_pin_button: true,
            game_overlay_character_layout: OverlayCharacterLayout::default(),
            game_overlay_panel_spot: None,
            window_pos: None,
            window_size: None,
            window_maximized: false,
            floating_windows: FloatingWindowLayouts::default(),
            browse_sort: BrowseSort::default(),
            search_sort: SearchSort::default(),
            library_sort: LibrarySort::default(),
            library_group_mode: LibraryGroupMode::default(),
            library_category_display_mode: LibraryCategoryDisplayMode::default(),
            library_sort_status_first: true,
            library_status_group_show_category: true,
            library_category_group_show_status: true,
            library_sort_category_first: false,
            library_uncategorized_first: false,
            library_show_empty_category_folders: true,
            update_check_statuses: ModStatusTargets::every_status(),
            auto_update_statuses: ModStatusTargets::default(),
            modified_update_behavior: ModifiedUpdateBehavior::default(),
            always_replace_on_update: true,
            automatically_check_for_update: true,
            always_translate_mod_details: false,
            use_custom_proxy: false,
            custom_proxy_url: String::new(),
            custom_proxy_resolved_url: String::new(),
            tool_blacklist: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomProxyConfig {
    endpoint: String,
}

impl CustomProxyConfig {
    const AUTO_DETECT_PORTS: [u16; 11] = [
        80, 8080, 8085, 7890, 7891, 3128, 999, 1080, 3129, 5678, 8089,
    ];
    const AUTO_DETECT_SCHEMES: [&str; 6] =
        ["socks5h", "socks5", "socks4a", "socks4", "http", "https"];
    pub fn from_preferences(preferences: &StaticPreferences) -> Result<Option<Self>, String> {
        if !preferences.use_custom_proxy {
            return Ok(None);
        }
        if !preferences.custom_proxy_url.contains("://")
            && !preferences.custom_proxy_resolved_url.trim().is_empty()
        {
            Self::parse(&preferences.custom_proxy_resolved_url).map(Some)
        } else {
            Self::parse(&preferences.custom_proxy_url).map(Some)
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        let (host, scheme, port, explicit_scheme) = Self::parse_template(value)?;
        let scheme = scheme.as_deref().unwrap_or("http");
        let port = port.unwrap_or_else(|| {
            if explicit_scheme {
                Self::default_port_for_scheme(scheme)
            } else {
                80
            }
        });
        Ok(Self {
            endpoint: format!("{scheme}://{host}:{port}"),
        })
    }

    pub fn parse_candidates(value: &str) -> Result<Vec<Self>, String> {
        let (host, scheme, port, _explicit_scheme) = Self::parse_template(value)?;
        let schemes: Vec<String> = match scheme {
            Some(scheme) => vec![scheme],
            None => Self::AUTO_DETECT_SCHEMES
                .iter()
                .map(|scheme| (*scheme).to_string())
                .collect(),
        };
        let ports: Vec<u16> = match port {
            Some(port) => vec![port],
            None => Self::AUTO_DETECT_PORTS.to_vec(),
        };
        let mut candidates = Vec::with_capacity(schemes.len() * ports.len());
        for port in ports {
            for scheme in &schemes {
                candidates.push(Self {
                    endpoint: format!("{scheme}://{host}:{port}"),
                });
            }
        }
        Ok(candidates)
    }

    fn parse_template(value: &str) -> Result<(String, Option<String>, Option<u16>, bool), String> {
        let value = value.trim();
        if value.is_empty() {
            return Err("proxy address is required".to_string());
        }
        if value.contains('\\') {
            return Err("proxy address must not contain a backslash".to_string());
        }
        let explicit_scheme = value.contains("://");
        let candidate = if explicit_scheme {
            value.to_string()
        } else {
            format!("http://{value}")
        };
        let url = Url::parse(&candidate).map_err(|_| "proxy address is invalid".to_string())?;
        let scheme = url.scheme();
        if !matches!(
            scheme,
            "http" | "https" | "socks4" | "socks4a" | "socks5" | "socks5h"
        ) {
            return Err("proxy protocol is unsupported".to_string());
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err("proxy credentials are unsupported".to_string());
        }
        if !matches!(url.path(), "" | "/") || url.query().is_some() || url.fragment().is_some() {
            return Err("proxy address must not include a path, query, or fragment".to_string());
        }
        let host = match url.host() {
            Some(Host::Domain(host)) => host.to_string(),
            Some(Host::Ipv4(host)) => host.to_string(),
            Some(Host::Ipv6(host)) => format!("[{host}]"),
            None => return Err("proxy host is required".to_string()),
        };
        Ok((
            host,
            explicit_scheme.then(|| scheme.to_string()),
            url.port(),
            explicit_scheme,
        ))
    }

    fn default_port_for_scheme(scheme: &str) -> u16 {
        match scheme {
            "http" => 80,
            "https" => 443,
            _ => 1080,
        }
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub version: u32,
    #[serde(default)]
    pub app_version: String,
    pub games: Vec<GameInstall>,
    pub library_folders: Vec<LibraryFolder>,
    #[serde(default)]
    pub mods: Vec<ModEntry>,
    #[serde(default)]
    pub tools: Vec<ToolEntry>,
    #[serde(default)]
    pub categories: Vec<ModCategory>,
    #[serde(default)]
    pub category_sort_mode_by_game: HashMap<String, ModCategorySortMode>,
    #[serde(default)]
    pub create_downloaded_mod_category_by_game: HashMap<String, bool>,
    pub operations: Vec<OperationLogEntry>,
    #[serde(default)]
    pub tasks: Vec<TaskEntry>,
    pub show_log: bool,
    #[serde(default)]
    pub show_tasks: bool,
    #[serde(default)]
    pub show_tools: bool,
    #[serde(default)]
    pub show_whats_new: bool,
    #[serde(default)]
    pub show_feedback_survey: bool,
    #[serde(default)]
    pub feedback_survey: FeedbackSurveyState,
    #[serde(default = "serde_default_true")]
    pub startup_path_scan_completed: bool,
    #[serde(default)]
    pub tasks_layout: TasksLayout,
    #[serde(default)]
    pub tasks_order: TasksOrder,
    #[serde(default)]
    pub last_selected_game_id: Option<String>,
    #[serde(default)]
    pub auto_game_enable_done: bool,
    #[serde(default)]
    pub staged_app_update: Option<StagedAppUpdate>,
    #[serde(skip)]
    pub preferences_need_save: bool,
    #[serde(default)]
    pub last_update_check_time_by_game: HashMap<String, DateTime<Utc>>,
    #[serde(default)]
    pub profiles_by_game: HashMap<String, ProfileCatalog>,
    // Static preferences inlined for backward compatibility
    #[serde(flatten)]
    pub static_prefs: StaticPreferences,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            version: 7,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            games: seeded_games(),
            library_folders: Vec::new(),
            mods: Vec::new(),
            tools: Vec::new(),
            categories: Vec::new(),
            category_sort_mode_by_game: HashMap::new(),
            create_downloaded_mod_category_by_game: HashMap::new(),
            operations: Vec::new(),
            tasks: Vec::new(),
            show_log: false,
            show_tasks: false,
            show_tools: false,
            show_whats_new: false,
            show_feedback_survey: false,
            feedback_survey: FeedbackSurveyState::default(),
            startup_path_scan_completed: true,
            tasks_layout: TasksLayout::SingleList,
            tasks_order: TasksOrder::OldestFirst,
            last_selected_game_id: None,
            auto_game_enable_done: false,
            staged_app_update: None,
            preferences_need_save: false,
            last_update_check_time_by_game: HashMap::new(),
            profiles_by_game: HashMap::new(),
            static_prefs: StaticPreferences::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileId(u32);

impl ProfileId {
    pub fn random() -> Self {
        Self(uuid::Uuid::new_v4().as_u128() as u32)
    }

    pub fn random_unused(taken: &[ProfileId]) -> Self {
        loop {
            let candidate = Self::random();
            if !taken.contains(&candidate) {
                return candidate;
            }
        }
    }
}

impl std::fmt::Display for ProfileId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:08x}", self.0)
    }
}

impl std::str::FromStr for ProfileId {
    type Err = ();

    /// Accepts the canonical 8 hex digits, and also a full UUID so profiles written before ids were
    /// shortened keep the identity their storage names already show.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let head: String = value
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .take(8)
            .collect();
        if head.len() != 8 {
            return Err(());
        }
        u32::from_str_radix(&head, 16).map(Self).map_err(|_| ())
    }
}

impl Serialize for ProfileId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for ProfileId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse()
            .map_err(|_| serde::de::Error::custom(format!("not a profile id: {raw}")))
    }
}

#[cfg(test)]
mod profile_id_tests {
    use super::*;

    #[test]
    fn a_uuid_from_older_state_keeps_the_id_its_storage_name_already_shows() {
        let migrated: ProfileId = "1fe9ec7a-6ad1-46b6-9558-e8483dc62bcf".parse().unwrap();

        assert_eq!(migrated.to_string(), "1fe9ec7a");
        assert_eq!("1fe9ec7a".parse::<ProfileId>().unwrap(), migrated);
        assert_eq!(
            "7a15244d-90cc-45d9-aca0-244405f229b6"
                .parse::<ProfileId>()
                .unwrap()
                .to_string(),
            "7a15244d"
        );
    }

    #[test]
    fn ids_render_as_eight_hex_digits_including_leading_zeroes() {
        assert_eq!(
            "00000abc".parse::<ProfileId>().unwrap().to_string(),
            "00000abc"
        );
        assert_eq!(
            "1FE9EC7A".parse::<ProfileId>().unwrap().to_string(),
            "1fe9ec7a"
        );
        assert!(
            "1fe9ec".parse::<ProfileId>().is_err(),
            "too short to be an id"
        );
        assert!("zzzzzzzz".parse::<ProfileId>().is_err());
    }

    #[test]
    fn a_fresh_id_never_reuses_one_already_taken() {
        let taken: Vec<ProfileId> = (0..64).map(|_| ProfileId::random()).collect();
        let fresh = ProfileId::random_unused(&taken);

        assert!(!taken.contains(&fresh));
    }

    #[test]
    fn ids_round_trip_through_serde_as_their_visible_form() {
        let id: ProfileId = "1fe9ec7a".parse().unwrap();
        let encoded = serde_json::to_string(&id).unwrap();

        assert_eq!(encoded, "\"1fe9ec7a\"");
        assert_eq!(serde_json::from_str::<ProfileId>(&encoded).unwrap(), id);
        // And still reads state written before ids were shortened.
        assert_eq!(
            serde_json::from_str::<ProfileId>("\"1fe9ec7a-6ad1-46b6-9558-e8483dc62bcf\"").unwrap(),
            id
        );
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileCatalog {
    #[serde(default)]
    pub active_profile_id: Option<ProfileId>,
    #[serde(default)]
    pub profiles: Vec<ProfileRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileRecord {
    pub id: ProfileId,
    pub display_name: String,
    #[serde(default)]
    pub archive_size: Option<u64>,
    #[serde(default)]
    pub uncompressed_size: Option<u64>,
    #[serde(default)]
    pub file_count: Option<u64>,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub portable_metadata: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub categories: Option<Vec<ModCategory>>,
    #[serde(default)]
    pub tools: Option<Vec<ToolEntry>>,
    #[serde(default)]
    pub tool_blacklist: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct L10n {
    pub en_us: &'static str,
    pub id_id: &'static str,
    pub zh_cn: &'static str,
    pub ru_ru: &'static str,
}

pub(crate) const fn l10n(
    en_us: &'static str,
    id_id: &'static str,
    zh_cn: &'static str,
    ru_ru: &'static str,
) -> L10n {
    L10n {
        en_us,
        id_id,
        zh_cn,
        ru_ru,
    }
}

impl L10n {
    pub(crate) fn get(&self, language: AppLanguage) -> &'static str {
        let localized = match language {
            AppLanguage::Indonesian => self.id_id,
            AppLanguage::ChineseSimplified => self.zh_cn,
            AppLanguage::Russian => self.ru_ru,
            AppLanguage::English => self.en_us,
        };

        if localized.trim().is_empty() {
            self.en_us
        } else {
            localized
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ContentSurveyQuestion {
    pub id: &'static str,
    pub prompt: L10n,
    pub answers: &'static [ContentSurveyAnswer],
}

pub(crate) const fn q(
    id: &'static str,
    prompt: L10n,
    answers: &'static [ContentSurveyAnswer],
) -> ContentSurveyQuestion {
    ContentSurveyQuestion {
        id,
        prompt,
        answers,
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ContentSurveyAnswer {
    pub id: u8,
    pub label: L10n,
}

pub(crate) const fn a(id: u8, label: L10n) -> ContentSurveyAnswer {
    ContentSurveyAnswer { id, label }
}

#[derive(Debug, Clone)]
pub struct SurveyDefinition {
    pub id: &'static str,
    pub version: &'static str,
    pub launch_delay: u32,
    pub later_delay: u32,
    pub title: &'static L10n,
    pub questions: &'static [ContentSurveyQuestion],
    pub message_label: &'static L10n,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FeedbackSurveyState {
    #[serde(default, deserialize_with = "deserialize_optional_uuid_lossy")]
    pub client_id: Option<Uuid>,
    #[serde(default)]
    pub never_show: bool,
    #[serde(default)]
    pub surveys: HashMap<String, FeedbackSurveyVersionState>,
}

fn deserialize_optional_uuid_lossy<'de, D>(deserializer: D) -> Result<Option<Uuid>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.and_then(|value| Uuid::parse_str(value.trim()).ok()))
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FeedbackSurveyVersionState {
    #[serde(default)]
    pub launches_seen: u32,
    #[serde(default)]
    pub next_prompt_launch: u32,
    #[serde(default)]
    pub later_deferrals: u32,
    #[serde(default)]
    pub submitted: bool,
    #[serde(default)]
    pub skipped: bool,
    #[serde(default)]
    pub submit_pending: bool,
    #[serde(default)]
    pub submit_discarded: bool,
}

impl SurveyDefinition {
    pub fn key(&self) -> String {
        format!("{}:{}", self.version, self.id)
    }
}

const FEEDBACK_SURVEY: SurveyDefinition = SurveyDefinition {
    id: "feedback",
    version: env!("CARGO_PKG_VERSION"),
    launch_delay: crate::app::content::FEEDBACK_SURVEY_LAUNCH_DELAY,
    later_delay: 5,
    title: &crate::app::content::FEEDBACK_SURVEY_TITLE,
    questions: crate::app::content::FEEDBACK_SURVEY_QUESTIONS,
    message_label: &crate::app::content::FEEDBACK_SURVEY_MESSAGE_LABEL,
};

pub(crate) fn feedback_survey() -> Option<&'static SurveyDefinition> {
    if !crate::app::content::FEEDBACK_SURVEY_ENABLED {
        return None;
    }
    if FEEDBACK_SURVEY.questions.is_empty()
        && FEEDBACK_SURVEY
            .message_label
            .get(AppLanguage::English)
            .trim()
            .is_empty()
    {
        return None;
    }
    Some(&FEEDBACK_SURVEY)
}

impl AppState {
    pub fn prepare_feedback_survey_on_launch(&mut self, survey: Option<&SurveyDefinition>) -> bool {
        let Some(survey) = survey else {
            let changed = self.show_feedback_survey;
            self.show_feedback_survey = false;
            return changed;
        };

        let mut changed = false;
        if self.feedback_survey.client_id.is_none() {
            self.feedback_survey.client_id = Some(Uuid::new_v4());
            changed = true;
        }

        if self.feedback_survey.never_show {
            if self.show_feedback_survey {
                self.show_feedback_survey = false;
                changed = true;
            }
            return changed;
        }

        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        if survey_state.submitted
            || survey_state.skipped
            || survey_state.submit_pending
            || survey_state.submit_discarded
        {
            if self.show_feedback_survey {
                self.show_feedback_survey = false;
                changed = true;
            }
            return changed;
        }

        if self.show_feedback_survey {
            return changed;
        }

        survey_state.launches_seen = survey_state.launches_seen.saturating_add(1);
        changed = true;

        let next_prompt_launch = survey_state
            .next_prompt_launch
            .max(survey.launch_delay.max(1));
        if survey_state.launches_seen >= next_prompt_launch {
            self.show_feedback_survey = true;
        }

        changed
    }

    pub fn defer_feedback_survey(&mut self, survey: &SurveyDefinition) {
        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        survey_state.later_deferrals = survey_state.later_deferrals.saturating_add(1);
        let defer_delay = survey
            .later_delay
            .max(1)
            .saturating_mul(survey_state.later_deferrals.max(1));
        survey_state.next_prompt_launch = survey_state.launches_seen.saturating_add(defer_delay);
        self.show_feedback_survey = false;
    }

    pub fn skip_feedback_survey(&mut self, survey: &SurveyDefinition) {
        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        survey_state.skipped = true;
        survey_state.submit_pending = false;
        self.show_feedback_survey = false;
    }

    pub fn mark_feedback_survey_submit_pending(&mut self, survey: &SurveyDefinition) {
        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        survey_state.submit_pending = true;
        survey_state.submit_discarded = false;
        self.show_feedback_survey = false;
    }

    pub fn mark_feedback_survey_submitted(&mut self, survey: &SurveyDefinition) {
        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        survey_state.submitted = true;
        survey_state.submit_pending = false;
        survey_state.submit_discarded = false;
        self.show_feedback_survey = false;
    }

    pub fn discard_pending_feedback_survey(&mut self, survey: &SurveyDefinition) {
        let key = survey.key();
        let survey_state = self.feedback_survey.surveys.entry(key).or_default();
        survey_state.submit_pending = false;
        survey_state.submit_discarded = true;
        self.show_feedback_survey = false;
    }

    pub fn disable_feedback_surveys(&mut self) {
        self.feedback_survey.never_show = true;
        self.show_feedback_survey = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StagedAppUpdate {
    pub version: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModCategory {
    pub id: String,
    pub game_id: String,
    pub name: String,
    #[serde(default)]
    pub order: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gamebanana_character: Option<GameBananaCategoryLink>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameBananaCategoryLink {
    pub id: u64,
    pub name: String,
}

impl ModCategory {
    pub fn resolved_gamebanana_character<'a>(
        &self,
        snapshots: impl IntoIterator<Item = &'a GameBananaSnapshot>,
        character_super_category_id: Option<u64>,
    ) -> Option<GameBananaCategoryLink> {
        if let Some(link) = self
            .gamebanana_character
            .as_ref()
            .filter(|link| link.id != 0)
        {
            return Some(link.clone());
        }
        let super_id = character_super_category_id?;
        let mut resolved: Option<GameBananaCategoryLink> = None;
        for snapshot in snapshots {
            let Some(link) = snapshot.category.as_ref().filter(|link| link.id != 0) else {
                continue;
            };
            if snapshot.super_category_id != Some(super_id) {
                return None;
            }
            if resolved
                .as_ref()
                .is_some_and(|previous| previous.id != link.id)
            {
                return None;
            }
            resolved = Some(link.clone());
        }
        resolved
    }
}

#[cfg(test)]
mod category_identity_tests {
    use super::*;

    fn custom_category() -> ModCategory {
        serde_json::from_str(
            r#"{"id":"local","game_id":"endfield","name":"My favorites","order":0}"#,
        )
        .unwrap()
    }

    fn snapshot(id: u64, super_id: u64) -> GameBananaSnapshot {
        GameBananaSnapshot {
            category: Some(GameBananaCategoryLink {
                id,
                name: format!("Character {id}"),
            }),
            super_category_id: Some(super_id),
            ..Default::default()
        }
    }

    #[test]
    fn old_categories_load_without_link_and_keep_custom_label() {
        let category = custom_category();
        assert!(category.gamebanana_character.is_none());
        let snapshots = [
            snapshot(10, 20),
            GameBananaSnapshot::default(),
            snapshot(10, 20),
        ];
        assert_eq!(
            category
                .resolved_gamebanana_character(&snapshots, Some(20))
                .unwrap()
                .id,
            10
        );
        assert_eq!(category.name, "My favorites");
    }

    #[test]
    fn mixed_or_wrong_game_metadata_does_not_guess_a_character() {
        let category = custom_category();
        assert!(
            category
                .resolved_gamebanana_character(&[snapshot(10, 20), snapshot(11, 20)], Some(20))
                .is_none()
        );
        assert!(
            category
                .resolved_gamebanana_character(&[snapshot(10, 21)], Some(20))
                .is_none()
        );
        assert!(
            category
                .resolved_gamebanana_character(&[GameBananaSnapshot::default()], Some(20))
                .is_none()
        );
    }

    #[test]
    fn explicit_link_survives_rename_and_round_trip_and_overrides_mixed_metadata() {
        let mut category = custom_category();
        category.gamebanana_character = Some(GameBananaCategoryLink {
            id: 10,
            name: "Ardelia".into(),
        });
        category.name = "Another custom label".into();
        let saved = serde_json::to_string(&category).unwrap();
        let loaded: ModCategory = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded, category);
        assert_eq!(
            loaded
                .resolved_gamebanana_character(&[snapshot(11, 20)], Some(20))
                .unwrap()
                .id,
            10
        );
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ModCategorySortMode {
    #[default]
    Manual,
    ByNameAsc,
    ByNameDesc,
    ByModCountAsc,
    ByModCountDesc,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ModStatusTargets {
    pub active: bool,
    pub disabled: bool,
    pub archived: bool,
}

impl Default for ModStatusTargets {
    fn default() -> Self {
        Self {
            active: true,
            disabled: false,
            archived: false,
        }
    }
}

impl ModStatusTargets {
    pub fn every_status() -> Self {
        Self {
            active: true,
            disabled: true,
            archived: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ModifiedUpdateBehavior {
    Yes,
    #[default]
    ShowButton,
    HideButton,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub backend: GameBackend,
    pub xxmi_code: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum GameBackend {
    #[default]
    Xxmi,
    UnrealEngine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameInstall {
    pub definition: GameDefinition,
    pub mods_path_override: Option<PathBuf>,
    #[serde(default)]
    pub modded_exe_path_override: Option<PathBuf>,
    #[serde(default)]
    pub vanilla_exe_path_override: Option<PathBuf>,
    #[serde(default)]
    pub apply_mod_changes_in_game: bool,
    pub enabled: bool,
}

impl GameInstall {
    pub fn mods_path(&self, use_default: bool) -> Option<PathBuf> {
        match self.definition.backend {
            GameBackend::Xxmi => {
                if use_default {
                    self.modded_exe_path_override
                        .as_ref()
                        .and_then(|path| {
                            default_mods_path_from_launcher(path, &self.definition.xxmi_code)
                        })
                        .or_else(|| default_mods_path(&self.definition.xxmi_code))
                } else {
                    self.mods_path_override.clone()
                }
            }
            GameBackend::UnrealEngine => self.mods_path_override.clone().or_else(|| {
                self.vanilla_exe_path_override.as_ref().and_then(|path| {
                    default_unreal_pak_mods_path_from_exe(&self.definition.id, path)
                })
            }),
        }
    }

    pub fn disabled_mods_path(&self, use_default: bool) -> Option<PathBuf> {
        match self.definition.backend {
            GameBackend::Xxmi => None,
            GameBackend::UnrealEngine => self
                .mods_path(use_default)
                .map(|path| default_unreal_disabled_mods_path_from_mods_path(&path)),
        }
    }

    pub fn modded_exe_path(&self) -> Option<PathBuf> {
        self.modded_exe_path_override.clone()
    }

    pub fn vanilla_exe_path(&self) -> Option<PathBuf> {
        self.vanilla_exe_path_override.clone()
    }

    pub fn is_xxmi(&self) -> bool {
        self.definition.backend == GameBackend::Xxmi
    }

    pub fn is_unreal_engine(&self) -> bool {
        self.definition.backend == GameBackend::UnrealEngine
    }

    pub fn backend_label(&self) -> &str {
        match self.definition.backend {
            GameBackend::Xxmi => self.definition.xxmi_code.as_str(),
            GameBackend::UnrealEngine => "Unreal Engine",
        }
    }
}

fn default_unreal_disabled_mods_path_from_mods_path(mods_path: &Path) -> PathBuf {
    if let Some(paks_dir) = mods_path.parent() {
        if paks_dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("Paks"))
        {
            if let Some(content_dir) = paks_dir.parent() {
                return content_dir.join(UNREAL_DISABLED_MODS_DIR);
            }
        }
        return paks_dir.join(UNREAL_DISABLED_MODS_DIR);
    }
    mods_path.with_file_name(UNREAL_DISABLED_MODS_DIR)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppFontStyle {
    Classic,
    #[default]
    Modern,
    Elegant,
    Traditional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppLanguage {
    #[default]
    English,
    Indonesian,
    ChineseSimplified,
    Russian,
}

impl AppLanguage {
    pub const ALL: [Self; 4] = [
        Self::English,
        Self::Indonesian,
        Self::ChineseSimplified,
        Self::Russian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Indonesian",
            Self::ChineseSimplified => "Chinese (Simplified)",
            Self::Russian => "Russian",
        }
    }

    pub fn native_label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Bahasa Indonesia",
            Self::ChineseSimplified => "简体中文",
            Self::Russian => "Русский",
        }
    }

    pub fn from_locale_tag(tag: &str) -> Option<Self> {
        let normalized = tag.trim().replace('_', "-").to_ascii_lowercase();
        let language = normalized
            .split(['.', '@'])
            .next()
            .unwrap_or(normalized.as_str());
        if language == "en" || language.starts_with("en-") {
            return Some(Self::English);
        }
        if language == "zh-cn"
            || language == "zh-hans"
            || language.starts_with("zh-cn-")
            || language.starts_with("zh-hans-")
            || language == "zh-sg"
            || language.starts_with("zh-sg-")
        {
            return Some(Self::ChineseSimplified);
        }
        if language == "id"
            || language.starts_with("id-")
            || language == "in"
            || language.starts_with("in-")
        {
            return Some(Self::Indonesian);
        }
        if language == "ru" || language == "ru-ru" || language.starts_with("ru-") {
            return Some(Self::Russian);
        }
        None
    }

    pub fn detect_system_supported() -> Option<Self> {
        sys_locale::get_locales().find_map(|tag| Self::from_locale_tag(&tag))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModStatus {
    Active,
    Disabled,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetadataSourceKind {
    Description,
    TextFile,
    Hotkeys,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ExtractedMetadata {
    pub description: Option<String>,
    pub hotkeys: Vec<String>,
    pub discovered_executables: Vec<String>,
    pub readme_path: Option<String>,
    #[serde(default)]
    pub text_sources: Vec<ExtractedMetadataTextSource>,
    #[serde(default)]
    pub requires_rabbitfx: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ExtractedMetadataTextSource {
    pub path: String,
    pub label: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct UserMetadata {
    pub title: Option<String>,
    pub description: Option<String>,
    pub hotkeys: Vec<String>,
    pub notes: String,
    pub folder_path: String,
    pub cover_image: Option<String>,
    pub screenshots: Vec<String>,
    #[serde(default)]
    pub extracted_metadata_source_path: Option<String>,
    #[serde(default)]
    pub selected_metadata_source: Option<MetadataSourceKind>,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub card_thumb_source_kind: Option<String>,
    #[serde(default)]
    pub card_thumb_source_id: Option<String>,
    #[serde(default)]
    pub card_thumb_source_mtime: Option<i64>,
    #[serde(default)]
    pub card_thumb_source_size: Option<u64>,
    #[serde(default)]
    pub card_thumb_generated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub rail_thumb_source_kind: Option<String>,
    #[serde(default)]
    pub rail_thumb_source_id: Option<String>,
    #[serde(default)]
    pub rail_thumb_source_mtime: Option<i64>,
    #[serde(default)]
    pub rail_thumb_source_size: Option<u64>,
    #[serde(default)]
    pub rail_thumb_generated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ModMetadata {
    pub extracted: ExtractedMetadata,
    pub user: UserMetadata,
    pub prompt_for_missing_metadata: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModEntry {
    pub id: String,
    pub game_id: String,
    pub folder_name: String,
    pub root_path: PathBuf,
    pub status: ModStatus,
    pub metadata: ModMetadata,
    pub discovered_tools: Vec<DiscoveredTool>,
    #[serde(default)]
    pub archive_original_path: Option<PathBuf>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub content_mtime: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ini_hash: Option<String>,
    #[serde(default)]
    pub content_size_bytes: u64,
    #[serde(default)]
    pub unsafe_content: bool,
    #[serde(default)]
    pub unsafe_content_auto: bool,
    #[serde(default)]
    pub unsafe_content_preference: UnsafeContentPreference,
    #[serde(default)]
    pub source: Option<ModSourceData>,
    #[serde(default)]
    pub update_state: ModUpdateState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableModState {
    pub id: String,
    pub metadata: ModMetadata,
    #[serde(default)]
    pub source: Option<ModSourceData>,
    #[serde(default)]
    pub unsafe_content: bool,
    #[serde(default)]
    pub unsafe_content_auto: Option<bool>,
    #[serde(default)]
    pub unsafe_content_preference: UnsafeContentPreference,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ModUpdateState {
    #[default]
    Unlinked,
    UpToDate,
    UpdateAvailable,
    CheckSkipped,
    MissingSource,
    ModifiedLocally,
    IgnoringUpdateOnce,
    IgnoringUpdateAlways,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UnsafeContentPreference {
    #[default]
    Auto,
    Yes,
    No,
}

impl UnsafeContentPreference {
    pub fn resolve(self, auto: bool) -> bool {
        match self {
            Self::Auto => auto,
            Self::Yes => true,
            Self::No => false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum BrowseSort {
    #[default]
    Popular,
    RecentUpdated,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SearchSort {
    #[default]
    BestMatch,
    RecentUpdated,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum LibrarySort {
    #[default]
    NameAsc,
    NameDesc,
    DateDesc,
    DateAsc,
    SizeAsc,
    SizeDesc,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum LibraryGroupMode {
    #[default]
    Category,
    Status,
    None,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum LibraryCategoryDisplayMode {
    GroupedSections,
    #[default]
    Folders,
    StatusSections,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ModSourceData {
    pub gamebanana: Option<GameBananaLink>,
    pub snapshot: Option<GameBananaSnapshot>,
    pub raw_profile_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_cached_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub update_check_retry_after: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dismissed_newer_file_ids: Vec<u64>,
    pub file_set: FileSetRecipe,
    pub prefs: UpdatePrefs,
    #[serde(default)]
    pub ignored_update_signature: Option<IgnoredUpdateSignature>,
    #[serde(default)]
    pub ignore_update_always: bool,
    pub history: InstallHistory,
    pub baseline_content_mtime: Option<DateTime<Utc>>,
    pub baseline_ini_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_local_changes: Option<AcceptedLocalChanges>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_thalia_answer: Option<RefusedThaliaAnswer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framework: Option<FrameworkRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untracked_link_baseline: Option<UntrackedLinkBaseline>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported_archive: Option<ImportedArchive>,
}

impl ModSourceData {
    /// Early 1.10.1 builds could mark a framework copy Hestia had installed as "left as
    /// found", which stopped it from ever following newer copies from outfit pages.
    pub fn repair_framework_left_as_found(&mut self) {
        if self.history.installed_at.is_some()
            && let Some(record) = self.framework.as_mut()
        {
            record.left_as_found = false;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ImportedArchive {
    pub md5: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidate_labels: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped_over_recorded_file: Option<FolderStateAfterDrop>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FolderStateAfterDrop {
    pub content_mtime: Option<DateTime<Utc>>,
    pub ini_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UntrackedLinkBaseline {
    pub page_id: u64,
    #[serde(default)]
    pub is_tool: bool,
    #[serde(default)]
    pub current_as_of_page_update_ts: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct FrameworkRecord {
    pub name: String,
    #[serde(default)]
    pub namespaces: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub own_page: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub left_as_found: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<FrameworkPage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub came_from: Option<FrameworkOrigin>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrameworkOrigin {
    pub page_id: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_tool: bool,
}

impl FrameworkRecord {
    pub fn follows_outfit_pages(&self) -> bool {
        !self.own_page && !self.left_as_found
    }

    pub fn page(&self, page_id: u64, is_tool: bool) -> Option<&FrameworkPage> {
        self.pages
            .iter()
            .find(|page| page.page_id == page_id && page.is_tool == is_tool)
    }

    pub fn page_mut(&mut self, page_id: u64, is_tool: bool) -> &mut FrameworkPage {
        let position = self
            .pages
            .iter()
            .position(|page| page.page_id == page_id && page.is_tool == is_tool);
        let position = position.unwrap_or_else(|| {
            self.pages.push(FrameworkPage {
                page_id,
                is_tool,
                ..FrameworkPage::default()
            });
            self.pages.len() - 1
        });
        &mut self.pages[position]
    }

    pub fn copies_in(&self, state: FrameworkCopyState) -> impl Iterator<Item = (&FrameworkPage, &FrameworkCopy)> {
        self.pages.iter().flat_map(move |page| {
            page.copies
                .iter()
                .filter(move |copy| copy.state == state)
                .map(move |copy| (page, copy))
        })
    }

    pub fn installed_copy(&self) -> Option<(&FrameworkPage, &FrameworkCopy)> {
        self.copies_in(FrameworkCopyState::Installed).next()
    }

    pub fn judged_checksum(&self, md5: &str) -> bool {
        self.pages.iter().flat_map(|page| &page.copies).any(|copy| {
            matches!(
                copy.state,
                FrameworkCopyState::Installed | FrameworkCopyState::NotNewer
            ) && copy
                .md5
                .as_deref()
                .is_some_and(|known| !known.is_empty() && known.eq_ignore_ascii_case(md5))
        })
    }

    pub fn retire_installed_copy(&mut self) {
        for page in &mut self.pages {
            for known in &mut page.copies {
                if known.state == FrameworkCopyState::Installed {
                    known.state = FrameworkCopyState::NotNewer;
                }
            }
        }
    }

    pub fn set_installed(&mut self, page_id: u64, is_tool: bool, copy: FrameworkCopy) {
        self.retire_installed_copy();
        self.page_mut(page_id, is_tool).remember(FrameworkCopy {
            state: FrameworkCopyState::Installed,
            ..copy
        });
    }

    pub fn judge_newer_copies_again(&mut self) {
        for page in &mut self.pages {
            for known in &mut page.copies {
                if known.state == FrameworkCopyState::Newer {
                    known.state = FrameworkCopyState::Unjudged;
                }
            }
        }
    }

    pub fn copy_state(&self, page_id: u64, is_tool: bool, file_id: u64) -> Option<FrameworkCopyState> {
        self.page(page_id, is_tool)
            .and_then(|page| page.copy(file_id))
            .map(|copy| copy.state)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct FrameworkPage {
    pub page_id: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_tool: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<FrameworkCopy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_file_ids: Vec<u64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub gone: bool,
}

impl FrameworkPage {
    pub fn copy(&self, file_id: u64) -> Option<&FrameworkCopy> {
        self.copies.iter().find(|copy| copy.file_id == file_id)
    }

    pub fn has_seen(&self, file_id: u64) -> bool {
        self.copy(file_id).is_some() || self.other_file_ids.contains(&file_id)
    }

    pub fn remember(&mut self, copy: FrameworkCopy) {
        self.other_file_ids.retain(|file_id| *file_id != copy.file_id);
        match self
            .copies
            .iter_mut()
            .find(|known| known.file_id == copy.file_id)
        {
            Some(known) => *known = copy,
            None => self.copies.push(copy),
        }
    }

    pub fn remember_other(&mut self, file_id: u64) {
        self.copies.retain(|copy| copy.file_id != file_id);
        if !self.other_file_ids.contains(&file_id) {
            self.other_file_ids.push(file_id);
        }
    }

    pub fn set_state(&mut self, file_id: u64, state: FrameworkCopyState) -> bool {
        match self.copies.iter_mut().find(|copy| copy.file_id == file_id) {
            Some(copy) if copy.state != state => {
                copy.state = state;
                true
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct FrameworkCopy {
    pub file_id: u64,
    #[serde(default)]
    pub file_name: String,
    #[serde(default)]
    pub file_size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
    #[serde(default)]
    pub state: FrameworkCopyState,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
pub enum FrameworkCopyState {
    Installed,
    NotNewer,
    #[default]
    Unjudged,
    AskThalia,
    Undecided,
    Newer,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RefusedThaliaAnswer {
    pub action: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<RefusedThaliaRequiredFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RefusedThaliaRequiredFile {
    pub action: String,
    pub file: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AcceptedLocalChanges {
    pub content_mtime: Option<DateTime<Utc>>,
    pub ini_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct GameBananaLink {
    pub mod_id: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct GameBananaSnapshot {
    pub title: String,
    pub authors: Vec<String>,
    pub version: Option<String>,
    pub publish_ts: Option<i64>,
    pub update_ts: Option<i64>,
    pub description: Option<String>,
    pub preview_urls: Vec<String>,
    pub files: Vec<GameBananaFileMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_history: Option<crate::integrations::gamebanana::UpdateHistory>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<GameBananaCategoryLink>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub super_category_id: Option<u64>,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub is_deleted: bool,
    #[serde(default)]
    pub is_trashed: bool,
    #[serde(default)]
    pub is_withheld: bool,
    #[serde(default)]
    pub unsafe_content: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct GameBananaFileMeta {
    pub file_id: u64,
    pub file_name: String,
    pub file_size: u64,
    pub date_added: i64,
    pub download_count: u64,
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub download_url: Option<String>,
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct FileSetRecipe {
    #[serde(default)]
    pub selected_file_ids: Vec<u64>,
    #[serde(default)]
    pub selected_file_names: Vec<String>,
    #[serde(default)]
    pub selected_files_meta: Vec<TrackedFileMeta>,
    #[serde(default)]
    pub selected_candidate_labels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrackedFileMeta {
    pub file_id: u64,
    pub file_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,
    pub date_added: i64,
    pub version: Option<String>,
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
}

impl PartialEq for TrackedFileMeta {
    fn eq(&self, other: &Self) -> bool {
        self.file_id == other.file_id
            && self.file_name == other.file_name
            && self.date_added == other.date_added
            && self.version == other.version
            && self.archived == other.archived
    }
}

impl Eq for TrackedFileMeta {}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct IgnoredUpdateSignature {
    #[serde(default)]
    pub files: Vec<TrackedFileMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_update_ts: Option<i64>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub prearmed_next_update: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct UpdatePrefs {}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct InstallHistory {
    pub downloaded_at: Option<DateTime<Utc>>,
    pub installed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryFolder {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolEntry {
    pub id: String,
    pub game_id: String,
    pub label: String,
    pub path: PathBuf,
    #[serde(default)]
    pub relative_path: Option<PathBuf>,
    #[serde(default)]
    pub launch_args: String,
    #[serde(default)]
    pub source_mod_id: Option<String>,
    #[serde(default)]
    pub auto_detected: bool,
    #[serde(default)]
    pub show_in_titlebar: bool,
    #[serde(default)]
    pub window_order: i32,
    #[serde(default)]
    pub titlebar_order: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveredTool {
    pub label: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationLogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct ImportCandidate {
    pub label: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub enum ImportSource {
    Folder(PathBuf),
    Archive(PathBuf),
}

#[derive(Debug, Clone)]
pub struct ImportInspection {
    pub game_id: String,
    pub candidates: Vec<ImportCandidate>,
    #[allow(dead_code)]
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictChoice {
    Replace,
    Merge,
    KeepBoth,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchBehavior {
    DoNothing,
    Minimize,
    Exit,
}

impl Default for LaunchBehavior {
    fn default() -> Self {
        Self::DoNothing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OneClickArrival {
    #[default]
    BringToFront,
    StayWhereItIs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AfterInstallBehavior {
    DoNothing,
    AddToSelection,
    OpenModDetail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModInstallState {
    Enabled,
    Disabled,
    Auto,
}

impl Default for ModInstallState {
    fn default() -> Self {
        Self::Auto
    }
}

impl ModInstallState {
    pub fn staged_status(self) -> ModStatus {
        match self {
            Self::Enabled => ModStatus::Active,
            Self::Disabled | Self::Auto => ModStatus::Disabled,
        }
    }

    pub fn resolve_auto(
        category_id: Option<&str>,
        category_has_active: bool,
        first_candidate: bool,
    ) -> ModStatus {
        if category_id.is_none() || category_has_active || !first_candidate {
            ModStatus::Disabled
        } else {
            ModStatus::Active
        }
    }
}

impl Default for AfterInstallBehavior {
    fn default() -> Self {
        Self::DoNothing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnsafeContentMode {
    HideNoCounter,
    #[serde(alias = "Hide")]
    HideShowCounter,
    Censor,
    Show,
}

impl Default for UnsafeContentMode {
    fn default() -> Self {
        Self::HideShowCounter
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CacheSizeTier {
    Gb2,
    Gb4,
    Gb8,
    Gb16,
}

impl CacheSizeTier {
    pub fn bytes(self) -> u64 {
        match self {
            Self::Gb2 => 2 * 1024 * 1024 * 1024,
            Self::Gb4 => 4 * 1024 * 1024 * 1024,
            Self::Gb8 => 8 * 1024 * 1024 * 1024,
            Self::Gb16 => 16 * 1024 * 1024 * 1024,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Gb2 => "2 GB",
            Self::Gb4 => "4 GB",
            Self::Gb8 => "8 GB",
            Self::Gb16 => "16 GB",
        }
    }
}

impl Default for CacheSizeTier {
    fn default() -> Self {
        Self::Gb4
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct OverlayHotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayHotkeyProblem {
    NotAllowed,
    Reserved,
}

const VK_F1: u8 = 0x70;
const VK_F4: u8 = 0x73;
const VK_F10: u8 = 0x79;
const VK_F12: u8 = 0x7B;

impl OverlayHotkey {
    pub const DEFAULT: Self = Self {
        ctrl: false,
        alt: true,
        shift: false,
        key: b'H',
    };

    const RESERVED_KEYS: [u8; 12] = [
        b'W', b'A', b'S', b'D', b'Q', b'E', b'Z', b'C', b'X', b'R', b'F', VK_F10,
    ];

    const GLOBAL_CTRL_KEYS: [u8; 14] = [
        b'B', b'G', b'H', b'I', b'J', b'K', b'L', b'N', b'O', b'P', b'T', b'U', b'V', b'Y',
    ];

    fn is_global_ctrl_key(key: u8) -> bool {
        Self::GLOBAL_CTRL_KEYS.contains(&key) || key.is_ascii_digit()
    }

    pub fn new(ctrl: bool, alt: bool, shift: bool, key: u8) -> Result<Self, OverlayHotkeyProblem> {
        if !(ctrl || alt) || Self::key_label(key).is_none() {
            return Err(OverlayHotkeyProblem::NotAllowed);
        }
        if Self::RESERVED_KEYS.contains(&key)
            || (alt && key == VK_F4)
            || (ctrl && !alt && Self::is_global_ctrl_key(key))
        {
            return Err(OverlayHotkeyProblem::Reserved);
        }
        Ok(Self {
            ctrl,
            alt,
            shift,
            key,
        })
    }

    pub fn parse(name: &str) -> Option<Self> {
        let (mut ctrl, mut alt, mut shift, mut key) = (false, false, false, None);
        for part in name.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                _ if key.is_none() => key = Some(Self::key_code(part)?),
                _ => return None,
            }
        }
        Self::new(ctrl, alt, shift, key?).ok()
    }

    pub fn key_code(name: &str) -> Option<u8> {
        let name = name.to_ascii_uppercase();
        match name.as_bytes() {
            &[byte] if byte.is_ascii_uppercase() || byte.is_ascii_digit() => Some(byte),
            [b'F', number @ ..] if !number.is_empty() => {
                let number: u8 = std::str::from_utf8(number).ok()?.parse().ok()?;
                (1..=12).contains(&number).then(|| VK_F1 + number - 1)
            }
            _ => None,
        }
    }

    fn key_label(key: u8) -> Option<String> {
        match key {
            b'A'..=b'Z' | b'0'..=b'9' => Some(char::from(key).to_string()),
            VK_F1..=VK_F12 => Some(format!("F{}", key - VK_F1 + 1)),
            _ => None,
        }
    }

    pub fn parts(self) -> Vec<String> {
        let mut parts: Vec<String> = [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
        ]
        .into_iter()
        .filter(|&(held, _)| held)
        .map(|(_, name)| name.to_owned())
        .collect();
        parts.extend(Self::key_label(self.key));
        parts
    }

    pub fn label(self) -> String {
        self.parts().join("+")
    }
}

impl Default for OverlayHotkey {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<String> for OverlayHotkey {
    fn from(name: String) -> Self {
        Self::parse(&name).unwrap_or_default()
    }
}

impl From<OverlayHotkey> for String {
    fn from(hotkey: OverlayHotkey) -> Self {
        hotkey.label()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceSize {
    Small,
    Normal,
    Large,
}

impl InterfaceSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Normal, Self::Large];

    pub const ZOOM_RANGE: std::ops::RangeInclusive<f32> = 0.5..=2.0;

    pub fn zoom(self) -> f32 {
        match self {
            Self::Small => 0.7,
            Self::Normal => 1.0,
            Self::Large => 1.3,
        }
    }

    pub fn snap_zoom(zoom: f32) -> f32 {
        if !zoom.is_finite() {
            return Self::Normal.zoom();
        }
        ((zoom * 10.0).round() / 10.0).clamp(*Self::ZOOM_RANGE.start(), *Self::ZOOM_RANGE.end())
    }

    pub fn at_zoom(zoom: f32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|size| (size.zoom() - zoom).abs() < 0.01)
    }
}

#[cfg(test)]
mod overlay_hotkey_tests {
    use super::{OverlayHotkey, OverlayHotkeyProblem};

    #[test]
    fn three_zoom_steps_reach_the_next_named_size() {
        use super::InterfaceSize;

        let steps = |step: f32| {
            let mut zoom = InterfaceSize::Normal.zoom();
            (0..3)
                .map(|_| {
                    zoom = InterfaceSize::snap_zoom(zoom + step);
                    InterfaceSize::at_zoom(zoom)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(steps(0.1), [None, None, Some(InterfaceSize::Large)]);
        assert_eq!(steps(-0.1), [None, None, Some(InterfaceSize::Small)]);
        assert_eq!(InterfaceSize::snap_zoom(9.0), 2.0);
        assert_eq!(InterfaceSize::snap_zoom(f32::NAN), 1.0);
    }

    #[test]
    fn names_read_back_as_the_same_key() {
        for name in ["Alt+H", "Ctrl+M", "Ctrl+Alt+Shift+7", "Alt+F5", "Ctrl+F12"] {
            assert_eq!(OverlayHotkey::parse(name).unwrap().label(), name);
        }
        assert_eq!(
            OverlayHotkey::parse(" shift + alt + j ").unwrap().label(),
            "Alt+Shift+J"
        );
        let saved = serde_json::to_string(&OverlayHotkey::parse("Ctrl+M").unwrap()).unwrap();
        assert_eq!(saved, "\"Ctrl+M\"");
    }

    #[test]
    fn keys_it_does_not_allow_read_as_alt_h() {
        for name in [
            "H",
            "Shift+H",
            "Alt+Space",
            "Alt+F4",
            "Ctrl+F",
            "Ctrl+K",
            "Alt+W",
            "Alt+F10",
            "Alt+H+J",
            "",
        ] {
            assert!(OverlayHotkey::parse(name).is_none(), "{name}");
            assert_eq!(
                serde_json::from_str::<OverlayHotkey>(&format!("\"{name}\"")).unwrap(),
                OverlayHotkey::DEFAULT
            );
        }
    }

    #[test]
    fn problems_say_why() {
        assert_eq!(
            OverlayHotkey::new(false, false, true, b'H'),
            Err(OverlayHotkeyProblem::NotAllowed)
        );
        assert_eq!(
            OverlayHotkey::new(true, false, false, b'Q'),
            Err(OverlayHotkeyProblem::Reserved)
        );
        assert!(OverlayHotkey::new(true, false, false, 0x73).is_ok());
    }

    #[test]
    fn global_ctrl_shortcuts_are_reserved_without_alt() {
        for key in [
            b'B', b'G', b'H', b'I', b'J', b'K', b'L', b'N', b'O', b'P', b'T', b'U', b'V', b'Y',
        ] {
            assert_eq!(
                OverlayHotkey::new(true, false, false, key),
                Err(OverlayHotkeyProblem::Reserved)
            );
            assert_eq!(
                OverlayHotkey::new(true, false, true, key),
                Err(OverlayHotkeyProblem::Reserved)
            );
        }
        for key in b'0'..=b'9' {
            assert_eq!(
                OverlayHotkey::new(true, false, false, key),
                Err(OverlayHotkeyProblem::Reserved)
            );
        }
        assert!(OverlayHotkey::new(true, true, false, b'K').is_ok());
        assert!(OverlayHotkey::new(true, false, false, b'M').is_ok());
        assert!(OverlayHotkey::new(true, false, false, super::VK_F12).is_ok());
    }

    #[test]
    fn invalid_global_ctrl_hotkeys_parse_and_deserialize_to_default() {
        for name in ["Ctrl+K", "Ctrl+Shift+V", "Ctrl+9"] {
            assert!(OverlayHotkey::parse(name).is_none(), "{name}");
            assert_eq!(
                serde_json::from_str::<OverlayHotkey>(&format!("\"{name}\"")).unwrap(),
                OverlayHotkey::DEFAULT
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuChoice {
    Integrated,
    Dedicated,
}

/// The `Dx12`/`Vulkan` variants are retained for backward compatibility with
/// configs written before the per-GPU split; they behave like `Auto`'s GPU
/// choice (match the display) for their fixed API. New selections always name a
/// GPU, so all automatic behavior lives in `Auto`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RendererPreference {
    Auto,
    Dx12,
    Vulkan,
    Metal,
    OpenGl,
    Dx12Integrated,
    Dx12Dedicated,
    VulkanIntegrated,
    VulkanDedicated,
}

impl RendererPreference {
    pub fn api_label(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::Dx12 | Self::Dx12Integrated | Self::Dx12Dedicated => Some("DirectX 12"),
            Self::Vulkan | Self::VulkanIntegrated | Self::VulkanDedicated => Some("Vulkan"),
            Self::Metal => Some("Metal"),
            Self::OpenGl => Some("OpenGL"),
        }
    }

    pub fn gpu_choice(self) -> Option<GpuChoice> {
        match self {
            Self::Dx12Integrated | Self::VulkanIntegrated => Some(GpuChoice::Integrated),
            Self::Dx12Dedicated | Self::VulkanDedicated => Some(GpuChoice::Dedicated),
            _ => None,
        }
    }

    pub fn valid_on_current_platform(self) -> bool {
        match self {
            Self::Auto | Self::OpenGl => true,
            Self::Dx12 | Self::Dx12Integrated | Self::Dx12Dedicated => cfg!(windows),
            Self::Vulkan | Self::VulkanIntegrated | Self::VulkanDedicated => {
                cfg!(any(windows, target_os = "linux"))
            }
            Self::Metal => cfg!(target_os = "macos"),
        }
    }
}

impl Default for RendererPreference {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverlayCharacterLayout {
    #[default]
    Carousel,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TasksLayout {
    Sections,
    Tabbed,
    SingleList,
}

impl Default for TasksLayout {
    fn default() -> Self {
        Self::Sections
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TasksOrder {
    OldestFirst,
    NewestFirst,
}

impl Default for TasksOrder {
    fn default() -> Self {
        Self::OldestFirst
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskKind {
    Install,
    Download,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Queued,
    Installing,
    Downloading,
    Canceling,
    Completed,
    Failed,
    Canceled,
}

impl TaskStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Canceled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskEntry {
    pub id: u64,
    pub kind: TaskKind,
    pub status: TaskStatus,
    pub title: String,
    pub game_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub total_size: Option<u64>,
    #[serde(default)]
    pub unsafe_content: bool,
    #[serde(default)]
    pub retry_payload: Option<TaskRetryPayload>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskRetryPayload {
    BrowseDownload(BrowseDownloadTaskPayload),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowseDownloadTaskPayload {
    pub game_id: String,
    pub mod_id: u64,
    pub file: BrowseDownloadTaskFile,
    #[serde(default)]
    pub selected_files: Vec<BrowseDownloadTaskFile>,
    #[serde(default)]
    pub unsafe_content: bool,
    #[serde(default)]
    pub update_folder_name: Option<String>,
    #[serde(default)]
    pub update_target_mod_id: Option<String>,
    #[serde(default)]
    pub install_state: ModInstallState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_disabled: Option<bool>,
    #[serde(default)]
    pub preserve_existing_state: bool,
    #[serde(default, alias = "post_install_rename_to")]
    pub folder_name_after_update: Option<String>,
    #[serde(default)]
    pub profile_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_cached_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_tool: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explicit_resolution: Option<ImportResolution>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub thalia_bundle: bool,
}

impl BrowseDownloadTaskPayload {
    /// Resolve task records written before `ModInstallState` existed.  Those
    /// records represented an explicit choice, so `false` means Enabled and
    /// `true` means Disabled rather than inheriting the new Auto default.
    pub fn effective_install_state(&self) -> ModInstallState {
        match self.install_disabled {
            Some(true) => ModInstallState::Disabled,
            Some(false) => ModInstallState::Enabled,
            None => self.install_state,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowseDownloadTaskFile {
    pub id: u64,
    pub file_name: String,
    pub file_size: u64,
    pub date_added: i64,
    #[serde(default)]
    pub download_count: u64,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub is_archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportResolution {
    Ask,
    Replace,
    Merge,
    KeepBoth,
}

impl Default for ImportResolution {
    fn default() -> Self {
        Self::Ask
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeleteBehavior {
    RecycleBin,
    Permanent,
}

impl Default for DeleteBehavior {
    fn default() -> Self {
        Self::RecycleBin
    }
}

pub fn default_mods_path(xxmi_code: &str) -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("XXMI Launcher")
            .join(xxmi_code)
            .join("Mods"),
    )
}

pub fn default_modded_exe_candidates(_game_id: &str) -> Vec<PathBuf> {
    let roots = common_roots();
    build_candidates(&roots, xxmi_launcher_rels())
}

pub fn registry_modded_exe_candidates() -> Vec<PathBuf> {
    let roots = registry_game_install_roots("xxmi-launcher");
    build_candidates(&roots, xxmi_launcher_rels())
}

pub fn shortcut_modded_exe_candidates() -> Vec<PathBuf> {
    xxmi_shortcut_paths()
        .into_iter()
        .filter_map(|path| resolve_shortcut_target(&path))
        .filter(|path| path.is_file())
        .collect()
}

fn xxmi_launcher_rels() -> &'static [&'static str] {
    &[
        "Resources\\Bin\\XXMI Launcher.exe",
        "Resources\\Bin\\XXMI-Launcher.exe",
        "XXMI Launcher.exe",
        "XXMI-Launcher.exe",
        "XXMI Launcher\\Resources\\Bin\\XXMI Launcher.exe",
        "XXMI Launcher\\Resources\\Bin\\XXMI-Launcher.exe",
        "XXMI Launcher\\XXMI Launcher.exe",
        "XXMI Launcher\\XXMI-Launcher.exe",
    ]
}

pub fn default_mods_path_from_launcher(launcher_exe: &Path, xxmi_code: &str) -> Option<PathBuf> {
    let launcher_dir = launcher_exe.parent()?;
    let root = if launcher_dir
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("Bin"))
        && launcher_dir
            .parent()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("Resources"))
    {
        launcher_dir.parent()?.parent()?
    } else {
        launcher_dir
    };
    Some(root.join(xxmi_code).join("Mods"))
}

pub fn default_unreal_pak_mods_path_from_exe(game_id: &str, game_exe: &Path) -> Option<PathBuf> {
    match game_id {
        "nte" => default_nte_pak_mods_path_from_exe(game_exe),
        _ => None,
    }
}

pub fn default_unreal_bypasser_paths_from_exe(game_id: &str, game_exe: &Path) -> Vec<PathBuf> {
    match game_id {
        "nte" => default_nte_bypasser_paths_from_exe(game_exe),
        _ => Vec::new(),
    }
}

fn default_nte_pak_mods_path_from_exe(game_exe: &Path) -> Option<PathBuf> {
    for ancestor in game_exe.ancestors() {
        if ancestor
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("HT"))
        {
            return Some(ancestor.join("Content").join("Paks").join("~mods"));
        }
    }

    let root = game_exe
        .ancestors()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("Neverness To Everness"))
        })
        .or_else(|| {
            game_exe.parent().and_then(|parent| {
                parent
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case("NTEGlobal"))
                    .then(|| parent.parent())
                    .flatten()
            })
        })
        .or_else(|| game_exe.parent())?;
    Some(
        root.join("Client")
            .join("WindowsNoEditor")
            .join("HT")
            .join("Content")
            .join("Paks")
            .join("~mods"),
    )
}

fn default_nte_bypasser_paths_from_exe(game_exe: &Path) -> Vec<PathBuf> {
    let Some(pak_mods) = default_nte_pak_mods_path_from_exe(game_exe) else {
        return Vec::new();
    };
    let Some(ht_root) = pak_mods
        .parent()
        .and_then(|path| path.parent())
        .and_then(|path| path.parent())
    else {
        return Vec::new();
    };
    let dir = ht_root.join("Binaries").join("Win64");
    vec![
        dir.join("AyakaNTEModLoader.asi"),
        dir.join("UniversalSigBypasser.asi"),
    ]
}

pub fn path_allows_dir_creation(path: &Path) -> bool {
    for ancestor in path.ancestors() {
        if ancestor.is_dir() {
            return dir_allows_creation(ancestor);
        }
    }
    false
}

#[cfg(windows)]
fn dir_allows_creation(dir: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_ADD_FILE: u32 = 0x0002;
    const FILE_ADD_SUBDIRECTORY: u32 = 0x0004;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    std::fs::OpenOptions::new()
        .access_mode(FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(dir)
        .is_ok()
}

#[cfg(not(windows))]
fn dir_allows_creation(_dir: &Path) -> bool {
    true
}

pub fn xxmi_launcher_file_names() -> &'static [&'static str] {
    &["XXMI Launcher.exe", "XXMI-Launcher.exe"]
}

pub fn default_vanilla_exe_candidates(game_id: &str) -> Vec<PathBuf> {
    let roots = common_roots();
    build_candidates(&roots, vanilla_exe_rels(game_id))
}

pub fn registry_vanilla_exe_candidates(game_id: &str) -> Vec<PathBuf> {
    let roots = registry_game_install_roots(game_id);
    build_candidates(&roots, vanilla_exe_rels(game_id))
}

fn vanilla_exe_rels(game_id: &str) -> &'static [&'static str] {
    match game_id {
        "wuwa" => &[
            "Steam\\steamapps\\common\\Wuthering Waves\\Wuthering Waves.exe",
            "Wuthering Waves.exe",
            "Wuthering Waves\\Wuthering Waves.exe",
            "Wuthering Waves Game\\WutheringWaves.exe",
            "Wuthering Waves Game\\Wuthering Waves.exe",
            "Wuthering Waves\\Wuthering Waves Game\\WutheringWaves.exe",
            "Wuthering Waves\\Wuthering Waves Game\\Wuthering Waves.exe",
            "Client\\Binaries\\Win64\\WutheringWaves.exe",
            "Wuthering Waves\\Client\\Binaries\\Win64\\WutheringWaves.exe",
        ],
        "zzz" => &[
            "ZenlessZoneZero.exe",
            "Zenless Zone Zero Game\\ZenlessZoneZero.exe",
            "ZenlessZoneZero Game\\ZenlessZoneZero.exe",
            "HoYoPlay\\games\\Zenless Zone Zero\\Zenless Zone Zero Game\\ZenlessZoneZero.exe",
            "HoYoPlay\\games\\Zenless Zone Zero\\ZenlessZoneZero Game\\ZenlessZoneZero.exe",
            "Zenless Zone Zero\\Zenless Zone Zero Game\\ZenlessZoneZero.exe",
            "Zenless Zone Zero\\ZenlessZoneZero Game\\ZenlessZoneZero.exe",
            "Zenless Zone Zero\\ZenlessZoneZero.exe",
            "ZenlessZoneZero\\ZenlessZoneZero Game\\ZenlessZoneZero.exe",
            "ZenlessZoneZero\\ZenlessZoneZero.exe",
        ],
        "endfield" => &[
            "Endfield.exe",
            "EndField Game\\Endfield.exe",
            "Arknights Endfield Game\\Endfield.exe",
            "GRYPHLINK\\games\\EndField Game\\Endfield.exe",
            "Arknights Endfield\\Arknights Endfield Game\\Endfield.exe",
            "Arknights Endfield\\ArknightsEndfield.exe",
        ],
        "starrail" => &[
            "StarRail.exe",
            "Games\\StarRail.exe",
            "Star Rail Games\\StarRail.exe",
            "HoYoPlay\\games\\Honkai Star Rail\\Games\\StarRail.exe",
            "HoYoPlay\\games\\Honkai Star Rail\\Star Rail Games\\StarRail.exe",
            "Honkai Star Rail\\Games\\StarRail.exe",
            "Honkai Star Rail\\Star Rail Games\\StarRail.exe",
            "Honkai Star Rail\\StarRail.exe",
            "Star Rail\\Games\\StarRail.exe",
            "Star Rail\\Star Rail Games\\StarRail.exe",
            "Star Rail\\StarRail.exe",
        ],
        "genshin" => &[
            "GenshinImpact.exe",
            "YuanShen.exe",
            "Genshin Impact Game\\GenshinImpact.exe",
            "Genshin Impact Game\\YuanShen.exe",
            "Genshin Impact\\Genshin Impact Game\\GenshinImpact.exe",
            "Genshin Impact\\Genshin Impact Game\\YuanShen.exe",
            "HoYoPlay\\games\\Genshin Impact\\Genshin Impact Game\\GenshinImpact.exe",
            "HoYoPlay\\games\\Genshin Impact\\Genshin Impact Game\\YuanShen.exe",
            "HoYo\\games\\Genshin Impact\\Genshin Impact Game\\GenshinImpact.exe",
            "miHoYo\\Genshin Impact\\Genshin Impact Game\\GenshinImpact.exe",
        ],
        "honkai-impact" => &[
            "BH3.exe",
            "HonkaiImpact3.exe",
            "Games\\BH3.exe",
            "Games\\HonkaiImpact3.exe",
            "Honkai Impact 3rd game\\BH3.exe",
            "Honkai Impact 3rd game\\HonkaiImpact3.exe",
            "HoYoPlay\\games\\Honkai Impact 3rd\\Games\\BH3.exe",
            "HoYoPlay\\games\\Honkai Impact 3rd\\Honkai Impact 3rd game\\BH3.exe",
            "Honkai Impact 3rd\\Games\\BH3.exe",
            "Honkai Impact 3rd\\Honkai Impact 3rd game\\BH3.exe",
            "Honkai Impact 3rd\\BH3.exe",
            "Honkai Impact 3rd\\Games\\HonkaiImpact3.exe",
            "Honkai Impact 3rd\\Honkai Impact 3rd game\\HonkaiImpact3.exe",
            "Honkai Impact 3rd\\HonkaiImpact3.exe",
        ],
        "nte" => &[
            "NevernessToEverness.exe",
            "Neverness To Everness.exe",
            "NTE.exe",
            "NTEGame.exe",
            "NTEGlobalGame.exe",
            "NTEGlobalLauncher.exe",
            "HT.exe",
            "HT-Win64-Shipping.exe",
            "HTGame.exe",
            "NevernessToEverness\\NevernessToEverness.exe",
            "Neverness To Everness\\Neverness To Everness.exe",
            "NevernessToEverness\\NTE.exe",
            "Neverness To Everness\\NTE.exe",
            "NevernessToEverness\\NTEGame.exe",
            "Neverness To Everness\\NTEGame.exe",
            "NevernessToEverness\\NTEGlobalGame.exe",
            "Neverness To Everness\\NTEGlobalGame.exe",
            "NevernessToEverness\\NTEGlobalLauncher.exe",
            "Neverness To Everness\\NTEGlobalLauncher.exe",
            "NevernessToEverness\\NTEGlobal\\NTEGame.exe",
            "Neverness To Everness\\NTEGlobal\\NTEGame.exe",
            "NevernessToEverness\\NTEGlobal\\NTEGlobalGame.exe",
            "Neverness To Everness\\NTEGlobal\\NTEGlobalGame.exe",
            "NevernessToEverness\\NTEGlobal\\NTEGlobalLauncher.exe",
            "Neverness To Everness\\NTEGlobal\\NTEGlobalLauncher.exe",
            "NTEGlobal\\NTEGlobalGame.exe",
            "NTEGlobal\\NTEGlobalLauncher.exe",
            "Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HT-Win64-Shipping.exe",
            "Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HTGame.exe",
            "Neverness To Everness\\Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HT-Win64-Shipping.exe",
            "Neverness To Everness\\Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HTGame.exe",
            "NevernessToEverness\\Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HT-Win64-Shipping.exe",
            "NevernessToEverness\\Client\\WindowsNoEditor\\HT\\Binaries\\Win64\\HTGame.exe",
            "HT\\Binaries\\Win64\\HT-Win64-Shipping.exe",
            "HT\\Binaries\\Win64\\HTGame.exe",
        ],
        _ => &[],
    }
}

pub fn vanilla_exe_file_names(game_id: &str) -> Vec<&'static str> {
    let rels = vanilla_exe_rels(game_id);
    let mut names = Vec::with_capacity(rels.len());
    for rel in rels {
        let Some(name) = Path::new(rel).file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn common_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for key in [
        "PROGRAMFILES",
        "PROGRAMFILES(X86)",
        "LOCALAPPDATA",
        "APPDATA",
    ] {
        if let Some(value) = env::var_os(key) {
            roots.push(PathBuf::from(value));
        }
    }
    roots.extend(steam_library_common_roots());
    roots.extend(epic_install_roots());
    roots.push(PathBuf::from("C:\\Games"));
    roots.push(PathBuf::from("D:\\Games"));
    roots.sort();
    roots.dedup();
    roots
}

fn steam_library_common_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for steam_root in steam_install_roots() {
        let library_file = steam_root.join("steamapps").join("libraryfolders.vdf");
        let Ok(raw) = fs::read_to_string(&library_file) else {
            continue;
        };
        for library_root in parse_steam_library_roots(&raw) {
            let common = library_root.join("steamapps").join("common");
            if common.is_dir() {
                roots.push(common);
            }
        }
    }
    roots
}

fn steam_install_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for key in ["PROGRAMFILES(X86)", "PROGRAMFILES"] {
        if let Some(value) = env::var_os(key) {
            roots.push(PathBuf::from(value).join("Steam"));
        }
    }
    roots
}

fn parse_steam_library_roots(raw: &str) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("\"path\"") {
            continue;
        }
        let value = trimmed.trim_start_matches("\"path\"").trim_start();
        let Some(value) = value.strip_prefix('"') else {
            continue;
        };
        let Some(end) = value.find('"') else {
            continue;
        };
        let root = PathBuf::from(value[..end].replace("\\\\", "\\"));
        if root.is_dir() {
            roots.push(root);
        }
    }
    roots
}

fn epic_install_roots() -> Vec<PathBuf> {
    let program_data = env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\ProgramData"));
    let mut roots = Vec::new();

    let manifest_dir = program_data
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
    if let Ok(entries) = fs::read_dir(manifest_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("item") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(path) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
                continue;
            };
            if let Some(install_location) = value
                .get("InstallLocation")
                .and_then(|value| value.as_str())
            {
                push_install_root(&mut roots, PathBuf::from(install_location));
            }
        }
    }

    let launcher_installed = program_data
        .join("Epic")
        .join("UnrealEngineLauncher")
        .join("LauncherInstalled.dat");
    if let Ok(raw) = fs::read_to_string(launcher_installed) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(installs) = value
                .get("InstallationList")
                .and_then(|value| value.as_array())
            {
                for install in installs {
                    if let Some(install_location) = install
                        .get("InstallLocation")
                        .and_then(|value| value.as_str())
                    {
                        push_install_root(&mut roots, PathBuf::from(install_location));
                    }
                }
            }
        }
    }

    roots.sort();
    roots.dedup();
    roots
}

fn push_install_root(roots: &mut Vec<PathBuf>, root: PathBuf) {
    if !root.is_dir() {
        return;
    }
    if let Some(parent) = root.parent().filter(|parent| parent.is_dir()) {
        roots.push(parent.to_path_buf());
    }
    roots.push(root);
}

fn xxmi_shortcut_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(appdata) = env::var_os("APPDATA") {
        let appdata = PathBuf::from(appdata);
        paths.push(appdata.join("XXMI Launcher").join("XXMI Launcher.lnk"));
        paths.push(
            appdata
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("XXMI Launcher.lnk"),
        );
        paths.push(
            appdata
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("XXMI Launcher")
                .join("XXMI Launcher.lnk"),
        );
    }
    if let Some(programdata) = env::var_os("PROGRAMDATA") {
        paths.push(
            PathBuf::from(programdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("XXMI Launcher.lnk"),
        );
    }
    if let Some(profile) = env::var_os("USERPROFILE") {
        paths.push(
            PathBuf::from(profile)
                .join("Desktop")
                .join("XXMI Launcher.lnk"),
        );
    }
    paths.push(PathBuf::from(
        "C:\\Users\\Public\\Desktop\\XXMI Launcher.lnk",
    ));
    paths.sort();
    paths.dedup();
    paths
}

#[cfg(windows)]
fn resolve_shortcut_target(path: &PathBuf) -> Option<PathBuf> {
    use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize, IPersistFile, STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, SLGP_UNCPRIORITY, ShellLink};
    use windows::core::{Interface, PCWSTR};

    struct ComApartment(bool);
    impl Drop for ComApartment {
        fn drop(&mut self) {
            if self.0 {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }

    fn wide_null(value: &PathBuf) -> Vec<u16> {
        value
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    #[cfg(windows)]
    use std::os::windows::ffi::OsStrExt;

    if !path.is_file() {
        return None;
    }

    let com_initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().is_ok() };
    let _apartment = ComApartment(com_initialized);
    let shell_link: IShellLinkW =
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()? };
    let persist_file: IPersistFile = shell_link.cast().ok()?;
    let shortcut_path = wide_null(path);
    unsafe {
        persist_file
            .Load(PCWSTR(shortcut_path.as_ptr()), STGM_READ)
            .ok()?;
    }

    let mut target = [0u16; 32768];
    let mut find_data = WIN32_FIND_DATAW::default();
    unsafe {
        shell_link
            .GetPath(&mut target, &mut find_data, SLGP_UNCPRIORITY.0 as u32)
            .ok()?;
    }
    let end = target
        .iter()
        .position(|ch| *ch == 0)
        .unwrap_or(target.len());
    if end == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&target[..end])))
}

#[cfg(not(windows))]
fn resolve_shortcut_target(_path: &PathBuf) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn registry_game_install_roots(game_id: &str) -> Vec<PathBuf> {
    use windows::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
        RegQueryValueExW,
    };
    use windows::core::{PCWSTR, PWSTR};

    fn wide_null(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn registry_string_value(key: HKEY, name: &str) -> Option<String> {
        let name = wide_null(name);
        let mut value_type = Default::default();
        let mut byte_len = 0u32;
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(name.as_ptr()),
                None,
                Some(&mut value_type),
                None,
                Some(&mut byte_len),
            )
        };
        if status != ERROR_SUCCESS || byte_len == 0 {
            return None;
        }
        if value_type != REG_SZ && value_type != REG_EXPAND_SZ {
            return None;
        }

        let mut bytes = vec![0u8; byte_len as usize];
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(name.as_ptr()),
                None,
                Some(&mut value_type),
                Some(bytes.as_mut_ptr()),
                Some(&mut byte_len),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }

        bytes.truncate(byte_len as usize);
        let chars: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .take_while(|ch| *ch != 0)
            .collect();
        let value = String::from_utf16_lossy(&chars);
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    }

    fn display_icon_root(value: &str) -> Option<PathBuf> {
        let value = value.trim();
        let executable = if let Some(rest) = value.strip_prefix('"') {
            let end = rest.find('"')?;
            &rest[..end]
        } else {
            value.split(',').next().unwrap_or(value).trim()
        };
        let path = PathBuf::from(executable);
        path.parent()
            .filter(|parent| parent.is_dir())
            .map(|parent| parent.to_path_buf())
    }

    fn collect_from_uninstall_key(
        roots: &mut Vec<PathBuf>,
        hive: HKEY,
        view: REG_SAM_FLAGS,
        needles: &[&str],
        word_needles: &[&str],
    ) {
        let uninstall_key = wide_null("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall");
        let mut key = HKEY::default();
        let status = unsafe {
            RegOpenKeyExW(
                hive,
                PCWSTR(uninstall_key.as_ptr()),
                Some(0),
                KEY_READ | view,
                &mut key,
            )
        };
        if status != ERROR_SUCCESS {
            return;
        }

        let mut index = 0u32;
        loop {
            let mut name = [0u16; 256];
            let mut name_len = name.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    key,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut name_len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            index += 1;
            if status != ERROR_SUCCESS {
                continue;
            }

            let mut subkey = HKEY::default();
            let status = unsafe {
                RegOpenKeyExW(
                    key,
                    PCWSTR(name.as_ptr()),
                    Some(0),
                    KEY_READ | view,
                    &mut subkey,
                )
            };
            if status != ERROR_SUCCESS {
                continue;
            }

            let display_name = registry_string_value(subkey, "DisplayName");
            if display_name
                .as_deref()
                .is_some_and(|name| display_name_matches(name, needles, word_needles))
            {
                if let Some(install_location) = registry_string_value(subkey, "InstallLocation") {
                    push_install_root(roots, PathBuf::from(install_location));
                }
                if let Some(display_icon) = registry_string_value(subkey, "DisplayIcon") {
                    if let Some(root) = display_icon_root(&display_icon) {
                        push_install_root(roots, root);
                    }
                }
            }
            unsafe {
                let _ = RegCloseKey(subkey);
            }
        }
        unsafe {
            let _ = RegCloseKey(key);
        }
    }

    let needles: &[&str] = match game_id {
        "wuwa" => &["wuthering waves"],
        "zzz" => &["zenless zone zero", "zenlesszonezero"],
        "endfield" => &["arknights endfield", "arknights: endfield", "endfield"],
        "starrail" => &["honkai: star rail", "honkai star rail", "star rail"],
        "genshin" => &["genshin impact"],
        "honkai-impact" => &["honkai impact 3rd", "honkai impact"],
        "nte" => &["neverness to everness", "nevernesstoeverness", "异环"],
        "xxmi-launcher" => &["xxmi launcher"],
        _ => &[],
    };
    let word_needles: &[&str] = match game_id {
        "nte" => &["nte"],
        _ => &[],
    };
    if needles.is_empty() && word_needles.is_empty() {
        return Vec::new();
    }

    let mut roots = Vec::new();
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            collect_from_uninstall_key(&mut roots, hive, view, needles, word_needles);
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

#[cfg(not(windows))]
fn registry_game_install_roots(_game_id: &str) -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(any(windows, test))]
fn display_name_matches(display_name: &str, needles: &[&str], word_needles: &[&str]) -> bool {
    let display_name = display_name.to_ascii_lowercase();
    needles.iter().any(|needle| display_name.contains(needle))
        || display_name
            .split(|ch: char| !ch.is_alphanumeric())
            .any(|word| word_needles.contains(&word))
}

fn build_candidates(roots: &[PathBuf], rels: &[&str]) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for root in roots {
        for rel in rels {
            paths.push(root.join(rel));
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

pub fn seeded_games() -> Vec<GameInstall> {
    [
        ("wuwa", "Wuthering Waves", GameBackend::Xxmi, "WWMI"),
        ("zzz", "Zenless Zone Zero", GameBackend::Xxmi, "ZZMI"),
        ("endfield", "Arknights Endfield", GameBackend::Xxmi, "EFMI"),
        ("starrail", "Honkai Star Rail", GameBackend::Xxmi, "SRMI"),
        ("genshin", "Genshin Impact", GameBackend::Xxmi, "GIMI"),
        ("honkai-impact", "Honkai Impact", GameBackend::Xxmi, "HIMI"),
        (
            "nte",
            "Neverness To Everness",
            GameBackend::UnrealEngine,
            "",
        ),
    ]
    .into_iter()
    .map(|(id, name, backend, xxmi_code)| GameInstall {
        definition: GameDefinition {
            id: id.to_string(),
            name: name.to_string(),
            backend,
            xxmi_code: xxmi_code.to_string(),
        },
        mods_path_override: None,
        modded_exe_path_override: None,
        vanilla_exe_path_override: None,
        apply_mod_changes_in_game: false,
        enabled: true,
    })
    .collect()
}

#[cfg(test)]
mod dir_creation_probe_tests {
    use super::*;

    #[test]
    fn writable_dir_allows_creation() {
        let temp = tempfile::tempdir().unwrap();
        assert!(path_allows_dir_creation(temp.path()));
    }

    #[test]
    fn missing_path_probes_deepest_existing_ancestor() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("Content").join("Paks").join("~mods");
        assert!(path_allows_dir_creation(&missing));
    }
}

#[cfg(test)]
mod installed_program_name_tests {
    use super::*;

    #[test]
    fn short_name_matches_only_as_a_whole_word() {
        let needles = ["neverness to everness"];
        let words = ["nte"];
        assert!(display_name_matches("NTE: Neverness to Everness", &needles, &words));
        assert!(display_name_matches("NTE", &[], &words));
        assert!(display_name_matches("NTE 异环", &[], &words));
        assert!(!display_name_matches("Intel(R) Chipset Device Software", &[], &words));
        assert!(!display_name_matches("Internet Download Manager", &[], &words));
        assert!(!display_name_matches("Cliente VPN", &[], &words));
    }
}

#[cfg(test)]
mod unreal_path_tests {
    use super::*;

    #[test]
    fn nte_reported_chinese_path_is_a_candidate_with_matching_mod_paths() {
        let reported = Path::new(
            r"C:\Program Files\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\HTGame.exe",
        );
        let candidates = build_candidates(&[PathBuf::from(r"C:\Program Files")], vanilla_exe_rels("nte"));
        assert!(candidates.iter().any(|candidate| candidate == reported));
        assert!(vanilla_exe_file_names("nte").contains(&"HTGame.exe"));
        assert_eq!(
            default_unreal_pak_mods_path_from_exe("nte", reported).unwrap(),
            Path::new(
                r"C:\Program Files\Neverness To Everness\Client\WindowsNoEditor\HT\Content\Paks\~mods"
            )
        );
        assert_eq!(
            default_unreal_bypasser_paths_from_exe("nte", reported),
            vec![
                PathBuf::from(
                    r"C:\Program Files\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\AyakaNTEModLoader.asi"
                ),
                PathBuf::from(
                    r"C:\Program Files\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\UniversalSigBypasser.asi"
                ),
            ]
        );
    }

    #[test]
    fn nte_pak_path_derives_from_ht_game_exe() {
        let exe = Path::new(
            r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\HTGame.exe",
        );
        let pak = default_unreal_pak_mods_path_from_exe("nte", exe).unwrap();
        assert_eq!(
            pak,
            Path::new(
                r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Content\Paks\~mods"
            )
        );
    }

    #[test]
    fn nte_disabled_path_derives_outside_paks_from_pak_mods_path() {
        let pak = Path::new(
            r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Content\Paks\~mods",
        );
        let disabled = default_unreal_disabled_mods_path_from_mods_path(pak);
        assert_eq!(
            disabled,
            Path::new(
                r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Content\~mods-disabledByHestia"
            )
        );
    }

    #[test]
    fn nte_bypasser_paths_derive_from_ht_game_exe() {
        let exe = Path::new(
            r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\HTGame.exe",
        );
        let bypassers = default_unreal_bypasser_paths_from_exe("nte", exe);
        assert_eq!(
            bypassers,
            vec![
                PathBuf::from(
                    r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\AyakaNTEModLoader.asi"
                ),
                PathBuf::from(
                    r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\UniversalSigBypasser.asi"
                ),
            ]
        );
    }

    #[test]
    fn nte_pak_path_derives_from_global_launcher_exe() {
        let exe = Path::new(r"D:\Games\Neverness To Everness\NTEGlobal\NTEGlobalGame.exe");
        let pak = default_unreal_pak_mods_path_from_exe("nte", exe).unwrap();
        assert_eq!(
            pak,
            Path::new(
                r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Content\Paks\~mods"
            )
        );
    }

    #[test]
    fn nte_bypasser_paths_derive_from_global_launcher_exe() {
        let exe = Path::new(r"D:\Games\Neverness To Everness\NTEGlobal\NTEGlobalGame.exe");
        let bypassers = default_unreal_bypasser_paths_from_exe("nte", exe);
        assert_eq!(
            bypassers,
            vec![
                PathBuf::from(
                    r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\AyakaNTEModLoader.asi"
                ),
                PathBuf::from(
                    r"D:\Games\Neverness To Everness\Client\WindowsNoEditor\HT\Binaries\Win64\UniversalSigBypasser.asi"
                ),
            ]
        );
    }
}

#[cfg(test)]
mod feedback_survey_tests {
    use super::*;

    const SURVEY_TITLE: L10n = l10n("Survey", "Survey", "Survey", "Survey");
    const SURVEY_MESSAGE_LABEL: L10n = l10n(
        "Anything else?",
        "Anything else?",
        "Anything else?",
        "Anything else?",
    );
    const ANSWERS: &[ContentSurveyAnswer] = &[
        ContentSurveyAnswer {
            id: 1,
            label: l10n("Yes", "Yes", "Yes", "Yes"),
        },
        ContentSurveyAnswer {
            id: 2,
            label: l10n("No", "No", "No", "No"),
        },
    ];
    const QUESTIONS: &[ContentSurveyQuestion] = &[ContentSurveyQuestion {
        id: "q1",
        prompt: l10n("Question?", "Question?", "Question?", "Question?"),
        answers: ANSWERS,
    }];
    const SURVEY: SurveyDefinition = SurveyDefinition {
        id: "survey",
        version: "1.2.3",
        launch_delay: 5,
        later_delay: 3,
        title: &SURVEY_TITLE,
        questions: QUESTIONS,
        message_label: &SURVEY_MESSAGE_LABEL,
    };

    #[test]
    fn feedback_survey_opens_after_configured_launches() {
        let mut state = AppState::default();

        for _ in 0..4 {
            assert!(state.prepare_feedback_survey_on_launch(Some(&SURVEY)));
            assert!(!state.show_feedback_survey);
        }

        assert!(state.prepare_feedback_survey_on_launch(Some(&SURVEY)));
        assert!(state.show_feedback_survey);
    }

    #[test]
    fn feedback_survey_open_window_does_not_advance_launch_delay() {
        let mut state = AppState::default();
        for _ in 0..5 {
            state.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }
        assert!(state.show_feedback_survey);

        assert!(!state.prepare_feedback_survey_on_launch(Some(&SURVEY)));
        let survey_state = state.feedback_survey.surveys.get(&SURVEY.key()).unwrap();
        assert_eq!(survey_state.launches_seen, 5);
        assert!(state.show_feedback_survey);
    }

    #[test]
    fn feedback_survey_maybe_later_delay_increases_by_base_delay() {
        let mut state = AppState::default();
        for _ in 0..5 {
            state.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }

        state.defer_feedback_survey(&SURVEY);
        assert!(!state.show_feedback_survey);
        assert_eq!(
            state
                .feedback_survey
                .surveys
                .get(&SURVEY.key())
                .unwrap()
                .later_deferrals,
            1
        );
        for _ in 0..2 {
            state.prepare_feedback_survey_on_launch(Some(&SURVEY));
            assert!(!state.show_feedback_survey);
        }

        state.prepare_feedback_survey_on_launch(Some(&SURVEY));
        assert!(state.show_feedback_survey);

        state.defer_feedback_survey(&SURVEY);
        assert!(!state.show_feedback_survey);
        assert_eq!(
            state
                .feedback_survey
                .surveys
                .get(&SURVEY.key())
                .unwrap()
                .later_deferrals,
            2
        );
        for _ in 0..5 {
            state.prepare_feedback_survey_on_launch(Some(&SURVEY));
            assert!(!state.show_feedback_survey);
        }

        state.prepare_feedback_survey_on_launch(Some(&SURVEY));
        assert!(state.show_feedback_survey);

        state.defer_feedback_survey(&SURVEY);
        assert!(!state.show_feedback_survey);
        assert_eq!(
            state
                .feedback_survey
                .surveys
                .get(&SURVEY.key())
                .unwrap()
                .later_deferrals,
            3
        );
        for _ in 0..8 {
            state.prepare_feedback_survey_on_launch(Some(&SURVEY));
            assert!(!state.show_feedback_survey);
        }

        state.prepare_feedback_survey_on_launch(Some(&SURVEY));
        assert!(state.show_feedback_survey);
    }

    #[test]
    fn feedback_survey_skip_and_never_show_suppress_future_prompts() {
        let mut skipped = AppState::default();
        skipped.skip_feedback_survey(&SURVEY);
        for _ in 0..6 {
            skipped.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }
        assert!(!skipped.show_feedback_survey);

        let mut disabled = AppState::default();
        disabled.disable_feedback_surveys();
        for _ in 0..6 {
            disabled.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }
        assert!(!disabled.show_feedback_survey);
    }

    #[test]
    fn feedback_survey_pending_and_discarded_suppress_future_prompts() {
        let mut pending = AppState::default();
        pending.mark_feedback_survey_submit_pending(&SURVEY);
        for _ in 0..6 {
            pending.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }
        assert!(!pending.show_feedback_survey);
        let pending_state = pending.feedback_survey.surveys.get(&SURVEY.key()).unwrap();
        assert!(pending_state.submit_pending);
        assert!(!pending_state.submitted);

        let mut discarded = AppState::default();
        discarded.discard_pending_feedback_survey(&SURVEY);
        for _ in 0..6 {
            discarded.prepare_feedback_survey_on_launch(Some(&SURVEY));
        }
        assert!(!discarded.show_feedback_survey);
        let discarded_state = discarded
            .feedback_survey
            .surveys
            .get(&SURVEY.key())
            .unwrap();
        assert!(discarded_state.submit_discarded);
        assert!(!discarded_state.submitted);
    }

    #[test]
    fn feedback_survey_invalid_client_uuid_deserializes_as_missing() {
        let raw = r#"
            client_id = "not-a-uuid"
            never_show = false
        "#;

        let state: FeedbackSurveyState = toml::from_str(raw).unwrap();
        assert!(state.client_id.is_none());
    }
}

#[cfg(test)]
mod custom_proxy_tests {
    use super::*;

    #[test]
    fn normalizes_a_bare_proxy_endpoint_to_http() {
        let proxy = CustomProxyConfig::parse("127.0.0.1:7891").unwrap();
        assert_eq!(proxy.endpoint(), "http://127.0.0.1:7891");
    }

    #[test]
    fn preserves_supported_proxy_protocols() {
        for scheme in ["socks4", "socks4a", "socks5", "socks5h"] {
            let proxy = CustomProxyConfig::parse(&format!("{scheme}://[::1]:7891")).unwrap();
            assert_eq!(proxy.endpoint(), format!("{scheme}://[::1]:7891"));
        }
    }

    #[test]
    fn bare_proxy_candidates_follow_the_protocol_priority() {
        let candidates = CustomProxyConfig::parse_candidates("127.0.0.1:7891").unwrap();
        let endpoints: Vec<_> = candidates.iter().map(|proxy| proxy.endpoint()).collect();
        assert_eq!(
            endpoints,
            [
                "socks5h://127.0.0.1:7891",
                "socks5://127.0.0.1:7891",
                "socks4a://127.0.0.1:7891",
                "socks4://127.0.0.1:7891",
                "http://127.0.0.1:7891",
                "https://127.0.0.1:7891",
            ]
        );
    }

    #[test]
    fn missing_proxy_port_scans_the_configured_port_order() {
        let candidates = CustomProxyConfig::parse_candidates("proxy.example").unwrap();
        assert_eq!(candidates.len(), 66);
        assert_eq!(candidates[0].endpoint(), "socks5h://proxy.example:80");
        assert_eq!(candidates[5].endpoint(), "https://proxy.example:80");
        assert_eq!(candidates[6].endpoint(), "socks5h://proxy.example:8080");

        let socks5 = CustomProxyConfig::parse_candidates("socks5://proxy.example").unwrap();
        assert_eq!(socks5.len(), 11);
        assert_eq!(socks5[0].endpoint(), "socks5://proxy.example:80");
        assert_eq!(socks5[1].endpoint(), "socks5://proxy.example:8080");
    }

    #[test]
    fn rejects_proxy_credentials_and_url_suffixes() {
        for value in [
            "http://user:password@127.0.0.1:7891",
            "http://127.0.0.1:7891/path",
            "http://127.0.0.1:7891?query=value",
            "18.139.224.252\\",
            "ftp://127.0.0.1:7891",
        ] {
            assert!(CustomProxyConfig::parse(value).is_err(), "{value}");
        }
    }

    #[test]
    fn disabled_proxy_does_not_require_an_endpoint() {
        let preferences = StaticPreferences::default();
        assert_eq!(CustomProxyConfig::from_preferences(&preferences), Ok(None));
    }
}

#[cfg(test)]
mod install_state_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn new_preferences_default_to_auto() {
        let mut value = serde_json::to_value(StaticPreferences::default()).unwrap();
        value
            .as_object_mut()
            .expect("preferences serialize as object")
            .remove("mod_install_state");
        let parsed: StaticPreferences = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.mod_install_state, ModInstallState::Auto);
    }

    #[test]
    fn older_saves_bring_hestia_forward_on_one_click() {
        let mut value = serde_json::to_value(StaticPreferences::default()).unwrap();
        value
            .as_object_mut()
            .expect("preferences serialize as object")
            .remove("one_click_arrival");
        let parsed: StaticPreferences = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.one_click_arrival, OneClickArrival::BringToFront);
    }

    #[test]
    fn legacy_retry_flags_keep_their_explicit_meaning() {
        let payload = |install_disabled| {
            serde_json::from_value::<BrowseDownloadTaskPayload>(json!({
                "game_id": "game",
                "mod_id": 7,
                "file": {
                    "id": 3,
                    "file_name": "mod.zip",
                    "file_size": 1,
                    "date_added": 0
                },
                "install_disabled": install_disabled
            }))
            .unwrap()
        };
        assert_eq!(
            payload(false).effective_install_state(),
            ModInstallState::Enabled
        );
        assert_eq!(
            payload(true).effective_install_state(),
            ModInstallState::Disabled
        );
    }

    #[test]
    fn missing_retry_state_uses_auto_and_stages_disabled() {
        let payload: BrowseDownloadTaskPayload = serde_json::from_value(json!({
            "game_id": "game",
            "mod_id": 7,
            "file": {
                "id": 3,
                "file_name": "mod.zip",
                "file_size": 1,
                "date_added": 0
            }
        }))
        .unwrap();
        assert_eq!(payload.effective_install_state(), ModInstallState::Auto);
        assert_eq!(
            payload.effective_install_state().staged_status(),
            ModStatus::Disabled
        );
    }

    #[test]
    fn explicit_retry_resolution_roundtrips_and_legacy_payload_defaults() {
        let mut value = json!({
            "game_id": "game",
            "mod_id": 7,
            "file": {
                "id": 3,
                "file_name": "mod.zip",
                "file_size": 1,
                "date_added": 0
            },
            "explicit_resolution": "Merge"
        });
        let parsed: BrowseDownloadTaskPayload = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(parsed.explicit_resolution, Some(ImportResolution::Merge));
        value
            .as_object_mut()
            .expect("retry payload serializes as object")
            .remove("explicit_resolution");
        let legacy: BrowseDownloadTaskPayload = serde_json::from_value(value).unwrap();
        assert_eq!(legacy.explicit_resolution, None);
        assert_eq!(
            serde_json::from_value::<BrowseDownloadTaskPayload>(
                serde_json::to_value(parsed).unwrap()
            )
            .unwrap()
            .explicit_resolution,
            Some(ImportResolution::Merge)
        );
    }

    #[test]
    fn auto_policy_handles_uncategorized_existing_and_first_candidates() {
        assert_eq!(
            ModInstallState::resolve_auto(None, false, true),
            ModStatus::Disabled
        );
        assert_eq!(
            ModInstallState::resolve_auto(Some("cat"), true, true),
            ModStatus::Disabled
        );
        assert_eq!(
            ModInstallState::resolve_auto(Some("cat"), false, false),
            ModStatus::Disabled
        );
        assert_eq!(
            ModInstallState::resolve_auto(Some("cat"), false, true),
            ModStatus::Active
        );
    }
}

#[cfg(test)]
mod framework_record_tests {
    use super::*;

    fn copy(file_id: u64, md5: Option<&str>, state: FrameworkCopyState) -> FrameworkCopy {
        FrameworkCopy {
            file_id,
            file_name: format!("copy_{file_id}.zip"),
            file_size: 1,
            md5: md5.map(str::to_string),
            state,
        }
    }

    fn states(record: &FrameworkRecord) -> Vec<(u64, u64, FrameworkCopyState)> {
        record
            .pages
            .iter()
            .flat_map(|page| {
                page.copies
                    .iter()
                    .map(|copy| (page.page_id, copy.file_id, copy.state))
            })
            .collect()
    }

    #[test]
    fn a_mod_saved_before_framework_records_loads_without_one() {
        let saved = serde_json::to_value(ModSourceData::default()).unwrap();
        assert!(saved.get("framework").is_none());
        let loaded: ModSourceData = serde_json::from_value(saved).unwrap();
        assert!(loaded.framework.is_none());

        let bare: FrameworkRecord =
            serde_json::from_value(serde_json::json!({ "name": "NeonRookieFX" })).unwrap();
        assert_eq!(bare.name, "NeonRookieFX");
        assert!(bare.pages.is_empty() && bare.namespaces.is_empty() && bare.came_from.is_none());
        assert!(bare.follows_outfit_pages());
    }

    #[test]
    fn repair_clears_left_as_found_only_on_copies_hestia_installed() {
        let left = || FrameworkRecord {
            name: "EFMITTL".to_string(),
            left_as_found: true,
            ..FrameworkRecord::default()
        };
        let mut hand_placed = ModSourceData {
            framework: Some(left()),
            ..ModSourceData::default()
        };
        hand_placed.repair_framework_left_as_found();
        assert!(hand_placed.framework.as_ref().unwrap().left_as_found);

        let mut installed = ModSourceData {
            framework: Some(left()),
            ..ModSourceData::default()
        };
        installed.history.installed_at = Some(Utc::now());
        installed.repair_framework_left_as_found();
        assert!(installed.framework.as_ref().unwrap().follows_outfit_pages());
    }

    #[test]
    fn a_framework_record_comes_back_as_it_was_saved() {
        let mut record = FrameworkRecord {
            name: "NeonRookieFX".to_string(),
            namespaces: vec!["neonrookiefx".to_string()],
            came_from: Some(FrameworkOrigin {
                page_id: 100,
                is_tool: false,
            }),
            ..FrameworkRecord::default()
        };
        record.set_installed(100, false, copy(1, Some("aaaa"), FrameworkCopyState::Unjudged));
        record
            .page_mut(200, true)
            .remember(copy(2, None, FrameworkCopyState::Undecided));
        record.page_mut(200, true).remember_other(3);
        record.page_mut(200, true).gone = true;

        let saved = serde_json::to_string(&record).unwrap();
        let loaded: FrameworkRecord = serde_json::from_str(&saved).unwrap();

        assert_eq!(loaded, record);
    }

    #[test]
    fn installing_a_copy_retires_the_one_installed_before() {
        let mut record = FrameworkRecord::default();
        record.set_installed(100, false, copy(1, None, FrameworkCopyState::Unjudged));
        record.page_mut(200, false).remember_other(2);

        record.set_installed(200, false, copy(2, None, FrameworkCopyState::Newer));

        assert_eq!(
            states(&record),
            vec![
                (100, 1, FrameworkCopyState::NotNewer),
                (200, 2, FrameworkCopyState::Installed)
            ]
        );
        assert!(record.page(200, false).unwrap().other_file_ids.is_empty());
        assert_eq!(
            record
                .installed_copy()
                .map(|(page, installed)| (page.page_id, installed.file_id)),
            Some((200, 2))
        );

        record.set_installed(200, false, copy(2, None, FrameworkCopyState::Unjudged));
        assert_eq!(
            states(&record),
            vec![
                (100, 1, FrameworkCopyState::NotNewer),
                (200, 2, FrameworkCopyState::Installed)
            ]
        );
    }

    #[test]
    fn a_checksum_counts_only_from_a_copy_installed_or_judged_not_newer() {
        let mut record = FrameworkRecord::default();
        let page = record.page_mut(100, false);
        page.remember(copy(1, Some("AAAA"), FrameworkCopyState::Installed));
        page.remember(copy(2, Some("bbbb"), FrameworkCopyState::NotNewer));
        page.remember(copy(3, Some("cccc"), FrameworkCopyState::Unjudged));
        page.remember(copy(4, Some("dddd"), FrameworkCopyState::AskThalia));
        page.remember(copy(5, Some("eeee"), FrameworkCopyState::Undecided));
        page.remember(copy(6, Some("ffff"), FrameworkCopyState::Newer));
        page.remember(copy(7, Some(""), FrameworkCopyState::NotNewer));
        page.remember(copy(8, None, FrameworkCopyState::NotNewer));

        assert!(record.judged_checksum("aaaa"));
        assert!(record.judged_checksum("BBBB"));
        for unjudged in ["cccc", "dddd", "eeee", "ffff", "", "0000"] {
            assert!(!record.judged_checksum(unjudged), "{unjudged}");
        }
    }

    #[test]
    fn a_page_keeps_each_file_as_a_copy_or_as_something_else() {
        let mut page = FrameworkPage {
            page_id: 100,
            ..FrameworkPage::default()
        };
        page.remember(copy(1, None, FrameworkCopyState::Unjudged));
        page.remember_other(2);
        page.remember_other(2);
        assert!(page.has_seen(1) && page.has_seen(2) && !page.has_seen(3));
        assert_eq!(page.other_file_ids, vec![2]);

        page.remember_other(1);
        assert!(page.copy(1).is_none());
        assert_eq!(page.other_file_ids, vec![2, 1]);

        page.remember(copy(1, None, FrameworkCopyState::AskThalia));
        page.remember(copy(1, Some("aaaa"), FrameworkCopyState::Undecided));
        assert_eq!(page.other_file_ids, vec![2]);
        assert_eq!(page.copies, vec![copy(1, Some("aaaa"), FrameworkCopyState::Undecided)]);

        assert!(page.set_state(1, FrameworkCopyState::Newer));
        assert!(!page.set_state(1, FrameworkCopyState::Newer));
        assert!(!page.set_state(2, FrameworkCopyState::Newer));
    }

    #[test]
    fn only_copies_judged_newer_are_judged_again() {
        let mut record = FrameworkRecord::default();
        record.set_installed(100, false, copy(1, None, FrameworkCopyState::Unjudged));
        let page = record.page_mut(100, false);
        page.remember(copy(2, None, FrameworkCopyState::Newer));
        page.remember(copy(3, None, FrameworkCopyState::NotNewer));
        page.remember(copy(4, None, FrameworkCopyState::Undecided));

        record.judge_newer_copies_again();

        assert_eq!(
            states(&record),
            vec![
                (100, 1, FrameworkCopyState::Installed),
                (100, 2, FrameworkCopyState::Unjudged),
                (100, 3, FrameworkCopyState::NotNewer),
                (100, 4, FrameworkCopyState::Undecided)
            ]
        );
        assert_eq!(record.copy_state(100, false, 2), Some(FrameworkCopyState::Unjudged));
        assert_eq!(record.copy_state(100, true, 2), None);
        assert_eq!(record.copy_state(100, false, 9), None);
    }
}
