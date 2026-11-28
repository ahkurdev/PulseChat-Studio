use crate::{MessageSink, TelemetryReporter};
use chat_core::{
    sanitize_hex_color, ChatExtras, ChatMessage, ConnectionStatus, EmoteSpan, EventType, Platform,
};
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use rand::Rng;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub async fn run_twitch(
    target: String,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    let channel = normalize_channel(&target);
    if channel.is_empty() {
        return Err("Invalid Twitch channel name".to_string());
    }

    let start = Instant::now();
    let (ws_stream, _) = connect_async("wss://irc-ws.chat.twitch.tv:443")
        .await
        .map_err(|e| format!("Twitch WebSocket failed: {}", e))?;

    let (mut write, mut read) = ws_stream.split();

    let nick = format!("justinfan{}", rand::rng().random_range(10000..99999));
    for cmd in [
        "CAP REQ :twitch.tv/tags twitch.tv/commands",
        "PASS SCHMOOPIIE",
        &format!("NICK {}", nick),
        &format!("JOIN #{}", channel),
    ] {
        write
            .send(Message::Text(cmd.into()))
            .await
            .map_err(|e| format!("Twitch handshake failed: {}", e))?;
    }

    // Fetch 7TV global emotes best-effort (non-blocking)
    let global_7tv = fetch_7tv_global_emotes().await.unwrap_or_default();
    let mut channel_7tv: HashMap<String, String> = HashMap::new();
    let mut room_id_fetched = false;

    let connect_ms = start.elapsed().as_millis() as u64;
    telemetry.report(ConnectionStatus::Connected, Some(connect_ms), 0, 8, None);

    let mut heartbeat = tokio::time::interval(Duration::from_secs(60));
    heartbeat.tick().await;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = write.send(Message::Text("PART".into())).await;
                return Ok(());
            }
            _ = heartbeat.tick() => {
                if write.send(Message::Text("PING :pulsechat".into())).await.is_err() {
                    return Err("Twitch keepalive failed".to_string());
                }
            }
            frame = read.next() => {
                match frame {
                    Some(Ok(Message::Text(text))) => {
                        for line in text.lines() {
                            if line.starts_with("PING") {
                                let reply = line.replacen("PING", "PONG", 1);
                                let _ = write.send(Message::Text(reply.into())).await;
                                continue;
                            }
                            if let Some((msg, maybe_room_id)) = parse_irc_line(line, &global_7tv, &channel_7tv) {
                                if !room_id_fetched {
                                    if let Some(rid) = maybe_room_id {
                                        room_id_fetched = true;
                                        if let Ok(ch_emotes) = fetch_7tv_channel_emotes(&rid).await {
                                            channel_7tv = ch_emotes;
                                        }
                                    }
                                }
                                sink(msg);
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        return Err("Twitch IRC disconnected".to_string());
                    }
                    Some(Err(e)) => return Err(format!("Twitch IRC error: {}", e)),
                    _ => {}
                }
            }
        }
    }
}

pub fn normalize_channel(raw: &str) -> String {
    raw.trim()
        .trim_start_matches("https://www.twitch.tv/")
        .trim_start_matches("https://twitch.tv/")
        .trim_start_matches('#')
        .split(['/', '?'])
        .next()
        .unwrap_or("")
        .to_lowercase()
}

pub fn parse_irc_line(
    line: &str,
    global_7tv: &HashMap<String, String>,
    channel_7tv: &HashMap<String, String>,
) -> Option<(ChatMessage, Option<String>)> {
    if !line.contains(" PRIVMSG ") {
        return None;
    }

    let (tags_str, rest) = if let Some(stripped) = line.strip_prefix('@') {
        let (t, r) = stripped.split_once(' ')?;
        (t, r)
    } else {
        ("", line)
    };

    let mut tags: HashMap<&str, &str> = HashMap::new();
    for pair in tags_str.split(';') {
        if let Some((k, v)) = pair.split_once('=') {
            tags.insert(k, v);
        }
    }

    let prefix_nick = rest
        .strip_prefix(':')
        .and_then(|s| s.split('!').next())
        .unwrap_or("unknown");

    let msg_idx = rest.find(" PRIVMSG ")?;
    let after_privmsg = &rest[msg_idx + " PRIVMSG ".len()..];
    let (_, raw_message) = after_privmsg.split_once(" :")?;
    let message = raw_message.trim_end_matches('\r').to_string();

    let display_name = tags
        .get("display-name")
        .copied()
        .filter(|s| !s.is_empty())
        .unwrap_or(prefix_nick)
        .replace("\\s", " ");

    let badges: Vec<String> = tags
        .get("badges")
        .copied()
        .unwrap_or("")
        .split(',')
        .filter(|b| !b.is_empty())
        .filter_map(|b| b.split('/').next())
        .map(|s| s.to_string())
        .collect();

    let is_broadcaster = badges.iter().any(|b| b == "broadcaster");
    let is_moderator = tags.get("mod").copied() == Some("1") || badges.iter().any(|b| b == "moderator");
    let is_subscriber =
        tags.get("subscriber").copied() == Some("1") || badges.iter().any(|b| b == "subscriber");

    let bits = tags.get("bits").and_then(|b| b.parse::<u64>().ok());
    let event_type = if bits.unwrap_or(0) > 0 {
        EventType::Cheers
    } else {
        EventType::Chat
    };

    let mut emotes = parse_twitch_emotes_tag(tags.get("emotes").copied().unwrap_or(""), &message);
    if emotes.is_empty() && (!global_7tv.is_empty() || !channel_7tv.is_empty()) {
        emotes = match_word_emotes(&message, global_7tv, channel_7tv);
    }

    let ts = tags
        .get("tmi-sent-ts")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or_else(|| Utc::now().timestamp_millis());

    let id = tags
        .get("id")
        .copied()
        .filter(|s| !s.is_empty())
        .map(|s| format!("tw-{}", s))
        .unwrap_or_else(|| format!("tw-{}", Uuid::new_v4()));

    let room_id = tags.get("room-id").map(|s| s.to_string());
    let color = sanitize_hex_color(tags.get("color").copied().unwrap_or("#9146FF"), "#9146FF");

    let extra = bits.map(|b| ChatExtras {
        bits: Some(b),
        amount_numeric: Some(b as f64),
        ..Default::default()
    });

    Some((
        ChatMessage {
            id,
            platform: Platform::Twitch,
            username: display_name,
            avatar: String::new(),
            message,
            timestamp: ts,
            badges,
            color,
            is_moderator,
            is_subscriber,
            is_verified: false,
            is_broadcaster,
            event_type,
            emotes,
            extra,
        },
        room_id,
    ))
}

fn parse_twitch_emotes_tag(tag: &str, msg: &str) -> Vec<EmoteSpan> {
    if tag.is_empty() {
        return Vec::new();
    }
    let char_len = msg.chars().count();
    let mut spans = Vec::new();
    for entry in tag.split('/') {
        let Some((id, ranges)) = entry.split_once(':') else {
            continue;
        };
        for range in ranges.split(',') {
            let Some((s, e)) = range.split_once('-') else {
                continue;
            };
            if let (Ok(start), Ok(end)) = (s.parse::<usize>(), e.parse::<usize>()) {
                if start <= end && end < char_len {
                    let name: String = msg.chars().skip(start).take(end - start + 1).collect();
                    spans.push(EmoteSpan {
                        id: id.to_string(),
                        name,
                        url: format!(
                            "https://static-cdn.jtvnw.net/emoticons/v2/{}/default/dark/2.0",
                            id
                        ),
                        start,
                        end,
                    });
                }
            }
        }
    }
    spans.sort_by_key(|e| e.start);
    spans
}

fn match_word_emotes(
    msg: &str,
    global_7tv: &HashMap<String, String>,
    channel_7tv: &HashMap<String, String>,
) -> Vec<EmoteSpan> {
    let mut spans = Vec::new();
    let mut char_idx = 0usize;
    for part in msg.split(' ') {
        let part_len = part.chars().count();
        if let Some(url) = channel_7tv.get(part).or_else(|| global_7tv.get(part)) {
            if part_len > 0 {
                spans.push(EmoteSpan {
                    id: format!("7tv-{}", part),
                    name: part.to_string(),
                    url: url.clone(),
                    start: char_idx,
                    end: char_idx + part_len - 1,
                });
            }
        }
        char_idx += part_len + 1;
    }
    spans
}

async fn fetch_7tv_global_emotes() -> Result<HashMap<String, String>, ()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
        .map_err(|_| ())?;
    let val: serde_json::Value = client
        .get("https://7tv.io/v3/emote-sets/global")
        .send()
        .await
        .map_err(|_| ())?
        .json()
        .await
        .map_err(|_| ())?;
    Ok(extract_7tv_map(&val))
}

async fn fetch_7tv_channel_emotes(room_id: &str) -> Result<HashMap<String, String>, ()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
        .map_err(|_| ())?;
    let val: serde_json::Value = client
        .get(format!("https://7tv.io/v3/users/twitch/{}", room_id))
        .send()
        .await
        .map_err(|_| ())?
        .json()
        .await
        .map_err(|_| ())?;
    Ok(val
        .get("emote_set")
        .map(extract_7tv_map)
        .unwrap_or_default())
}

fn extract_7tv_map(val: &serde_json::Value) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(emotes) = val.get("emotes").and_then(|e| e.as_array()) {
        for emote in emotes {
            if let (Some(name), Some(id)) = (
                emote.get("name").and_then(|v| v.as_str()),
                emote.get("id").and_then(|v| v.as_str()),
            ) {
                map.insert(
                    name.to_string(),
                    format!("https://cdn.7tv.app/emote/{}/2x.webp", id),
                );
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_twitch_irc_with_badges_bits_and_emotes() {
        let raw = "@badge-info=;badges=moderator/1,subscriber/12;color=#FF4500;display-name=Ahkur;emotes=25:0-4;id=abc-123;mod=1;room-id=9988;subscriber=1;tmi-sent-ts=1700000000000;bits=250 :ahkur!ahkur@ahkur.tmi.twitch.tv PRIVMSG #xqc :Kappa nice play!";
        let empty = HashMap::new();
        let (msg, rid) = parse_irc_line(raw, &empty, &empty).unwrap();
        assert_eq!(msg.username, "Ahkur");
        assert_eq!(msg.event_type, EventType::Cheers);
        assert!(msg.is_moderator);
        assert!(msg.is_subscriber);
        assert_eq!(msg.extra.unwrap().bits, Some(250));
        assert_eq!(msg.emotes.len(), 1);
        assert_eq!(msg.emotes[0].name, "Kappa");
        assert_eq!(rid.as_deref(), Some("9988"));
    }
}
