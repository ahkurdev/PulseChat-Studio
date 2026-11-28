use crate::{MessageSink, TelemetryReporter};
use chat_core::{ChatExtras, ChatMessage, ConnectionStatus, EventType, Platform};
use chrono::Utc;
use rand::Rng;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const USERS: &[(&str, Platform, &str)] = &[
    ("ulfa.gg", Platform::TikTok, "#FE2C55"),
    ("ArdiansyahYT", Platform::YouTube, "#FF1E39"),
    ("xX_NightOwl_Xx", Platform::Twitch, "#9146FF"),
    ("rajaclutch", Platform::Kick, "#53FC18"),
    ("LampungGaming", Platform::YouTube, "#FF1E39"),
    ("SiBontot", Platform::Kick, "#53FC18"),
    ("RzyLive", Platform::TikTok, "#25F4EE"),
    ("PotatoAim", Platform::Twitch, "#9146FF"),
];

const COMMENTS: &[&str] = &[
    "gg banget itu tadi clutch-nya!",
    "halo kak, baru mampir dari FYP nih",
    "wkwkwk kena headshot mulu di mid",
    "FPS aman gak min? kelihatan smooth banget",
    "lanjut push rank dong sampai Immortal!",
    "audio studio-nya jernih parah 🔥",
    "first time nonton live di sini, salam kenal!",
    "coba cek map kanan, ada yang flanking!",
];

pub async fn run_mock(
    scenario: String,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    tokio::time::sleep(Duration::from_millis(220)).await;
    telemetry.report(ConnectionStatus::Connected, Some(12), 0, 8, None);

    let mode = scenario.trim().to_lowercase();
    if mode == "security-probe" {
        for msg in build_security_probe_messages() {
            sink(msg);
        }
    }

    let interval_ms = if mode == "storm" { 45 } else { 1800 };
    let mut tick: u64 = 0;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            _ = tokio::time::sleep(Duration::from_millis(interval_ms)) => {
                tick += 1;
                let msg = generate_sample_message(tick, mode == "events");
                sink(msg);
            }
        }
    }
}

pub fn generate_sample_message(tick: u64, heavy_events: bool) -> ChatMessage {
    let mut rng = rand::rng();
    let idx = rng.random_range(0..USERS.len());
    let (user, platform, color) = USERS[idx];
    let text = COMMENTS[rng.random_range(0..COMMENTS.len())];

    let is_event = if heavy_events {
        tick.is_multiple_of(2)
    } else {
        tick.is_multiple_of(5)
    };

    let (event_type, message, extra) = if is_event {
        match platform {
            Platform::YouTube => (
                EventType::Superchat,
                "Semangat stream-nya bang, beli kopi dulu!".to_string(),
                Some(ChatExtras {
                    amount_display: Some("Rp50.000".to_string()),
                    amount_numeric: Some(50_000.0),
                    ..Default::default()
                }),
            ),
            Platform::TikTok => (
                EventType::Gift,
                "Sent Galaxy Combo".to_string(),
                Some(ChatExtras {
                    level: Some(rng.random_range(12..42)),
                    gift_name: Some("Galaxy".to_string()),
                    gift_count: Some(2),
                    diamond_count: Some(2000),
                    ..Default::default()
                }),
            ),
            Platform::Twitch => (
                EventType::Cheers,
                "Cheer500 clutch gila bang!!".to_string(),
                Some(ChatExtras {
                    bits: Some(500),
                    amount_numeric: Some(500.0),
                    ..Default::default()
                }),
            ),
            Platform::Kick => (
                EventType::Subscription,
                "Subscribed for 6 months!".to_string(),
                Some(ChatExtras {
                    amount_numeric: Some(5.0),
                    ..Default::default()
                }),
            ),
        }
    } else {
        (
            EventType::Chat,
            text.to_string(),
            if platform == Platform::TikTok {
                Some(ChatExtras {
                    level: Some(rng.random_range(1..30)),
                    ..Default::default()
                })
            } else {
                None
            },
        )
    };

    ChatMessage {
        id: format!("mock-{}", Uuid::new_v4()),
        platform,
        username: user.to_string(),
        avatar: String::new(),
        message,
        timestamp: Utc::now().timestamp_millis(),
        badges: if rng.random_bool(0.25) {
            vec!["subscriber".to_string()]
        } else {
            vec![]
        },
        color: color.to_string(),
        is_moderator: rng.random_bool(0.15),
        is_subscriber: rng.random_bool(0.35),
        is_verified: rng.random_bool(0.1),
        is_broadcaster: false,
        event_type,
        emotes: vec![],
        extra,
    }
}

pub fn build_security_probe_messages() -> Vec<ChatMessage> {
    vec![ChatMessage {
        id: format!("probe-{}", Uuid::new_v4()),
        platform: Platform::TikTok,
        username: "<img src=x onerror=alert(1)>".to_string(),
        avatar: chat_core::sanitize_https_url("javascript:alert(1)"),
        message: "<script>alert('xss')</script> Testing escaping".to_string(),
        timestamp: Utc::now().timestamp_millis(),
        badges: vec![],
        color: "#FE2C55".to_string(),
        is_moderator: false,
        is_subscriber: false,
        is_verified: false,
        is_broadcaster: false,
        event_type: EventType::Gift,
        emotes: vec![],
        extra: Some(ChatExtras {
            level: Some(99),
            gift_name: Some("<svg onload=alert(1)>".to_string()),
            gift_count: Some(1),
            diamond_count: Some(10),
            ..Default::default()
        }),
    }]
}
