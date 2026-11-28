use crate::{MessageSink, TelemetryReporter};
use chat_core::{
    sanitize_https_url, ChatExtras, ChatMessage, ConnectionStatus, EventType, Platform,
};
use chrono::Utc;
use regex::Regex;
use serde_json::Value;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YouTubeTarget {
    VideoId(String),
    Handle(String),
}

pub fn parse_youtube_target(raw: &str) -> Option<YouTubeTarget> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    let id_re = Regex::new(r"^[a-zA-Z0-9_-]{11}$").unwrap();
    if id_re.is_match(t) {
        return Some(YouTubeTarget::VideoId(t.to_string()));
    }
    let watch_re = Regex::new(r"(?:youtube\.com|youtu\.be)/.*[?&]v=([a-zA-Z0-9_-]{11})").unwrap();
    if let Some(c) = watch_re.captures(t) {
        return Some(YouTubeTarget::VideoId(c[1].to_string()));
    }
    let short_re = Regex::new(r"(?:youtu\.be|youtube\.com/live|youtube\.com/shorts)/([a-zA-Z0-9_-]{11})").unwrap();
    if let Some(c) = short_re.captures(t) {
        return Some(YouTubeTarget::VideoId(c[1].to_string()));
    }
    let handle_url_re = Regex::new(r"youtube\.com/@([^/?#]+)").unwrap();
    if let Some(c) = handle_url_re.captures(t) {
        return Some(YouTubeTarget::Handle(c[1].to_string()));
    }
    let cleaned = t.trim_start_matches('@').split(['/', '?']).next().unwrap_or("");
    if !cleaned.is_empty() && !cleaned.contains("http") {
        return Some(YouTubeTarget::Handle(cleaned.to_string()));
    }
    None
}

pub async fn run_youtube(
    target: String,
    scrape_mode: bool,
    api_key: String,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?;

    let start = Instant::now();
    let video_id = resolve_video_id(&client, &target).await?;

    if !scrape_mode {
        run_api_mode(&client, &video_id, &api_key, start, sink, telemetry, cancel).await
    } else {
        run_scrape_mode(&client, &video_id, start, sink, telemetry, cancel).await
    }
}

async fn resolve_video_id(client: &reqwest::Client, target: &str) -> Result<String, String> {
    match parse_youtube_target(target) {
        Some(YouTubeTarget::VideoId(id)) => Ok(id),
        Some(YouTubeTarget::Handle(handle)) => {
            let url = format!("https://www.youtube.com/@{}/live", handle);
            let html = client
                .get(url)
                .header("Accept-Language", "en-US,en;q=0.9")
                .send()
                .await
                .map_err(|e| format!("YouTube lookup failed: {}", e))?
                .text()
                .await
                .map_err(|e| format!("YouTube read failed: {}", e))?;
            let re = Regex::new(r#""videoId"\s*:\s*"([a-zA-Z0-9_-]{11})""#).unwrap();
            re.captures(&html)
                .map(|c| c[1].to_string())
                .ok_or_else(|| "Channel is not live or videoId not found".to_string())
        }
        None => Err("Invalid YouTube URL or channel handle".to_string()),
    }
}

async fn run_scrape_mode(
    client: &reqwest::Client,
    video_id: &str,
    start: Instant,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    let watch_url = format!("https://www.youtube.com/watch?v={}", video_id);
    let resp = client
        .get(&watch_url)
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|e| format!("YouTube watch fetch failed: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Watch page returned HTTP {}", resp.status()));
    }
    let html = resp.text().await.map_err(|e| e.to_string())?;

    let key_re = Regex::new(r#""INNERTUBE_API_KEY"\s*:\s*"([^"]+)""#).unwrap();
    let cv_re = Regex::new(r#""INNERTUBE_CLIENT_VERSION"\s*:\s*"([^"]+)""#).unwrap();
    let mut innertube_key = key_re
        .captures(&html)
        .map(|c| c[1].to_string())
        .ok_or_else(|| "Could not locate InnerTube API key".to_string())?;
    let client_version = cv_re
        .captures(&html)
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| "2.20250101.00.00".to_string());

    let (mut continuation, mut is_replay) = extract_continuation(&html);
    if continuation.is_empty() {
        let popout_url = format!("https://www.youtube.com/live_chat?is_popout=1&v={}", video_id);
        if let Ok(pop_resp) = client
            .get(popout_url)
            .header("Accept-Language", "en-US,en;q=0.9")
            .send()
            .await
        {
            if let Ok(pop_html) = pop_resp.text().await {
                if let Some(c) = key_re.captures(&pop_html) {
                    innertube_key = c[1].to_string();
                }
                let (c2, r2) = extract_continuation(&pop_html);
                continuation = c2;
                is_replay = r2;
                if continuation.is_empty() {
                    if let Some(err_msg) = extract_live_chat_disabled_reason(&pop_html) {
                        return Err(format!("YouTube: {}", err_msg));
                    }
                }
            }
        }
    }

    if continuation.is_empty() {
        return Err("No active live chat found on this stream".to_string());
    }

    let ms = start.elapsed().as_millis() as u64;
    telemetry.report(ConnectionStatus::Connected, Some(ms), 0, 8, None);

    loop {
        if cancel.is_cancelled() {
            return Ok(());
        }
        let endpoint = if is_replay {
            "get_live_chat_replay"
        } else {
            "get_live_chat"
        };
        let url = format!(
            "https://www.youtube.com/youtubei/v1/live_chat/{}?key={}&prettyPrint=false",
            endpoint, innertube_key
        );

        let body = serde_json::json!({
            "context": {
                "client": {
                    "clientName": "WEB",
                    "clientVersion": client_version
                }
            },
            "continuation": continuation
        });

        let resp = client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("YouTube poll failed: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("YouTube poll HTTP {}", resp.status()));
        }
        let data: Value = resp.json().await.map_err(|e| e.to_string())?;

        if let Some(conts) = data
            .pointer("/continuationContents/liveChatContinuation/continuations")
            .and_then(|v| v.as_array())
        {
            if let Some(first) = conts.first() {
                if let Some(next_token) = first
                    .pointer("/invalidationContinuationData/continuation")
                    .or_else(|| first.pointer("/timedContinuationData/continuation"))
                    .or_else(|| first.pointer("/liveChatReplayContinuationData/continuation"))
                    .and_then(|v| v.as_str())
                {
                    continuation = next_token.to_string();
                }
            }
        } else if is_replay {
            return Ok(());
        }

        if let Some(actions) = data
            .pointer("/continuationContents/liveChatContinuation/actions")
            .and_then(|v| v.as_array())
        {
            for action in actions {
                if is_replay {
                    if let Some(sub_actions) =
                        action.pointer("/replayChatItemAction/actions").and_then(|v| v.as_array())
                    {
                        for a in sub_actions {
                            if let Some(msg) = parse_innertube_action(a) {
                                sink(msg);
                            }
                        }
                    }
                } else if let Some(msg) = parse_innertube_action(action) {
                    sink(msg);
                }
            }
        }

        let delay = if is_replay { 700 } else { 4000 };
        tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            _ = tokio::time::sleep(Duration::from_millis(delay)) => {}
        }
    }
}

async fn run_api_mode(
    client: &reqwest::Client,
    video_id: &str,
    api_key: &str,
    start: Instant,
    sink: MessageSink,
    telemetry: TelemetryReporter,
    cancel: CancellationToken,
) -> Result<(), String> {
    if api_key.trim().is_empty() {
        return Err("YouTube API key not configured".to_string());
    }
    let vid_url = format!(
        "https://www.googleapis.com/youtube/v3/videos?part=liveStreamingDetails&id={}&key={}",
        video_id, api_key.trim()
    );
    let resp = client.get(&vid_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("YouTube Data API error HTTP {}", resp.status()));
    }
    let vid_json: Value = resp.json().await.map_err(|e| e.to_string())?;
    let live_chat_id = vid_json
        .pointer("/items/0/liveStreamingDetails/activeLiveChatId")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Live chat not active for this video".to_string())?
        .to_string();

    telemetry.report(
        ConnectionStatus::Connected,
        Some(start.elapsed().as_millis() as u64),
        0,
        8,
        None,
    );

    let mut page_token = String::new();
    loop {
        if cancel.is_cancelled() {
            return Ok(());
        }
        let mut url = format!(
            "https://www.googleapis.com/youtube/v3/liveChat/messages?liveChatId={}&part=authorDetails,snippet&key={}",
            live_chat_id,
            api_key.trim()
        );
        if !page_token.is_empty() {
            url.push_str(&format!("&pageToken={}", page_token));
        }

        let res = client.get(&url).send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("YouTube API poll HTTP {}", res.status()));
        }
        let data: Value = res.json().await.map_err(|e| e.to_string())?;
        page_token = data
            .get("nextPageToken")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        if let Some(items) = data.get("items").and_then(|v| v.as_array()) {
            for item in items {
                if let Some(msg) = parse_api_item(item) {
                    sink(msg);
                }
            }
        }

        let poll_ms = data
            .get("pollingIntervalMillis")
            .and_then(|v| v.as_u64())
            .unwrap_or(5000)
            .max(4000);
        tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            _ = tokio::time::sleep(Duration::from_millis(poll_ms)) => {}
        }
    }
}

fn extract_yt_initial_data(html: &str) -> Option<Value> {
    let re1 = Regex::new(r#"window\["ytInitialData"\]\s*=\s*(\{[\s\S]*?\});\s*</script>"#).unwrap();
    let re2 = Regex::new(r#"var\s+ytInitialData\s*=\s*(\{[\s\S]*?\});\s*</script>"#).unwrap();
    let raw = re1
        .captures(html)
        .or_else(|| re2.captures(html))
        .map(|c| c[1].to_string())?;
    serde_json::from_str(&raw).ok()
}

fn extract_continuation(html: &str) -> (String, bool) {
    let Some(data) = extract_yt_initial_data(html) else {
        return (String::new(), false);
    };
    let conts = data
        .pointer("/contents/twoColumnWatchNextResults/conversationBar/liveChatRenderer/continuations")
        .or_else(|| data.pointer("/contents/liveChatRenderer/continuations"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    for c in conts {
        if let Some(tok) = c
            .pointer("/liveChatReplayContinuationData/continuation")
            .and_then(|v| v.as_str())
        {
            return (tok.to_string(), true);
        }
        if let Some(tok) = c
            .pointer("/invalidationContinuationData/continuation")
            .or_else(|| c.pointer("/timedContinuationData/continuation"))
            .or_else(|| c.pointer("/reloadContinuationData/continuation"))
            .and_then(|v| v.as_str())
        {
            return (tok.to_string(), false);
        }
    }
    (String::new(), false)
}

fn extract_live_chat_disabled_reason(html: &str) -> Option<String> {
    let data = extract_yt_initial_data(html)?;
    data.pointer("/contents/messageRenderer/text/runs/0/text")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub fn parse_innertube_action(action: &Value) -> Option<ChatMessage> {
    let item = action.pointer("/addChatItemAction/item")?;
    let (renderer, event_type) = if let Some(r) = item.get("liveChatTextMessageRenderer") {
        (r, EventType::Chat)
    } else if let Some(r) = item.get("liveChatPaidMessageRenderer") {
        (r, EventType::Superchat)
    } else if let Some(r) = item.get("liveChatPaidStickerRenderer") {
        (r, EventType::Gift)
    } else {
        let r = item.get("liveChatMembershipItemRenderer")?;
        (r, EventType::Subscription)
    };

    let runs = renderer
        .pointer("/message/runs")
        .or_else(|| renderer.pointer("/headerSubtext/runs"))
        .and_then(|v| v.as_array());

    let mut message = String::new();
    if let Some(runs_arr) = runs {
        for r in runs_arr {
            if let Some(t) = r.get("text").and_then(|v| v.as_str()) {
                message.push_str(t);
            } else if let Some(shortcut) = r
                .pointer("/emoji/shortcuts/0")
                .or_else(|| r.pointer("/emoji/emojiId"))
                .and_then(|v| v.as_str())
            {
                message.push_str(shortcut);
            }
        }
    }

    let amount_display = renderer
        .pointer("/purchaseAmountText/simpleText")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if message.trim().is_empty() {
        if let Some(amt) = &amount_display {
            message = format!("Superchat {}", amt);
        } else if event_type == EventType::Subscription {
            message = "Became a channel member!".to_string();
        } else {
            return None;
        }
    }

    let badges: Vec<String> = renderer
        .get("authorBadges")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|b| {
                    b.pointer("/liveChatAuthorBadgeRenderer/tooltip")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default();

    let is_moderator = badges
        .iter()
        .any(|b| b.to_lowercase().contains("moderator"));
    let is_subscriber = badges
        .iter()
        .any(|b| b.to_lowercase().contains("member"));
    let is_broadcaster = badges
        .iter()
        .any(|b| b.to_lowercase().contains("owner"));

    let avatar = sanitize_https_url(
        renderer
            .pointer("/authorPhoto/thumbnails/0/url")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
    );

    let extra = amount_display.map(|amt| ChatExtras {
        amount_display: Some(amt),
        ..Default::default()
    });

    Some(ChatMessage {
        id: renderer
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| format!("yt-{}", s))
            .unwrap_or_else(|| format!("yt-{}", Uuid::new_v4())),
        platform: Platform::YouTube,
        username: renderer
            .pointer("/authorName/simpleText")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string(),
        avatar,
        message,
        timestamp: Utc::now().timestamp_millis(),
        badges,
        color: "#FF1E39".to_string(),
        is_moderator,
        is_subscriber,
        is_verified: false,
        is_broadcaster,
        event_type,
        emotes: vec![],
        extra,
    })
}

fn parse_api_item(item: &Value) -> Option<ChatMessage> {
    let snippet = item.get("snippet")?;
    let author = item.get("authorDetails")?;
    let kind = snippet.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let event_type = match kind {
        "superChatEvent" => EventType::Superchat,
        "superStickerEvent" => EventType::Gift,
        "newSponsorEvent" | "memberMilestoneChatEvent" => EventType::Subscription,
        _ => EventType::Chat,
    };
    let amount_display = snippet
        .pointer("/superChatDetails/amountDisplayString")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let ts = snippet
        .get("publishedAt")
        .and_then(|v| v.as_str())
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.timestamp_millis())
        .unwrap_or_else(|| Utc::now().timestamp_millis());

    Some(ChatMessage {
        id: item
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| format!("yt-{}", s))
            .unwrap_or_else(|| format!("yt-{}", Uuid::new_v4())),
        platform: Platform::YouTube,
        username: author
            .get("displayName")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string(),
        avatar: sanitize_https_url(
            author
                .get("profileImageUrl")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        message: snippet
            .get("displayMessage")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        timestamp: ts,
        badges: vec![],
        color: "#FF1E39".to_string(),
        is_moderator: author.get("isChatModerator").and_then(|v| v.as_bool()).unwrap_or(false),
        is_subscriber: author.get("isChatSponsor").and_then(|v| v.as_bool()).unwrap_or(false),
        is_verified: false,
        is_broadcaster: author.get("isChatOwner").and_then(|v| v.as_bool()).unwrap_or(false),
        event_type,
        emotes: vec![],
        extra: amount_display.map(|a| ChatExtras {
            amount_display: Some(a),
            ..Default::default()
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_youtube_target_formats() {
        assert_eq!(
            parse_youtube_target("2BG9FPatcEs"),
            Some(YouTubeTarget::VideoId("2BG9FPatcEs".to_string()))
        );
        assert_eq!(
            parse_youtube_target("https://www.youtube.com/watch?v=2BG9FPatcEs&t=5s"),
            Some(YouTubeTarget::VideoId("2BG9FPatcEs".to_string()))
        );
        assert_eq!(
            parse_youtube_target("https://www.youtube.com/@GamerIndo/live"),
            Some(YouTubeTarget::Handle("GamerIndo".to_string()))
        );
        assert_eq!(
            parse_youtube_target("@GamerIndo"),
            Some(YouTubeTarget::Handle("GamerIndo".to_string()))
        );
    }

    #[test]
    fn parses_superchat_with_emoji_and_amount() {
        let action = serde_json::json!({
            "addChatItemAction": {
                "item": {
                    "liveChatPaidMessageRenderer": {
                        "id": "sc-1",
                        "authorName": { "simpleText": "Sultan" },
                        "purchaseAmountText": { "simpleText": "Rp100.000" },
                        "message": {
                            "runs": [
                                { "text": "Mantap " },
                                { "emoji": { "shortcuts": [":fire:"] } }
                            ]
                        }
                    }
                }
            }
        });
        let msg = parse_innertube_action(&action).unwrap();
        assert_eq!(msg.event_type, EventType::Superchat);
        assert_eq!(msg.message, "Mantap :fire:");
        assert_eq!(msg.extra.unwrap().amount_display.as_deref(), Some("Rp100.000"));
    }
}
