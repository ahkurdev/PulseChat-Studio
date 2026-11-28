use crate::proto_wire::{decode_fields, encode_bytes_field, encode_varint_field, WireValue};
use crate::{MessageSink, TelemetryReporter};
use chat_core::{
    sanitize_https_url, ChatExtras, ChatMessage, ConnectionStatus, EventType, Platform,
};
use chrono::Utc;
use flate2::read::GzDecoder;
use futures_util::{SinkExt, StreamExt};
use regex::Regex;
use serde_json::Value;
use std::io::Read;
use std::time::{Duration, Instant};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub fn normalize_tiktok_username(raw: &str) -> String {
    raw.trim()
        .trim_start_matches("https://www.tiktok.com/@")
        .trim_start_matches("https://tiktok.com/@")
        .trim_start_matches('@')
        .split(['/', '?'])
        .next()
        .unwrap_or("")
        .to_string()
}

/// Normalizes TikTok timestamps that may arrive as seconds (10 digits) or milliseconds (13 digits).
pub fn normalize_tiktok_timestamp(raw: i64) -> i64 {
    if raw <= 0 {
        Utc::now().timestamp_millis()
    } else if raw < 10_000_000_000 {
        raw.saturating_mul(1000)
    } else {
        raw
    }
}

pub async fn run_tiktok(
    target: String,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    let unique_id = normalize_tiktok_username(&target);
    if unique_id.is_empty() {
        return Err("Invalid TikTok username".to_string());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?;

    let start = Instant::now();
    let room_id = resolve_room_id(&client, &unique_id).await?;

    // Fetch signed Webcast WebSocket URL from EulerStream public webcast route
    let fetch_url = format!(
        "https://tiktok.eulerstream.com/webcast/fetch?room_id={}&client=ttlive-node",
        room_id
    );
    let resp = client
        .get(&fetch_url)
        .header("User-Agent", UA)
        .send()
        .await
        .map_err(|e| format!("TikTok webcast fetch failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("TikTok sign server returned HTTP {}", resp.status()));
    }

    let tt_cookie = resp
        .headers()
        .get("x-set-tt-cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    let initial = decode_proto_fetch_result(&bytes);

    let ws_url = initial
        .push_server
        .clone()
        .filter(|u| u.starts_with("ws"))
        .ok_or_else(|| "TikTok webcast WebSocket URL missing from response".to_string())?;

    let mut full_ws = ws_url;
    if !initial.cursor.is_empty() && !full_ws.contains("cursor=") {
        let sep = if full_ws.contains('?') { '&' } else { '?' };
        full_ws.push_str(&format!("{}cursor={}", sep, initial.cursor));
    }

    let mut request = tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(full_ws)
        .map_err(|e| format!("Invalid TikTok WS URL: {}", e))?;
    if !tt_cookie.is_empty() {
        if let Ok(hv) = tt_cookie.parse() {
            request.headers_mut().insert("Cookie", hv);
        }
    }

    let (ws_stream, _) = connect_async(request)
        .await
        .map_err(|e| format!("TikTok WebSocket connect failed: {}", e))?;
    let (mut write, mut read) = ws_stream.split();

    telemetry.report(
        ConnectionStatus::Connected,
        Some(start.elapsed().as_millis() as u64),
        0,
        8,
        None,
    );

    for (method, payload) in initial.messages {
        if let Some(msg) = parse_webcast_message(&method, &payload) {
            sink(msg);
        }
    }

    let mut heartbeat = tokio::time::interval(Duration::from_secs(10));
    heartbeat.tick().await;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            _ = heartbeat.tick() => {
                let mut hb = Vec::new();
                encode_bytes_field(7, b"hb", &mut hb);
                if write.send(Message::Binary(hb.into())).await.is_err() {
                    return Err("TikTok heartbeat failed".to_string());
                }
            }
            frame = read.next() => {
                match frame {
                    Some(Ok(Message::Binary(bin))) => {
                        let (log_id, resp_bytes) = unwrap_push_frame(&bin);
                        if !resp_bytes.is_empty() {
                            let decoded = decode_proto_fetch_result(&resp_bytes);
                            if !decoded.internal_ext.is_empty() && decoded.need_ack {
                                let ack = build_ack_frame(log_id, decoded.internal_ext.as_bytes());
                                let _ = write.send(Message::Binary(ack.into())).await;
                            }
                            for (method, payload) in decoded.messages {
                                if let Some(msg) = parse_webcast_message(&method, &payload) {
                                    sink(msg);
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        return Err("TikTok WebSocket disconnected".to_string());
                    }
                    Some(Err(e)) => return Err(format!("TikTok WebSocket error: {}", e)),
                    _ => {}
                }
            }
        }
    }
}

async fn resolve_room_id(client: &reqwest::Client, unique_id: &str) -> Result<String, String> {
    let html_url = format!("https://www.tiktok.com/@{}/live", unique_id);
    if let Ok(resp) = client
        .get(&html_url)
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
    {
        if let Ok(html) = resp.text().await {
            let sigi_re = Regex::new(r#"<script id="SIGI_STATE" type="application/json">(.*?)</script>"#).unwrap();
            if let Some(cap) = sigi_re.captures(&html) {
                if let Ok(json) = serde_json::from_str::<Value>(&cap[1]) {
                    if let Some(rid) = json
                        .pointer("/LiveRoom/liveRoomUserInfo/user/roomId")
                        .or_else(|| json.pointer("/LiveRoom/liveRoomUserInfo/liveRoom/roomId"))
                        .and_then(|v| v.as_str())
                    {
                        let status = json
                            .pointer("/LiveRoom/liveRoomUserInfo/liveRoom/status")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(2);
                        if status == 4 {
                            return Err(format!("@{} is currently offline on TikTok", unique_id));
                        }
                        return Ok(rid.to_string());
                    }
                }
            }
            let rid_re = Regex::new(r#""roomId"\s*:\s*"(\d+)""#).unwrap();
            if let Some(c) = rid_re.captures(&html) {
                return Ok(c[1].to_string());
            }
        }
    }

    let api_url = format!(
        "https://www.tiktok.com/api-live/user/room/?aid=1988&uniqueId={}&sourceType=54",
        unique_id
    );
    let resp = client
        .get(&api_url)
        .send()
        .await
        .map_err(|e| format!("TikTok room lookup failed: {}", e))?;
    let json: Value = resp.json().await.map_err(|e| e.to_string())?;
    let status = json
        .pointer("/data/liveRoom/status")
        .and_then(|v| v.as_i64())
        .unwrap_or(4);
    if status == 4 {
        return Err(format!("@{} is currently offline on TikTok", unique_id));
    }
    json.pointer("/data/user/roomId")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Could not find TikTok roomId (user may be offline)".to_string())
}

#[derive(Default)]
struct DecodedFetchResult {
    messages: Vec<(String, Vec<u8>)>,
    cursor: String,
    internal_ext: String,
    need_ack: bool,
    push_server: Option<String>,
}

fn decode_proto_fetch_result(bytes: &[u8]) -> DecodedFetchResult {
    let mut res = DecodedFetchResult::default();
    for f in decode_fields(bytes) {
        match (f.field_number, f.value) {
            (1, WireValue::Bytes(msg_bytes)) => {
                let mut method = String::new();
                let mut payload = Vec::new();
                for mf in decode_fields(msg_bytes) {
                    match (mf.field_number, mf.value) {
                        (1, WireValue::Bytes(b)) => {
                            method = String::from_utf8_lossy(b).to_string();
                        }
                        (2, WireValue::Bytes(b)) => payload = b.to_vec(),
                        _ => {}
                    }
                }
                if !method.is_empty() {
                    res.messages.push((method, payload));
                }
            }
            (2, WireValue::Bytes(b)) => res.cursor = String::from_utf8_lossy(b).to_string(),
            (5, WireValue::Bytes(b)) => res.internal_ext = String::from_utf8_lossy(b).to_string(),
            (9, WireValue::Varint(v)) => res.need_ack = v != 0,
            (10, WireValue::Bytes(b)) => {
                let s = String::from_utf8_lossy(b).to_string();
                if s.starts_with("ws") {
                    res.push_server = Some(s);
                }
            }
            _ => {}
        }
    }
    res
}

fn unwrap_push_frame(bytes: &[u8]) -> (u64, Vec<u8>) {
    let mut log_id = 0u64;
    let mut payload = Vec::new();
    let mut is_gzip = false;
    for f in decode_fields(bytes) {
        match (f.field_number, f.value) {
            (2, WireValue::Varint(v)) => log_id = v,
            (5, WireValue::Bytes(hdr)) => {
                for hf in decode_fields(hdr) {
                    if let (2, WireValue::Bytes(val)) = (hf.field_number, hf.value) {
                        if val == b"gzip" {
                            is_gzip = true;
                        }
                    }
                }
            }
            (8, WireValue::Bytes(b)) => payload = b.to_vec(),
            _ => {}
        }
    }
    if is_gzip && !payload.is_empty() {
        let mut dec = GzDecoder::new(&payload[..]);
        let mut out = Vec::new();
        if dec.read_to_end(&mut out).is_ok() {
            return (log_id, out);
        }
    }
    (log_id, payload)
}

fn build_ack_frame(log_id: u64, internal_ext: &[u8]) -> Vec<u8> {
    let mut frame = Vec::new();
    encode_varint_field(2, log_id, &mut frame);
    encode_bytes_field(7, b"ack", &mut frame);
    encode_bytes_field(8, internal_ext, &mut frame);
    frame
}

/// Extracts common User fields (`nickname`, `uniqueId`, `avatar`) and message text from Webcast protobuf payloads.
pub fn parse_webcast_message(method: &str, payload: &[u8]) -> Option<ChatMessage> {
    let fields = decode_fields(payload);
    let mut user_bytes: Option<&[u8]> = None;
    let mut content = String::new();
    let mut count: u32 = 1;
    let mut msg_id = String::new();
    let mut create_time = 0i64;

    match method {
        "WebcastChatMessage" => {
            for f in &fields {
                match (f.field_number, &f.value) {
                    (1, WireValue::Bytes(b)) => {
                        for cf in decode_fields(b) {
                            if let (3, WireValue::Varint(v)) = (cf.field_number, cf.value) {
                                msg_id = v.to_string();
                            } else if let (4, WireValue::Varint(v)) = (cf.field_number, cf.value) {
                                create_time = v as i64;
                            }
                        }
                    }
                    (2, WireValue::Bytes(b)) => user_bytes = Some(b),
                    (3, WireValue::Bytes(b)) => content = String::from_utf8_lossy(b).to_string(),
                    _ => {}
                }
            }
        }
        "WebcastGiftMessage" => {
            for f in &fields {
                match (f.field_number, &f.value) {
                    (1, WireValue::Bytes(b)) => {
                        for cf in decode_fields(b) {
                            if let (3, WireValue::Varint(v)) = (cf.field_number, cf.value) {
                                msg_id = v.to_string();
                            }
                        }
                    }
                    (5, WireValue::Varint(v)) => count = (*v as u32).max(1),
                    (7, WireValue::Bytes(b)) => user_bytes = Some(b),
                    (15, WireValue::Bytes(b)) => {
                        for gf in decode_fields(b) {
                            if let (16, WireValue::Bytes(nb)) = (gf.field_number, gf.value) {
                                content = String::from_utf8_lossy(nb).to_string();
                            }
                        }
                    }
                    _ => {}
                }
            }
            if content.is_empty() {
                content = format!("Sent {}x Gift", count);
            }
        }
        "WebcastLikeMessage" => {
            for f in &fields {
                match (f.field_number, &f.value) {
                    (2, WireValue::Varint(v)) => count = (*v as u32).max(1),
                    (5, WireValue::Bytes(b)) => user_bytes = Some(b),
                    _ => {}
                }
            }
            content = format!("Liked! (x{})", count);
        }
        "WebcastMemberMessage" => {
            for f in &fields {
                if let (2, WireValue::Bytes(b)) = (f.field_number, &f.value) {
                    user_bytes = Some(b);
                }
            }
            content = "Joined the stream".to_string();
        }
        _ => return None,
    }

    let (username, avatar) = user_bytes.map(extract_user_info).unwrap_or_default();
    if username.is_empty() && content.is_empty() {
        return None;
    }

    let event_type = if method == "WebcastGiftMessage" {
        EventType::Gift
    } else {
        EventType::Chat
    };

    Some(ChatMessage {
        id: if msg_id.is_empty() {
            format!("tk-{}", Uuid::new_v4())
        } else {
            format!("tk-{}", msg_id)
        },
        platform: Platform::TikTok,
        username: if username.is_empty() {
            "TikTok User".to_string()
        } else {
            username
        },
        avatar,
        message: content.clone(),
        timestamp: normalize_tiktok_timestamp(create_time),
        badges: vec![],
        color: "#FE2C55".to_string(),
        is_moderator: false,
        is_subscriber: false,
        is_verified: false,
        is_broadcaster: false,
        event_type,
        emotes: vec![],
        extra: if method == "WebcastGiftMessage" {
            Some(ChatExtras {
                gift_name: Some(content),
                gift_count: Some(count),
                event_name: Some("gift".to_string()),
                ..Default::default()
            })
        } else {
            None
        },
    })
}

fn extract_user_info(user_bytes: &[u8]) -> (String, String) {
    let mut nickname = String::new();
    let mut unique_id = String::new();
    let mut avatar = String::new();

    for f in decode_fields(user_bytes) {
        match (f.field_number, f.value) {
            (3, WireValue::Bytes(b)) => nickname = String::from_utf8_lossy(b).to_string(),
            (38, WireValue::Bytes(b)) => unique_id = String::from_utf8_lossy(b).to_string(),
            (9, WireValue::Bytes(img_bytes)) => {
                for imf in decode_fields(img_bytes) {
                    if let (1, WireValue::Bytes(u)) = (imf.field_number, imf.value) {
                        if avatar.is_empty() {
                            avatar = sanitize_https_url(&String::from_utf8_lossy(u));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let name = if !nickname.is_empty() {
        nickname
    } else {
        unique_id
    };
    (name, avatar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto_wire::encode_bytes_field;

    #[test]
    fn normalizes_seconds_and_milliseconds_timestamps() {
        assert_eq!(normalize_tiktok_timestamp(1_700_000_000), 1_700_000_000_000);
        assert_eq!(normalize_tiktok_timestamp(1_700_000_000_123), 1_700_000_000_123);
    }

    #[test]
    fn parses_synthetic_webcast_chat_message() {
        let mut user_buf = Vec::new();
        encode_bytes_field(3, b"UlfaGG", &mut user_buf);

        let mut chat_buf = Vec::new();
        encode_bytes_field(2, &user_buf, &mut chat_buf);
        encode_bytes_field(3, b"Halo bang!", &mut chat_buf);

        let msg = parse_webcast_message("WebcastChatMessage", &chat_buf).unwrap();
        assert_eq!(msg.username, "UlfaGG");
        assert_eq!(msg.message, "Halo bang!");
        assert_eq!(msg.platform, Platform::TikTok);
    }
}
