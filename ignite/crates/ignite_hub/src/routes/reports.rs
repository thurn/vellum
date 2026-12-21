//! `POST /reports` (also at `/api/reports` relative to the dashboard root): files a bug report
//! captured from the Ignite status dashboard as a `pending_approval` root ticket labelled
//! `bug-report` and `bug-report:dashboard`, with its `screenshot.png`, `window.png` and
//! `report.json` diagnostic attachments.
//!
//! Only the private listener serves this route, and a browser authenticates with its Tailscale
//! user identity plus [`crate::auth::DASHBOARD_HEADER`], the same way ticket edits do. The public
//! read-only listener refuses it.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use ignite_core::protocol::attachments::{MAX_ATTACHMENT_BYTES, sniff_attachment};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::meta::HUB_VERSION;

use super::attachments::store_upload;
use super::{Request, Response};
use crate::attachments::AttachmentFiles;

/// The label shared by every bug report so it gets a `B` ticket ID and enters `/reports`.
const BUG_REPORT_LABEL: &str = "bug-report";

/// Distinguishes reports filed from the status dashboard from client app reports.
const DASHBOARD_REPORT_LABEL: &str = "bug-report:dashboard";

/// Maximum description length accepted, in bytes.
const MAX_DESCRIPTION_BYTES: usize = 64 * 1024;

/// Maximum title length derived from the first line of the description, in characters.
const MAX_TITLE_CHARS: usize = 80;

#[derive(Debug, Deserialize)]
struct Payload {
    description: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    page_title: Option<String>,
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    user_agent: Option<String>,
    #[serde(default)]
    viewport: Option<Viewport>,
    #[serde(default)]
    scroll: Option<Scroll>,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    selection: Option<Selection>,
    #[serde(default)]
    request_key: Option<String>,
    #[serde(default)]
    diagnostics: Option<Value>,
    #[serde(default)]
    window_png: Option<String>,
    #[serde(default)]
    screenshot_png: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Viewport {
    width: u32,
    height: u32,
    #[serde(default)]
    dpr: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Scroll {
    x: i32,
    y: i32,
}

#[derive(Debug, Deserialize, Serialize)]
struct Selection {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    #[serde(default)]
    whole: bool,
}

/// The response if this module owns the request's path.
pub fn handle(
    conn: &mut Connection,
    request: &Request,
    private: bool,
    files: &AttachmentFiles,
    now: Timestamp,
) -> Option<Response> {
    if request.path != "/reports" {
        return None;
    }
    if !private {
        return Some(failure(404, "Unknown route"));
    }
    if request.method != "POST" {
        return Some(failure(405, "use POST for /reports"));
    }
    Some(create(conn, request, files, now))
}

fn create(
    conn: &mut Connection,
    request: &Request,
    files: &AttachmentFiles,
    now: Timestamp,
) -> Response {
    let Some(writer) = &request.writer else {
        return failure(401, "Missing or unknown token");
    };
    let payload: Payload = match serde_json::from_slice(&request.body) {
        Ok(payload) => payload,
        Err(error) => return failure(400, &format!("invalid report payload: {error}")),
    };
    let description = payload.description.trim();
    if description.is_empty() {
        return failure(400, "description must not be empty");
    }
    if description.len() > MAX_DESCRIPTION_BYTES {
        return failure(400, "description is too long");
    }

    let screenshot_bytes =
        match decode_optional_png("screenshot.png", payload.screenshot_png.as_deref()) {
            Ok(bytes) => bytes,
            Err(response) => return response,
        };
    let window_bytes = match decode_optional_png("window.png", payload.window_png.as_deref()) {
        Ok(bytes) => bytes,
        Err(response) => return response,
    };

    let commit = hub_commit(conn).unwrap_or_else(|| "unknown".to_owned());
    let written = now.to_string();
    let platform = non_empty(payload.platform.as_deref())
        .unwrap_or("web")
        .to_owned();
    let url = non_empty(payload.url.as_deref()).unwrap_or("/").to_owned();

    let batch_req = build_batch(
        &payload,
        description,
        (&written, &commit, &platform, &url),
        (screenshot_bytes.is_some(), window_bytes.is_some()),
    );
    let ticket_id = match batch::apply(
        conn,
        &batch_req,
        writer.machine.as_str(),
        &writer.actor,
        now,
    ) {
        Ok(BatchOutcome::Applied(reply)) => match reply.results.into_iter().next() {
            Some(result) => result.id,
            None => return failure(500, "ticket batch returned no result"),
        },
        Ok(BatchOutcome::Conflict(_)) => return failure(409, "ticket conflict"),
        Err(error) => return failure(500, &error.to_string()),
    };

    let attached = match attach_files(
        conn,
        &ticket_id,
        &writer.actor,
        &payload,
        (&written, &commit, &platform, &url, description),
        (screenshot_bytes.as_deref(), window_bytes.as_deref()),
        files,
        now,
    ) {
        Ok(attached) => attached,
        Err(response) => return response,
    };

    Response::json(
        200,
        &json!({
            "id": ticket_id.as_str(),
            "url": format!("/{ticket_id}"),
            "attachments": attached,
        }),
    )
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

fn build_batch(
    payload: &Payload,
    description: &str,
    (written, commit, platform, url): (&str, &str, &str, &str),
    (has_screenshot, has_window): (bool, bool),
) -> BatchRequest {
    let mut facts = serde_json::Map::new();
    facts.insert("written".to_owned(), Value::String(written.to_owned()));
    facts.insert("commit".to_owned(), Value::String(commit.to_owned()));
    facts.insert("platform".to_owned(), Value::String(platform.to_owned()));
    facts.insert("source".to_owned(), Value::String("dashboard".to_owned()));
    facts.insert("url".to_owned(), Value::String(url.to_owned()));

    let mut metadata = BTreeMap::new();
    metadata.insert("bug_report".to_owned(), Value::Object(facts));

    let request_key = non_empty(payload.request_key.as_deref())
        .filter(|s| s.len() <= 128)
        .map(str::to_owned);

    BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Create {
            fields: TicketFields {
                title: Some(derive_title(description)),
                body: Some(format_body(
                    payload,
                    description,
                    written,
                    commit,
                    platform,
                    url,
                    has_screenshot,
                    has_window,
                )),
                ticket_type: Some(TicketType::Bug),
                status: Some(Status::PendingApproval),
                labels: Some(vec![
                    BUG_REPORT_LABEL.to_owned(),
                    DASHBOARD_REPORT_LABEL.to_owned(),
                ]),
                metadata: Some(metadata),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key,
        }],
    }
}

#[allow(clippy::too_many_arguments)]
fn attach_files(
    conn: &mut Connection,
    ticket_id: &ignite_core::ids::TicketId,
    actor: &str,
    payload: &Payload,
    (written, commit, platform, url, description): (&str, &str, &str, &str, &str),
    (screenshot_bytes, window_bytes): (Option<&[u8]>, Option<&[u8]>),
    files: &AttachmentFiles,
    now: Timestamp,
) -> Result<Vec<&'static str>, Response> {
    let mut attached = Vec::new();
    for (name, caption, bytes) in [
        (
            "screenshot.png",
            "Selected region on the dashboard",
            screenshot_bytes,
        ),
        ("window.png", "Full dashboard viewport", window_bytes),
    ] {
        let Some(bytes) = bytes else { continue };
        let reply = store_upload(
            conn,
            ticket_id,
            actor,
            name,
            Some(caption),
            bytes,
            files,
            now,
        );
        if reply.status != 200 {
            return Err(reply);
        }
        attached.push(name);
    }

    let report_json = serde_json::to_vec_pretty(&json!({
        "source": "dashboard",
        "written": written,
        "commit": commit,
        "platform": platform,
        "url": url,
        "page_title": payload.page_title,
        "user_agent": payload.user_agent,
        "viewport": payload.viewport,
        "scroll": payload.scroll,
        "theme": payload.theme,
        "selection": payload.selection,
        "description": description,
        "diagnostics": payload.diagnostics,
    }))
    .unwrap_or_default();
    if !report_json.is_empty() {
        let reply = store_upload(
            conn,
            ticket_id,
            actor,
            "report.json",
            Some("Dashboard report metadata and diagnostics"),
            &report_json,
            files,
            now,
        );
        if reply.status == 200 {
            attached.push("report.json");
        }
    }
    Ok(attached)
}

fn hub_commit(conn: &Connection) -> Option<String> {
    conn.query_row(
        "SELECT value FROM meta WHERE key = ?1",
        [HUB_VERSION],
        |row| row.get::<_, String>(0),
    )
    .optional()
    .ok()
    .flatten()
    .filter(|value| !value.trim().is_empty())
}

fn derive_title(description: &str) -> String {
    let first_line = description
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("Dashboard bug report");
    let count = first_line.chars().count();
    if count <= MAX_TITLE_CHARS {
        first_line.to_owned()
    } else {
        let prefix: String = first_line.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{}…", prefix.trim_end())
    }
}

#[allow(clippy::too_many_arguments)]
fn format_body(
    payload: &Payload,
    description: &str,
    written: &str,
    commit: &str,
    platform: &str,
    url: &str,
    has_screenshot: bool,
    has_window: bool,
) -> String {
    let mut lines = vec![
        "Bug report filed from the status dashboard.".to_owned(),
        String::new(),
        format!("- Written: {written}"),
        format!("- Build commit: {commit}"),
        format!("- Platform: {platform}"),
        format!("- Page: {url}"),
    ];
    if let Some(title) = payload
        .page_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        lines.push(format!("- Page title: {title}"));
    }
    if let Some(vp) = &payload.viewport {
        let dpr = vp.dpr.map(|d| format!(" @{d:.2}x")).unwrap_or_default();
        let theme = payload
            .theme
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|t| format!(" ({t} theme)"))
            .unwrap_or_default();
        lines.push(format!(
            "- Viewport: {}×{}{dpr}{theme}",
            vp.width, vp.height
        ));
    } else if let Some(theme) = payload
        .theme
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        lines.push(format!("- Theme: {theme}"));
    }
    if let Some(scroll) = &payload.scroll {
        lines.push(format!("- Scroll: {}, {}", scroll.x, scroll.y));
    }
    if let Some(sel) = &payload.selection {
        if sel.whole {
            lines.push("- Selection: whole window".to_owned());
        } else {
            lines.push(format!(
                "- Selection: {:.0},{:.0} {:.0}×{:.0}",
                sel.x, sel.y, sel.width, sel.height
            ));
        }
    }
    lines.push(String::new());
    lines.push("## What the player said".to_owned());
    lines.push(String::new());
    lines.push(description.to_owned());
    if has_screenshot || has_window {
        lines.push(String::new());
        if has_screenshot {
            lines.push("![Screenshot](attachment:screenshot.png)".to_owned());
        }
        if has_window {
            lines.push("![Window](attachment:window.png)".to_owned());
        }
    }
    lines.join("\n")
}

fn decode_optional_png(name: &str, encoded: Option<&str>) -> Result<Option<Vec<u8>>, Response> {
    let Some(raw) = encoded.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let b64 = raw.strip_prefix("data:image/png;base64,").unwrap_or(raw);
    let bytes =
        decode_base64(b64).ok_or_else(|| failure(400, &format!("{name} is not valid base64")))?;
    if bytes.len() as u64 > MAX_ATTACHMENT_BYTES {
        return Err(failure(
            413,
            &format!("{name} exceeds attachment size limit"),
        ));
    }
    let Some(info) = sniff_attachment(name, &bytes) else {
        return Err(failure(415, &format!("{name} must be a PNG image")));
    };
    if !info.media_type.starts_with("image/") {
        return Err(failure(415, &format!("{name} must be a PNG image")));
    }
    Ok(Some(bytes))
}

/// Decodes standard base64 (ignoring ASCII whitespace).
fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    let mut padding = 0u8;
    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            padding += 1;
            if padding > 2 {
                return None;
            }
            continue;
        }
        if padding > 0 {
            return None;
        }
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    if padding > 0 && !(bits as usize + (padding as usize * 6)).is_multiple_of(8) {
        return None;
    }
    if bits >= 6 {
        return None;
    }
    Some(out)
}

fn failure(status: u16, message: &str) -> Response {
    Response::json(status, &json!({ "error": message }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decoder_round_trips_and_rejects_bad_input() {
        assert_eq!(decode_base64(""), Some(Vec::new()));
        assert_eq!(decode_base64("Zg=="), Some(b"f".to_vec()));
        assert_eq!(decode_base64("Zm8="), Some(b"fo".to_vec()));
        assert_eq!(decode_base64("Zm9v"), Some(b"foo".to_vec()));
        assert_eq!(decode_base64("Zm9v\nYmFy"), Some(b"foobar".to_vec()));
        assert_eq!(decode_base64("!!!"), None);
        assert_eq!(decode_base64("Z==="), None);
        assert_eq!(decode_base64("Z"), None);
    }

    #[test]
    fn title_uses_first_non_empty_line_and_truncates() {
        assert_eq!(
            derive_title("\n  Header wraps on mobile\nMore details"),
            "Header wraps on mobile"
        );
        let long = "a".repeat(120);
        let title = derive_title(&long);
        assert_eq!(title.chars().count(), MAX_TITLE_CHARS);
        assert!(title.ends_with('…'));
    }
}
