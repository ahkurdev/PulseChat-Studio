use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    YouTube,
    TikTok,
    Twitch,
    Kick,
}

impl Platform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Platform::YouTube => "youtube",
            Platform::TikTok => "tiktok",
            Platform::Twitch => "twitch",
            Platform::Kick => "kick",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum EventType {
    #[default]
    Chat,
    Gift,
    Donation,
    Superchat,
    Cheers,
    Subscription,
}

impl EventType {
    pub fn is_paid_or_highlight(&self) -> bool {
        !matches!(self, EventType::Chat)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            EventType::Chat => "chat",
            EventType::Gift => "gift",
            EventType::Donation => "donation",
            EventType::Superchat => "superchat",
            EventType::Cheers => "cheers",
            EventType::Subscription => "subscription",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmoteSpan {
    pub id: String,
    pub name: String,
    pub url: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatExtras {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diamond_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follower_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_display: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_numeric: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bits: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub platform: Platform,
    pub username: String,
    pub avatar: String,
    pub message: String,
    pub timestamp: i64,
    pub badges: Vec<String>,
    pub color: String,
    pub is_moderator: bool,
    pub is_subscriber: bool,
    pub is_verified: bool,
    #[serde(default)]
    pub is_broadcaster: bool,
    #[serde(default)]
    pub event_type: EventType,
    #[serde(default)]
    pub emotes: Vec<EmoteSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<ChatExtras>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionStatus {
    #[default]
    Idle,
    Connecting,
    Connected,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorTelemetry {
    pub connector: String,
    pub status: ConnectionStatus,
    pub target: String,
    pub latency_ms: Option<u64>,
    pub attempt: u32,
    pub max_attempts: u32,
    pub error_message: Option<String>,
}

impl ConnectorTelemetry {
    pub fn idle(connector: impl Into<String>) -> Self {
        Self {
            connector: connector.into(),
            status: ConnectionStatus::Idle,
            target: String::new(),
            latency_ms: None,
            attempt: 0,
            max_attempts: 0,
            error_message: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayTheme {
    #[default]
    ObsidianGlass,
    MinimalBroadcast,
    CyberTelemetry,
    EditorialBubble,
    ArcadeHud,
    MidnightFrost,
    SakuraBloom,
    EmeraldMatrix,
    SunsetVapor,
    MonochromeInk,
    GoldPrestige,
    CrimsonEsports,
    PastelCloud,
    TacticalOps,
    RoyalAmethyst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ChatAlign {
    #[default]
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum YouTubeMode {
    #[default]
    Scrape,
    ApiKey,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<Platform>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<EventType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword_regex: Option<String>,
    #[serde(default)]
    pub min_amount: Option<f64>,
    #[serde(default)]
    pub require_mod_or_sub: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_seconds: Option<u64>,
    #[serde(default)]
    pub play_sound: bool,
    #[serde(default)]
    pub speak_tts: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    // General
    pub language: String,
    pub youtube_mode: YouTubeMode,
    pub saved_channels: HashMap<String, String>,
    pub stream_mode: bool,

    // Overlay
    pub is_locked: bool,
    pub overlay_theme: OverlayTheme,
    pub opacity: u8,
    pub scale: f32,
    pub max_chats: usize,
    pub chat_fade_duration: u64,
    pub chat_align: ChatAlign,
    pub chat_width: u32,

    // Appearance
    pub message_bg_opacity: u8,
    pub message_blur: u8,
    pub message_rounding: u8,
    pub show_platform_icon: bool,
    pub show_platform_tag: bool,
    pub show_avatar: bool,
    pub font_size: f32,
    pub reduce_motion: bool,

    // Chat & Filters
    pub max_messages: usize,
    pub dashboard_max_messages: usize,
    pub duplicate_filter: bool,
    pub duplicate_filter_window: u64,
    pub flood_protection: bool,
    pub flood_max_per_second: u32,
    pub flood_exempt_paid_events: bool,
    pub blacklist_words: String,
    pub hidden_users: Vec<String>,
    pub hide_links: bool,
    pub hide_all_caps: bool,
    pub hide_bots: bool,

    // Sound & TTS
    pub sound_enabled: bool,
    pub sound_volume: u8,
    pub custom_sound_path: String,
    pub tts_enabled: bool,
    pub tts_voice: String,
    pub tts_volume: u8,
    pub tts_rate: f32,
    pub tts_read_chat: bool,
    pub tts_read_events: bool,

    // OBS Browser Source
    pub obs_server_enabled: bool,
    pub obs_server_port: u16,
    pub obs_allow_lan: bool,
    pub obs_auth_token: String,

    // Hotkeys
    pub hotkey_stream_mode: String,
    pub hotkey_lock_overlay: String,
    pub hotkey_clear_chat: String,

    // Rules
    pub rules: Vec<AutomationRule>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "id".to_string(),
            youtube_mode: YouTubeMode::Scrape,
            saved_channels: HashMap::new(),
            stream_mode: false,
            is_locked: false,
            overlay_theme: OverlayTheme::ObsidianGlass,
            opacity: 100,
            scale: 1.0,
            max_chats: 8,
            chat_fade_duration: 14,
            chat_align: ChatAlign::BottomLeft,
            chat_width: 420,
            message_bg_opacity: 72,
            message_blur: 10,
            message_rounding: 14,
            show_platform_icon: true,
            show_platform_tag: true,
            show_avatar: true,
            font_size: 13.5,
            reduce_motion: false,
            max_messages: 1000,
            dashboard_max_messages: 250,
            duplicate_filter: true,
            duplicate_filter_window: 4,
            flood_protection: true,
            flood_max_per_second: 6,
            flood_exempt_paid_events: true,
            blacklist_words: String::new(),
            hidden_users: Vec::new(),
            hide_links: false,
            hide_all_caps: false,
            hide_bots: false,
            sound_enabled: false,
            sound_volume: 75,
            custom_sound_path: String::new(),
            tts_enabled: false,
            tts_voice: String::new(),
            tts_volume: 80,
            tts_rate: 1.0,
            tts_read_chat: false,
            tts_read_events: true,
            obs_server_enabled: false,
            obs_server_port: 3000,
            obs_allow_lan: false,
            obs_auth_token: String::new(),
            hotkey_stream_mode: "F9".to_string(),
            hotkey_lock_overlay: "CommandOrControl+Shift+L".to_string(),
            hotkey_clear_chat: "CommandOrControl+Shift+C".to_string(),
            rules: Vec::new(),
        }
    }
}

impl AppSettings {
    /// Clamps numeric fields to safe operating bounds so imported or malformed settings
    /// cannot break rendering, audio gain, or network binding.
    pub fn validated(mut self) -> Self {
        if self.language != "en" && self.language != "id" {
            self.language = "id".to_string();
        }
        self.opacity = self.opacity.clamp(10, 100);
        self.scale = self.scale.clamp(0.5, 2.0);
        self.max_chats = self.max_chats.clamp(1, 20);
        self.chat_fade_duration = self.chat_fade_duration.clamp(3, 120);
        self.chat_width = self.chat_width.clamp(240, 800);
        self.message_bg_opacity = self.message_bg_opacity.clamp(5, 100);
        self.message_blur = self.message_blur.clamp(0, 24);
        self.message_rounding = self.message_rounding.clamp(0, 24);
        self.font_size = self.font_size.clamp(10.0, 24.0);
        self.max_messages = self.max_messages.clamp(50, 5000);
        self.dashboard_max_messages = self.dashboard_max_messages.clamp(20, 1000);
        self.duplicate_filter_window = self.duplicate_filter_window.clamp(1, 30);
        self.flood_max_per_second = self.flood_max_per_second.clamp(1, 30);
        self.sound_volume = self.sound_volume.clamp(0, 100);
        self.tts_volume = self.tts_volume.clamp(0, 100);
        self.tts_rate = self.tts_rate.clamp(0.5, 2.0);
        if self.obs_server_port < 1024 {
            self.obs_server_port = 3000;
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monitor_id: Option<String>,
}

impl Default for OverlayBounds {
    fn default() -> Self {
        Self {
            x: 36,
            y: 36,
            width: 440,
            height: 680,
            monitor_id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopUserStat {
    pub platform: Platform,
    pub username: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineBucket {
    pub minute_ts: i64,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatsSummary {
    pub window_minutes: u32,
    pub total_messages: usize,
    pub mpm: f64,
    pub unique_users: usize,
    pub platform_counts: HashMap<String, usize>,
    pub event_counts: HashMap<String, usize>,
    pub total_diamonds: u64,
    pub total_bits: u64,
    pub top_users: Vec<TopUserStat>,
    pub timeline: Vec<TimelineBucket>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_validation_clamps_out_of_range_values() {
        let dirty = AppSettings {
            language: "fr".to_string(),
            opacity: 0,
            scale: 9.0,
            obs_server_port: 80,
            chat_width: 50,
            ..Default::default()
        };
        let clean = dirty.validated();
        assert_eq!(clean.language, "id");
        assert_eq!(clean.opacity, 10);
        assert_eq!(clean.scale, 2.0);
        assert_eq!(clean.obs_server_port, 3000);
        assert_eq!(clean.chat_width, 240);
    }
}
