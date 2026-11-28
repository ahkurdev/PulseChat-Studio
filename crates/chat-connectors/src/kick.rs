use crate::{MessageSink, TelemetryReporter};
use chat_core::{
    sanitize_hex_color, sanitize_https_url, ChatMessage, ConnectionStatus, EmoteSpan, EventType,
    Platform,
};
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use regex::Regex;
use serde_json::Value;
use std::time::{Duration, Instant};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const PUSHER_URL: &str =
    "wss://ws-us2.pusher.com/app/34bf7a0ff419a2a775b9?protocol=7&client=js&version=8.4.0&flash=false";

pub async fn run_kick(
    target: String,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    let slug = normalize_kick_slug(&target);
    if slug.is_empty() {
        return Err("Invalid Kick channel slug".to_string());
    }

    let start = Instant::now();
    let chatroom_id = resolve_chatroom_id(&slug).await?;

    let (ws_stream, _) = connect_async(PUSHER_URL)
        .await
        .map_err(|e| format!("Kick Pusher connection failed: {}", e))?;
    let (mut write, mut read) = ws_stream.split();

    let mut subscribed = false;
    let mut heartbeat = tokio::time::interval(Duration::from_secs(30));
    heartbeat.tick().await;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            _ = heartbeat.tick() => {
                if subscribed {
                    let ping = serde_json::json!({ "event": "pusher:ping", "data": {} }).to_string();
                    if write.send(Message::Text(ping.into())).await.is_err() {
                        return Err("Kick heartbeat failed".to_string());
                    }
                }
            }
            frame = read.next() => {
                match frame {
                    Some(Ok(Message::Text(txt))) => {
                        let Ok(val) = serde_json::from_str::<Value>(&txt) else { continue };
                        let event = val.get("event").and_then(|v| v.as_str()).unwrap_or("");

                        if event == "pusher:connection_established" {
                            let sub = serde_json::json!({
                                "event": "pusher:subscribe",
                                "data": {
                                    "auth": "",
                                    "channel": format!("chatrooms.{}.v2", chatroom_id)
                                }
                            })
                            .to_string();
                            write.send(Message::Text(sub.into())).await
                                .map_err(|e| format!("Kick subscribe failed: {}", e))?;
                            continue;
                        }

                        if event == "pusher_internal:subscription_succeeded" {
                            subscribed = true;
                            let ms = start.elapsed().as_millis() as u64;
                            telemetry.report(ConnectionStatus::Connected, Some(ms), 0, 8, None);
                            continue;
                        }

                        if event == "App\\Events\\ChatMessageEvent"
                            || event == "App\\Events\\MessageCreated"
                            || event == "App\\Events\\SubscriptionEvent"
                            || event == "App\\Events\\GiftedSubscriptionsEvent"
                        {
                            let payload = match val.get("data") {
                                Some(Value::String(s)) => serde_json::from_str::<Value>(s).unwrap_or(Value::Null),
                                Some(other) => other.clone(),
                                None => Value::Null,
                            };
                            if let Some(msg) = parse_kick_payload(&payload, event) {
                                sink(msg);
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        return Err("Kick WebSocket closed".to_string());
                    }
                    Some(Err(e)) => return Err(format!("Kick WebSocket error: {}", e)),
                    _ => {}
                }
            }
        }
    }
}

pub fn normalize_kick_slug(raw: &str) -> String {
    raw.trim()
        .trim_start_matches("https://www.kick.com/")
        .trim_start_matches("https://kick.com/")
        .trim_start_matches("http://kick.com/")
        .split(['/', '?'])
        .next()
        .unwrap_or("")
        .to_lowercase()
}

async fn resolve_chatroom_id(slug: &str) -> Result<u64, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| e.to_string())?;

    let endpoints = [
        format!("https://kick.com/api/v2/channels/{}", slug),
        format!("https://kick.com/api/v1/channels/{}", slug),
        format!("https://kick.com/api/v2/channels/{}/livestream", slug),
    ];

    let mut last_err = String::new();
    for url in endpoints {
        match client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
        {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(json) = resp.json::<Value>().await {
                        if let Some(id) = json
                            .pointer("/chatroom/id")
                            .and_then(|v| v.as_u64())
                            .or_else(|| json.pointer("/data/chatroom/id").and_then(|v| v.as_u64()))
                        {
                            return Ok(id);
                        }
                    }
                } else {
                    last_err = format!("Kick API returned HTTP {}", resp.status());
                }
            }
            Err(e) => last_err = e.to_string(),
        }
    }

    Err(if last_err.is_empty() {
        "Channel not found or blocked by Kick".to_string()
    } else {
        last_err
    })
}

pub fn parse_kick_payload(payload: &Value, event: &str) -> Option<ChatMessage> {
    let msg_obj = payload
        .get("message")
        .or_else(|| payload.pointer("/data/message"))
        .unwrap_or(payload);

    let sender = msg_obj.get("sender").or_else(|| payload.get("sender"))?;
    let username = sender
        .get("username")
        .or_else(|| sender.get("slug"))
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_string();

    let raw_content = msg_obj
        .get("content")
        .or_else(|| payload.get("content"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let event_type = if event.contains("Subscription") || event.contains("GiftedSubscriptions") {
        EventType::Subscription
    } else {
        EventType::Chat
    };

    let message = if raw_content.is_empty() && event_type == EventType::Subscription {
        "Subscribed on Kick!".to_string()
    } else if raw_content.is_empty() {
        return None;
    } else {
        raw_content.to_string()
    };

    let identity = sender.get("identity").unwrap_or(&Value::Null);
    let raw_badges = identity
        .get("badges")
        .or_else(|| sender.get("badges"))
        .and_then(|b| b.as_array())
        .cloned()
        .unwrap_or_default();

    // Kick sends badges as objects ({ type: "moderator", text: "Moderator" }) or strings
    let badges: Vec<String> = raw_badges
        .iter()
        .filter_map(|b| {
            if let Some(s) = b.as_str() {
                Some(s.to_string())
            } else {
                b.get("type")
                    .or_else(|| b.get("text"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            }
        })
        .collect();

    let is_broadcaster = badges.iter().any(|b| b.eq_ignore_ascii_case("broadcaster"));
    let is_moderator = badges.iter().any(|b| b.eq_ignore_ascii_case("moderator"));
    let is_subscriber = badges
        .iter()
        .any(|b| b.eq_ignore_ascii_case("subscriber") || b.eq_ignore_ascii_case("og"));

    let color = sanitize_hex_color(
        identity
            .get("color")
            .and_then(|c| c.as_str())
            .unwrap_or("#53FC18"),
        "#53FC18",
    );

    let avatar = sanitize_https_url(
        sender
            .get("profile_pic")
            .or_else(|| sender.get("avatar"))
            .and_then(|a| a.as_str())
            .unwrap_or(""),
    );

    let ts = msg_obj
        .get("created_at")
        .and_then(|v| {
            v.as_i64().or_else(|| {
                v.as_str()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|d| d.timestamp_millis())
            })
        })
        .unwrap_or_else(|| Utc::now().timestamp_millis());

    let id = msg_obj
        .get("id")
        .and_then(|v| v.as_str())
        .map(|s| format!("kc-{}", s))
        .unwrap_or_else(|| format!("kc-{}", Uuid::new_v4()));

    let (clean_msg, emotes) = extract_kick_emotes(&message);

    Some(ChatMessage {
        id,
        platform: Platform::Kick,
        username,
        avatar,
        message: clean_msg,
        timestamp: ts,
        badges,
        color,
        is_moderator,
        is_subscriber,
        is_verified: false,
        is_broadcaster,
        event_type,
        emotes,
        extra: None,
    })
}

fn extract_kick_emotes(msg: &str) -> (String, Vec<EmoteSpan>) {
    let re = Regex::new(r"\[emote:(\d+):([^\]]+)\]").unwrap();
    if !re.is_match(msg) {
        return (msg.to_string(), Vec::new());
    }
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut last_end = 0usize;
    for cap in re.captures_iter(msg) {
        let m = cap.get(0).unwrap();
        out.push_str(&msg[last_end..m.start()]);
        let id = &cap[1];
        let name = &cap[2];
        let start = out.chars().count();
        out.push_str(name);
        let end = out.chars().count().saturating_sub(1);
        spans.push(EmoteSpan {
            id: id.to_string(),
            name: name.to_string(),
            url: format!("https://files.kick.com/emotes/{}/fullsize", id),
            start,
            end,
        });
        last_end = m.end();
    }
    out.push_str(&msg[last_end..]);
    (out, spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kick_object_badges_and_emotes() {
        let json: Value = serde_json::json!({
            "id": "m-1",
            "content": "GG [emote:37221:KEKW]!",
            "created_at": "2026-10-15T10:00:00Z",
            "sender": {
                "username": "RajaKick",
                "identity": {
                    "color": "#53FC18",
                    "badges": [{ "type": "moderator", "text": "Moderator" }]
                }
            }
        });

        let msg = parse_kick_payload(&json, "App\\Events\\ChatMessageEvent").unwrap();
        assert_eq!(msg.username, "RajaKick");
        assert!(msg.is_moderator);
        assert_eq!(msg.message, "GG KEKW!");
        assert_eq!(msg.emotes.len(), 1);
        assert_eq!(msg.emotes[0].id, "37221");
    }
}
