use url::Url;

/// Allows only valid `https://` URLs (useful for avatars, emotes, and external links).
/// Rejects `javascript:`, `data:`, `file:`, `http:`, or malformed strings.
pub fn sanitize_https_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    match Url::parse(trimmed) {
        Ok(u) if u.scheme().eq_ignore_ascii_case("https") && u.host_str().is_some() => {
            u.to_string()
        }
        _ => String::new(),
    }
}

/// Allows `http://` or `https://` URLs for explicit user-initiated `open_external`.
pub fn is_safe_external_url(raw: &str) -> bool {
    match Url::parse(raw.trim()) {
        Ok(u) => {
            (u.scheme().eq_ignore_ascii_case("https") || u.scheme().eq_ignore_ascii_case("http"))
                && u.host_str().is_some()
        }
        Err(_) => false,
    }
}

/// Validates hex color strings (`#RGB`, `#RRGGBB`, `#RRGGBBAA`) with fallback.
pub fn sanitize_hex_color(raw: &str, fallback: &str) -> String {
    let s = raw.trim();
    let valid = s.starts_with('#')
        && matches!(s.len(), 4 | 7 | 9)
        && s[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valid {
        s.to_string()
    } else {
        fallback.to_string()
    }
}

/// Escapes RFC-4180 CSV field and neutralizes spreadsheet formula injection (`=`, `+`, `-`, `@`).
pub fn sanitize_csv_cell(raw: &str) -> String {
    let neutralized = if raw.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{}", raw)
    } else {
        raw.to_string()
    };
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{}\"", escaped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_https_url_blocks_xss_and_insecure_schemes() {
        assert_eq!(sanitize_https_url("javascript:alert(1)"), "");
        assert_eq!(sanitize_https_url("data:text/html,<script>"), "");
        assert_eq!(sanitize_https_url("http://example.com/a.png"), "");
        assert_eq!(
            sanitize_https_url("https://cdn.example.com/avatar.png"),
            "https://cdn.example.com/avatar.png"
        );
    }

    #[test]
    fn sanitize_csv_cell_prevents_formula_injection_and_escapes_quotes() {
        assert_eq!(sanitize_csv_cell("=CMD()"), "\"'=CMD()\"");
        assert_eq!(sanitize_csv_cell("+1+1"), "\"'+1+1\"");
        assert_eq!(sanitize_csv_cell("hello \"world\""), "\"hello \"\"world\"\"\"");
    }

    #[test]
    fn sanitize_hex_color_rejects_css_injection() {
        assert_eq!(sanitize_hex_color("#9146FF", "#FFFFFF"), "#9146FF");
        assert_eq!(
            sanitize_hex_color("red; background:url(x)", "#FFFFFF"),
            "#FFFFFF"
        );
    }
}
