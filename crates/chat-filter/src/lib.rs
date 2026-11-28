use chat_core::{sanitize_hex_color, AppSettings, AutomationRule, ChatMessage, Platform};
use regex::{Regex, RegexBuilder};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterDecision {
    pub allow: bool,
    pub highlight_color: Option<String>,
    pub pin_seconds: Option<u64>,
    pub play_sound: bool,
    pub speak_tts: bool,
}

impl Default for FilterDecision {
    fn default() -> Self {
        Self {
            allow: true,
            highlight_color: None,
            pin_seconds: None,
            play_sound: false,
            speak_tts: false,
        }
    }
}

struct FilterState {
    recent_messages: HashMap<(Platform, String), VecDeque<(i64, String)>>,
    flood_windows: HashMap<(Platform, String), VecDeque<i64>>,
}

pub struct FilterEngine {
    state: Mutex<FilterState>,
    link_regex: Regex,
    bot_regex: Regex,
}

impl Default for FilterEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FilterEngine {
    pub fn new() -> Self {
        let link_regex = Regex::new(
            r"(?i)(https?://\S+|www\.\S+|\b[a-z0-9-]{2,}\.(com|net|org|io|tv|gg|me|xyz|id|co|ly|be|link)(/\S*)?\b)",
        )
        .expect("valid link regex");
        let bot_regex = Regex::new(
            r"(?i)(^bot$|bot$|nightbot|streamlabs|moobot|streamelements|fossabot|wizebot|sery_bot|commandbot|chatbot)",
        )
        .expect("valid bot regex");

        Self {
            state: Mutex::new(FilterState {
                recent_messages: HashMap::new(),
                flood_windows: HashMap::new(),
            }),
            link_regex,
            bot_regex,
        }
    }

    pub fn evaluate(&self, msg: &ChatMessage, settings: &AppSettings, now_ms: i64) -> FilterDecision {
        let user_key = (msg.platform, msg.username.to_lowercase());
        let is_paid = msg.event_type.is_paid_or_highlight();

        // 0. Hidden user check
        let prefixed = format!("{}:{}", msg.platform.as_str(), msg.username.to_lowercase());
        if settings.hidden_users.iter().any(|u| {
            let norm = u.trim().to_lowercase();
            !norm.is_empty() && (norm == user_key.1 || norm == prefixed)
        }) {
            return FilterDecision {
                allow: false,
                ..Default::default()
            };
        }

        // 1. Hide bots
        if settings.hide_bots && self.bot_regex.is_match(&msg.username) {
            return FilterDecision {
                allow: false,
                ..Default::default()
            };
        }

        // 2. Blacklist words
        if !settings.blacklist_words.trim().is_empty() {
            let lower_msg = msg.message.to_lowercase();
            let blocked = settings
                .blacklist_words
                .split(',')
                .map(|w| w.trim().to_lowercase())
                .filter(|w| !w.is_empty())
                .any(|w| lower_msg.contains(&w));
            if blocked {
                return FilterDecision {
                    allow: false,
                    ..Default::default()
                };
            }
        }

        // 3. Hide links
        if settings.hide_links && !is_paid && self.link_regex.is_match(&msg.message) {
            return FilterDecision {
                allow: false,
                ..Default::default()
            };
        }

        // 4. Hide all caps
        if settings.hide_all_caps && !is_paid {
            let letters: Vec<char> = msg.message.chars().filter(|c| c.is_alphabetic()).collect();
            if letters.len() > 4 {
                let upper = letters.iter().filter(|c| c.is_uppercase()).count();
                if upper * 100 / letters.len() >= 85 {
                    return FilterDecision {
                        allow: false,
                        ..Default::default()
                    };
                }
            }
        }

        // 5. Ring-buffer duplicate & flood checks (paid events optionally exempt)
        if !(is_paid && settings.flood_exempt_paid_events) {
            let mut state = self.state.lock().unwrap();

            // Evict old keys periodically to bound RAM
            if state.recent_messages.len() > 2000 {
                let window_ms = (settings.duplicate_filter_window.max(1) as i64) * 1000;
                state.recent_messages.retain(|_, q| {
                    q.back().map(|(ts, _)| now_ms - *ts < window_ms).unwrap_or(false)
                });
            }
            if state.flood_windows.len() > 2000 {
                state.flood_windows.retain(|_, q| {
                    q.back().map(|ts| now_ms - *ts < 2000).unwrap_or(false)
                });
            }

            if settings.duplicate_filter {
                let window_ms = (settings.duplicate_filter_window.max(1) as i64) * 1000;
                let normalized = msg.message.trim().to_lowercase();
                let queue = state.recent_messages.entry(user_key.clone()).or_default();
                while let Some((ts, _)) = queue.front() {
                    if now_ms - *ts >= window_ms {
                        queue.pop_front();
                    } else {
                        break;
                    }
                }
                let is_dup = !normalized.is_empty() && queue.iter().any(|(_, t)| t == &normalized);
                if queue.len() >= 12 {
                    queue.pop_front();
                }
                queue.push_back((now_ms, normalized));
                if is_dup {
                    return FilterDecision {
                        allow: false,
                        ..Default::default()
                    };
                }
            }

            if settings.flood_protection {
                let max_per_sec = settings.flood_max_per_second.max(1) as usize;
                let queue = state.flood_windows.entry(user_key).or_default();
                while let Some(ts) = queue.front() {
                    if now_ms - *ts >= 1000 {
                        queue.pop_front();
                    } else {
                        break;
                    }
                }
                if queue.len() >= max_per_sec {
                    return FilterDecision {
                        allow: false,
                        ..Default::default()
                    };
                }
                queue.push_back(now_ms);
            }
        }

        // 6. Visual IF-THEN Automation Rules
        let mut decision = FilterDecision::default();
        if settings.sound_enabled && is_paid {
            decision.play_sound = true;
        }
        if settings.tts_enabled
            && ((is_paid && settings.tts_read_events) || (!is_paid && settings.tts_read_chat))
        {
            decision.speak_tts = true;
        }

        for rule in &settings.rules {
            if !rule.enabled {
                continue;
            }
            if rule_matches(rule, msg) {
                if let Some(color) = &rule.highlight_color {
                    decision.highlight_color = Some(sanitize_hex_color(color, "#FF6B2C"));
                }
                if let Some(sec) = rule.pin_seconds {
                    decision.pin_seconds = Some(sec.clamp(3, 120));
                }
                if rule.play_sound {
                    decision.play_sound = true;
                }
                if rule.speak_tts {
                    decision.speak_tts = true;
                }
            }
        }

        decision
    }
}

fn rule_matches(rule: &AutomationRule, msg: &ChatMessage) -> bool {
    if let Some(p) = rule.platform {
        if msg.platform != p {
            return false;
        }
    }
    if let Some(et) = rule.event_type {
        if msg.event_type != et {
            return false;
        }
    }
    if rule.require_mod_or_sub && !(msg.is_moderator || msg.is_subscriber || msg.is_broadcaster) {
        return false;
    }
    if let Some(min_amt) = rule.min_amount {
        let amt = msg
            .extra
            .as_ref()
            .and_then(|e| {
                e.amount_numeric
                    .or_else(|| e.diamond_count.map(|d| d as f64))
                    .or_else(|| e.bits.map(|b| b as f64))
            })
            .unwrap_or(0.0);
        if amt < min_amt {
            return false;
        }
    }
    if let Some(pattern) = &rule.keyword_regex {
        let trimmed = pattern.trim();
        if !trimmed.is_empty() {
            let compiled = RegexBuilder::new(trimmed)
                .case_insensitive(true)
                .size_limit(64 * 1024)
                .build();
            match compiled {
                Ok(re) => {
                    if !re.is_match(&msg.message) {
                        return false;
                    }
                }
                Err(_) => return false,
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use chat_core::{ChatExtras, EventType};

    fn make_msg(platform: Platform, user: &str, text: &str, event_type: EventType) -> ChatMessage {
        ChatMessage {
            id: "1".to_string(),
            platform,
            username: user.to_string(),
            avatar: String::new(),
            message: text.to_string(),
            timestamp: 1000,
            badges: vec![],
            color: "#FFFFFF".to_string(),
            is_moderator: false,
            is_subscriber: false,
            is_verified: false,
            is_broadcaster: false,
            event_type,
            emotes: vec![],
            extra: None,
        }
    }

    #[test]
    fn duplicate_filter_catches_non_consecutive_repeats_within_window() {
        let engine = FilterEngine::new();
        let settings = AppSettings::default();
        let a = make_msg(Platform::Twitch, "u1", "hello", EventType::Chat);
        let b = make_msg(Platform::Twitch, "u1", "world", EventType::Chat);
        let a2 = make_msg(Platform::Twitch, "u1", "HELLO ", EventType::Chat);

        assert!(engine.evaluate(&a, &settings, 1000).allow);
        assert!(engine.evaluate(&b, &settings, 1500).allow);
        assert!(!engine.evaluate(&a2, &settings, 2000).allow);
        // Outside window (4000ms) allowed again
        assert!(engine.evaluate(&a2, &settings, 7000).allow);
    }

    #[test]
    fn paid_events_are_exempt_from_flood_when_configured() {
        let engine = FilterEngine::new();
        let settings = AppSettings {
            flood_max_per_second: 1,
            flood_exempt_paid_events: true,
            ..Default::default()
        };

        let g1 = make_msg(Platform::TikTok, "donor", "Rose", EventType::Gift);
        let g2 = make_msg(Platform::TikTok, "donor", "Rose", EventType::Gift);
        assert!(engine.evaluate(&g1, &settings, 1000).allow);
        assert!(engine.evaluate(&g2, &settings, 1010).allow);
    }

    #[test]
    fn hide_links_catches_bare_domains_without_false_positive_on_versions() {
        let engine = FilterEngine::new();
        let settings = AppSettings {
            hide_links: true,
            ..Default::default()
        };

        let ok = make_msg(Platform::YouTube, "u1", "patch v2.0 is live!", EventType::Chat);
        let link = make_msg(Platform::YouTube, "u1", "visit scam.xyz now", EventType::Chat);
        assert!(engine.evaluate(&ok, &settings, 1000).allow);
        assert!(!engine.evaluate(&link, &settings, 1200).allow);
    }

    #[test]
    fn automation_rule_triggers_highlight_pin_sound_and_tts() {
        let engine = FilterEngine::new();
        let mut settings = AppSettings::default();
        settings.rules.push(AutomationRule {
            id: "r1".to_string(),
            name: "Big Gift".to_string(),
            enabled: true,
            platform: Some(Platform::TikTok),
            event_type: Some(EventType::Gift),
            keyword_regex: None,
            min_amount: Some(50.0),
            require_mod_or_sub: false,
            highlight_color: Some("#FFD166".to_string()),
            pin_seconds: Some(15),
            play_sound: true,
            speak_tts: true,
        });

        let mut msg = make_msg(Platform::TikTok, "whale", "gg!", EventType::Gift);
        msg.extra = Some(ChatExtras {
            diamond_count: Some(100),
            ..Default::default()
        });
        let dec = engine.evaluate(&msg, &settings, 1000);
        assert!(dec.allow);
        assert_eq!(dec.highlight_color.as_deref(), Some("#FFD166"));
        assert_eq!(dec.pin_seconds, Some(15));
        assert!(dec.play_sound);
        assert!(dec.speak_tts);
    }
}
