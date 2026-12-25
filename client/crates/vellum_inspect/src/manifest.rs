//! Static recording manifest for packless `client test --list`.
//!
//! `record --manifest` prints one tab-separated `<name>\t<seat>\t<players>` line per entry that
//! the full pack would hold, sorted by `(name, seat)`, without playing any games. When
//! [`ENV`] points to that file, listing reads names and player counts from it instead of
//! building and opening the full recordings pack.

use std::sync::OnceLock;

use vellum_protocol::Seat;

/// The environment variable pointing to a `record --manifest` file.
pub const ENV: &str = "VELLUM_CLIENT_MANIFEST";

type Row = (String, Seat, usize);
type Entries = Vec<Row>;

fn loaded() -> Option<Result<&'static [Row], String>> {
    static MANIFEST: OnceLock<Option<Result<Entries, String>>> = OnceLock::new();
    MANIFEST
        .get_or_init(|| {
            let path = std::env::var_os(ENV)?;
            Some(parse_file(std::path::Path::new(&path)))
        })
        .as_ref()
        .map(|result| match result {
            Ok(entries) => Ok(entries.as_slice()),
            Err(why) => Err(why.clone()),
        })
}

fn parse_file(path: &std::path::Path) -> Result<Entries, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut entries = Vec::new();
    for (at, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('\t');
        let Some(name) = parts.next() else {
            return Err(format!("{}:{}: missing name", path.display(), at + 1));
        };
        let seat: u8 = parts
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("{}:{}: bad seat", path.display(), at + 1))?;
        let players: usize = parts
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("{}:{}: bad player count", path.display(), at + 1))?;
        entries.push((name.to_owned(), Seat::new(seat), players));
    }
    entries.sort_by(|a, b| (&a.0, a.1.get()).cmp(&(&b.0, b.1.get())));
    Ok(entries)
}

/// Every `(name, seat)` in the manifest, if [`ENV`] is set.
pub(crate) fn entries() -> Option<Result<Vec<(String, Seat)>, String>> {
    Some(loaded()?.map(|rows| {
        rows.iter()
            .map(|(name, seat, _)| (name.clone(), *seat))
            .collect()
    }))
}

/// The manifest's player count for `(name, seat)`, if [`ENV`] is set and holds it.
pub(crate) fn seats(name: &str, seat: Seat) -> Option<usize> {
    let rows = loaded()?.ok()?;
    let at = rows
        .binary_search_by(|(row_name, row_seat, _)| {
            (row_name.as_str(), row_seat.get()).cmp(&(name, seat.get()))
        })
        .ok()?;
    Some(rows[at].2)
}
