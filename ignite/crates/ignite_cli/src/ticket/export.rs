//! `ignite ticket export`: tickets with their edges, comments and history, as JSON lines.

use std::io::Write;

use ignite_core::protocol::client::{Exit, Reply};
use serde_json::Value;

use super::http::{Failure, Hub, Result, usage};
use super::ids;

/// Prints every ticket, or those under `ancestor`, one JSON line each. Standard output holds only
/// tickets, so an export that stops early says so on standard error.
pub fn run(hub: &Hub, ancestor: Option<&str>) -> Result<Reply> {
    let mut out = std::io::stdout().lock();
    match write(hub, ancestor, &mut out) {
        Ok(()) => Ok(Reply::text(Exit::Success, "")),
        // The hub refused the request itself, as for an unknown ancestor.
        Err(Stopped {
            after: None,
            failure,
        }) if failure.exit == Exit::Usage => Err(failure),
        Err(stopped) => {
            eprintln!("{}", stopped.message());
            Ok(Reply::text(stopped.failure.exit, ""))
        }
    }
}

/// An export that ended before the last ticket.
struct Stopped {
    /// The last ticket written, as it is spelled in the output.
    after: Option<String>,
    failure: Failure,
}

impl Stopped {
    fn message(&self) -> String {
        let place = match &self.after {
            Some(id) => format!("after ticket {id}"),
            None => "before the first ticket".to_owned(),
        };
        format!("the export stopped {place}: {}", self.failure.message)
    }
}

/// Writes the tickets a page at a time, so a large export is never held whole.
fn write(
    hub: &Hub,
    ancestor: Option<&str>,
    out: &mut impl Write,
) -> std::result::Result<(), Stopped> {
    let mut after = None;
    write_pages(hub, ancestor, out, &mut after).map_err(|failure| Stopped { after, failure })
}

fn write_pages(
    hub: &Hub,
    ancestor: Option<&str>,
    out: &mut impl Write,
    written: &mut Option<String>,
) -> Result<()> {
    let mut cursor = String::new();
    loop {
        let mut query = vec![];
        query.extend(ancestor.map(|id| ("ancestor", id.to_owned())));
        if !cursor.is_empty() {
            query.push(("after", cursor.clone()));
        }
        let page = hub.download(&["export"], &query)?.body;
        let mut rows = page
            .lines()
            .filter(|line| !line.trim().is_empty())
            .peekable();
        if rows.peek().is_none() {
            return Ok(());
        }
        for line in rows {
            let mut row: Value = serde_json::from_str(line).map_err(usage)?;
            let id = ticket_id(&row)?;
            if id <= cursor {
                return Err(usage("export cursor did not advance"));
            }
            cursor = id;
            ids::display(&mut row);
            writeln!(out, "{row}").map_err(usage)?;
            *written = Some(ticket_id(&row)?);
        }
    }
}

fn ticket_id(row: &Value) -> Result<String> {
    row["id"]
        .as_str()
        .or_else(|| row["ticket"]["id"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| usage("an export row has no ticket ID"))
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader};
    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc::{Receiver, channel};
    use std::thread;
    use std::time::Duration;

    use super::super::tests::Fixture;
    use super::*;

    /// A hub holding tickets `TA` and `TB`, one to a page. It starts to answer a request for the
    /// page after `TA` and then sends nothing more, the first `stalls` times. Each request's
    /// target is sent to the receiver.
    fn stalling_hub(stalls: usize) -> (Hub, Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (seen, targets) = channel();
        thread::spawn(move || {
            let mut open: Vec<TcpStream> = vec![];
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let head: Vec<String> = BufReader::new(&stream)
                    .lines()
                    .map_while(std::result::Result::ok)
                    .take_while(|line| !line.is_empty())
                    .collect();
                let Some(target) = head.first().and_then(|line| line.split(' ').nth(1)) else {
                    continue;
                };
                let body = match target.split_once("after=") {
                    None => "{\"id\":\"TA\"}\n",
                    Some((_, "TA")) => "{\"id\":\"TB\"}\n",
                    Some(_) => "",
                };
                let stall = target.ends_with("after=TA") && open.len() < stalls;
                let _ = seen.send(target.to_owned());
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                if stall {
                    open.push(stream);
                } else {
                    let _ = stream.write_all(body.as_bytes());
                }
            }
        });
        let url = format!("http://{address}");
        let mut hub = Hub::new(&url, "pj", None, "tester".to_owned(), Duration::ZERO);
        hub.stall = Duration::from_millis(500);
        (hub, targets)
    }

    #[test]
    fn a_page_that_times_out_is_asked_for_again_from_the_same_cursor() {
        let (hub, targets) = stalling_hub(1);
        let mut out = vec![];
        let done = write(&hub, None, &mut out);
        assert!(done.is_ok(), "{}", done.unwrap_err().message());
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "{\"id\":\"TA\"}\n{\"id\":\"TB\"}\n"
        );
        assert_eq!(
            targets.try_iter().collect::<Vec<_>>(),
            [
                "/pj/api/export",
                "/pj/api/export?after=TA",
                "/pj/api/export?after=TA",
                "/pj/api/export?after=TB",
            ]
        );
    }

    /// Against a real hub, whose pages arrive compressed.
    #[test]
    fn an_export_of_an_epic_prints_only_the_tickets_under_it() {
        let fixture = Fixture::new("export");
        let id = |line: &str| {
            let created = fixture.json(line);
            created["results"][0]["id"].as_str().unwrap().to_owned()
        };
        let epic = id("create Epic --type epic");
        let other = id("create Other");
        let child = id(&format!("create Child --parent {epic}"));
        let exported = |ancestor: Option<&str>| {
            let mut out = vec![];
            let done = write(&fixture.client(false), ancestor, &mut out);
            assert!(done.is_ok(), "{}", done.unwrap_err().message());
            let text = String::from_utf8(out).unwrap();
            text.lines()
                .map(|line| ticket_id(&serde_json::from_str(line).unwrap()).unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(exported(Some(&epic)), std::slice::from_ref(&child));
        let mut all = vec![epic, other, child];
        all.sort_unstable();
        assert_eq!(exported(None), all);
        let unknown = fixture.run("export --ancestor TZZZZZZ");
        assert_eq!(unknown.exit, Exit::Usage);
        assert!(unknown.text.contains("not found"), "{}", unknown.text);
    }

    #[test]
    fn an_export_that_stops_early_says_after_which_ticket() {
        let (hub, _targets) = stalling_hub(usize::MAX);
        let mut out = vec![];
        let stopped = write(&hub, None, &mut out).unwrap_err();
        assert_eq!(stopped.failure.exit, Exit::Unreachable);
        let message = stopped.message();
        assert!(
            message.starts_with("the export stopped after ticket TA: hub unavailable: timeout"),
            "{message}"
        );
        assert_eq!(String::from_utf8(out).unwrap(), "{\"id\":\"TA\"}\n");
    }
}
