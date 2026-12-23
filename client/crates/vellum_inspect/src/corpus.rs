//! The checked-in set of recordings used by default in the interface tests.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use game_probe::signature::Measure;
use serde_json::Value;

use crate::pages::Windows;
use crate::{pack, recordings, runner};

/// The first recording of a signature and the number of recording names that share it.
pub(crate) struct Representative<'a> {
    pub name: &'a str,
    pub count: usize,
}

pub(crate) const PATH: &str = "data/client/corpus.txt";

fn path() -> PathBuf {
    recordings::root().join(PATH)
}

/// Reads the names of the default corpus from a checkout.
///
/// # Errors
///
/// When the list cannot be read.
pub fn names(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join(PATH);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.lines().map(str::to_owned).collect())
}

/// The directory of the conventions files, `<kind>.json`, whose entries name recordings.
const CONVENTIONS: &str = "data/client/conventions";

/// The conventions files, as paths from the root of a checkout, in name order.
fn convention_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let fail = |error: std::io::Error| format!("{CONVENTIONS}: {error}");
    let mut files = Vec::new();
    for entry in fs::read_dir(root.join(CONVENTIONS)).map_err(fail)? {
        let name = PathBuf::from(entry.map_err(fail)?.file_name());
        if name.extension().is_some_and(|extension| extension == "json") {
            files.push(Path::new(CONVENTIONS).join(name));
        }
    }
    files.sort();
    Ok(files)
}

/// The files that say which recordings the full pack holds: the corpus list and the
/// conventions files. A change to one builds a new pack.
pub(crate) fn full_pack_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = vec![PathBuf::from(PATH)];
    files.extend(convention_files(root)?);
    Ok(files)
}

/// The recordings of the full pack: the default corpus, and every recording that a conventions
/// file names. A card that the corpus list leaves out, such as one marked `// Provisional`,
/// can still have a recording that a convention names.
///
/// # Errors
///
/// When the list or a conventions file cannot be read.
pub fn full_pack_names(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut selected = names(root)?;
    for file in convention_files(root)? {
        let fail = |error: String| format!("{}: {error}", file.display());
        let text =
            fs::read_to_string(root.join(&file)).map_err(|error| fail(error.to_string()))?;
        let value: Value = serde_json::from_str(&text).map_err(|error| fail(error.to_string()))?;
        let entries = value["entries"]
            .as_object()
            .ok_or_else(|| fail("has no entries object".to_owned()))?;
        selected.extend(
            entries
                .values()
                .filter_map(|entry| entry["recording"].as_str().map(str::to_owned)),
        );
    }
    Ok(selected)
}

/// The card of a generated recording's name: `<card>/generated-<number>...`. The number and the
/// words change when the card's scenarios change, so such a name in the list goes stale without
/// anything being wrong with the card.
fn generated_card(name: &str) -> Option<&str> {
    let (card, moment) = name.split_once('/')?;
    let number = moment.strip_prefix("generated-")?;
    number
        .starts_with(|c: char| c.is_ascii_digit())
        .then_some(card)
}

/// The names to use for the `listed` names when `available` names the current recordings, and the
/// stale generated names among them. A generated name that no recording has is replaced by every
/// current generated recording of its card, or by nothing when the card has none left. Every
/// other name is returned as listed, whether or not a recording has it.
#[must_use]
pub fn stand_ins<'a>(
    listed: &BTreeSet<String>,
    available: impl IntoIterator<Item = &'a str>,
) -> (BTreeSet<String>, Vec<String>) {
    let available: BTreeSet<&str> = available.into_iter().collect();
    let (stale, mut names): (Vec<String>, BTreeSet<String>) = {
        let is_stale =
            |name: &String| generated_card(name).is_some() && !available.contains(name.as_str());
        (
            listed
                .iter()
                .filter(|name| is_stale(name))
                .cloned()
                .collect(),
            listed
                .iter()
                .filter(|name| !is_stale(name))
                .cloned()
                .collect(),
        )
    };
    let cards: BTreeSet<&str> = stale
        .iter()
        .filter_map(|name| generated_card(name))
        .collect();
    names.extend(
        available
            .iter()
            .filter(|name| generated_card(name).is_some_and(|card| cards.contains(card)))
            .map(|name| (*name).to_owned()),
    );
    (names, stale)
}

/// [`stand_ins`] for a recorder, which finds a card's recordings only by playing it: the listed
/// names of the cards in `played` (each a slug and the names of its moments). A card that is not
/// in `played` has nothing to compare its names with, so they are left out.
#[must_use]
pub fn stand_ins_for_played(
    listed: &BTreeSet<String>,
    played: &[(&str, Vec<String>)],
) -> (BTreeSet<String>, Vec<String>) {
    let slugs: BTreeSet<&str> = played.iter().map(|(slug, _)| *slug).collect();
    let listed = listed
        .iter()
        .filter(|name| {
            name.split_once('/')
                .is_some_and(|(card, _)| slugs.contains(card))
        })
        .cloned()
        .collect();
    let available: Vec<String> = played
        .iter()
        .flat_map(|(slug, moments)| moments.iter().map(move |moment| format!("{slug}/{moment}")))
        .collect();
    stand_ins(&listed, available.iter().map(String::as_str))
}

/// The one line that reports stale generated names and how to update their cards' lines.
#[must_use]
pub fn stale_warning(stale: &[String]) -> Option<String> {
    if stale.is_empty() {
        return None;
    }
    let cards: BTreeSet<&str> = stale
        .iter()
        .filter_map(|name| generated_card(name))
        .collect();
    Some(format!(
        "{PATH} has {} stale generated names, so their cards' current generated recordings \
         stand in; update with `{}`",
        stale.len(),
        update_command(Some(cards))
    ))
}

/// The command that rewrites the lines of `cards`, or the whole file when there is no card.
fn update_command(cards: Option<BTreeSet<&str>>) -> String {
    let command = "just client corpus --update".to_owned();
    cards
        .into_iter()
        .flatten()
        .fold(command, |command, card| format!("{command} {card}/"))
}

/// The `listed` names to use against the recordings in `available`, and the stale generated names.
/// The error names every other unknown recording and one command that updates all of their
/// cards, because a change to scenarios can rename the recordings of many cards at once.
fn resolve<'a>(
    listed: &BTreeSet<String>,
    available: impl IntoIterator<Item = &'a str>,
) -> Result<(BTreeSet<String>, Vec<String>), String> {
    let available: BTreeSet<&str> = available.into_iter().collect();
    let (names, stale) = stand_ins(listed, available.iter().copied());
    let unknown: Vec<&String> = names
        .iter()
        .filter(|name| !available.contains(name.as_str()))
        .collect();
    let Some(first) = unknown.first() else {
        return Ok((names, stale));
    };
    // A name with no card prefix (a fixture or story) needs the whole file rewritten.
    let cards: Option<BTreeSet<&str>> = unknown
        .iter()
        .map(|name| name.split_once('/').map(|(card, _)| card))
        .collect();
    Err(format!(
        "{PATH} names {} unknown recordings, first {first:?}; run `{}`",
        unknown.len(),
        update_command(cards)
    ))
}

/// The sorted recording names of the default corpus: the checked-in list and the fixtures,
/// checked against the pack, with [`stand_ins`] for stale generated names.
pub(crate) fn read() -> Result<BTreeSet<String>, String> {
    let available = recordings::entries()?;
    let mut listed = names(&recordings::root())?;
    listed.extend(fixtures()?);
    let (names, stale) = resolve(&listed, available.iter().map(|entry| entry.name))?;
    if let Some(warning) = stale_warning(&stale) {
        eprintln!("{warning}");
    }
    Ok(names)
}

pub(crate) fn fixtures() -> Result<BTreeSet<String>, String> {
    let path = recordings::root().join(recordings::FIXTURE_DEFINITIONS);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    value["fixtures"]
        .as_array()
        .ok_or_else(|| format!("{} has no fixtures array", path.display()))?
        .iter()
        .map(|fixture| {
            fixture["name"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{} has a fixture without a name", path.display()))
        })
        .collect()
}

/// The exact signature of a recording, with each seat's shape in seat order.
pub(crate) type Shape = Vec<(u8, Vec<u8>)>;

/// A 256-bit SHA-256 digest of a [`Shape`], stored in corpus snapshots so `client --against`
/// checks membership without inflating tens of megabytes of raw signature bytes.
pub(crate) type ShapeDigest = [u8; 32];

/// Hashes `shape` with SHA-256 over length-prefixed `(seat, bytes)` entries so distinct seat
/// boundaries never collide.
pub(crate) fn shape_digest(shape: &Shape) -> ShapeDigest {
    let mut hasher = Sha256::new();
    hasher.update(&(shape.len() as u64).to_le_bytes());
    for (seat, bytes) in shape {
        hasher.update(&[*seat]);
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
    }
    hasher.finalize()
}

/// Minimal FIPS 180-4 SHA-256, avoiding a new crate dependency in `vellum_inspect`.
struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffered: usize,
    total_bytes: u64,
}

impl Sha256 {
    const INIT: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];

    fn new() -> Self {
        Self {
            state: Self::INIT,
            buffer: [0; 64],
            buffered: 0,
            total_bytes: 0,
        }
    }

    fn update(&mut self, mut input: &[u8]) {
        self.total_bytes = self.total_bytes.wrapping_add(input.len() as u64);
        if self.buffered > 0 {
            let take = (64 - self.buffered).min(input.len());
            self.buffer[self.buffered..self.buffered + take].copy_from_slice(&input[..take]);
            self.buffered += take;
            input = &input[take..];
            if self.buffered == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffered = 0;
            }
        }
        while input.len() >= 64 {
            let block: [u8; 64] = input[..64].try_into().expect("64-byte slice");
            self.compress(&block);
            input = &input[64..];
        }
        if !input.is_empty() {
            self.buffer[..input.len()].copy_from_slice(input);
            self.buffered = input.len();
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let total_bits = self.total_bytes.wrapping_mul(8);
        self.update(&[0x80]);
        if self.buffered > 56 {
            self.buffer[self.buffered..64].fill(0);
            let block = self.buffer;
            self.compress(&block);
            self.buffered = 0;
        }
        self.buffer[self.buffered..56].fill(0);
        self.buffer[56..64].copy_from_slice(&total_bits.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);
        let mut out = [0u8; 32];
        for (chunk, word) in out.as_chunks_mut::<4>().0.iter_mut().zip(self.state) {
            *chunk = word.to_be_bytes();
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (slot, chunk) in w[..16].iter_mut().zip(block.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*chunk);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for (&k, &word) in Self::K.iter().zip(&w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k)
                .wrapping_add(word);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, delta) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(delta);
        }
    }
}

/// Measures each recording in the selected pack. Retaining failures by name lets a sweep
/// report other missing signatures even when one recording cannot be decoded.
pub(crate) type Measured = (&'static str, Result<Shape, String>);

/// Whether `name` belongs to the scope named by `prefix`. A prefix with `/` matches by string
/// prefix (`island/`, `dandn/is-cast`); a bare prefix matches the exact name or `<prefix>/...`,
/// so `island` does not match `island-sanctuary/...`.
pub(crate) fn matches_prefix(name: &str, prefix: &str) -> bool {
    if prefix.contains('/') {
        name.starts_with(prefix)
    } else {
        name == prefix || name.starts_with(&format!("{prefix}/"))
    }
}

/// Whether `name` is a recording of a card whose slug `without` holds: its name's first part.
fn left_out(name: &str, without: &BTreeSet<String>) -> bool {
    without.contains(name.split('/').next().unwrap_or(name))
}

pub(crate) fn shapes() -> Result<Vec<Measured>, String> {
    shapes_for(&[], &BTreeSet::new())
}

pub(crate) fn measure_entries(
    measure: &mut Measure,
    entries: &'static [pack::Entry],
    replay: bool,
) -> Measured {
    let shape = entries.iter().map(|entry| {
        if replay {
            recordings::find(entry.name, entry.seat())
                .and_then(|messages| measure.recording(&messages))
        } else {
            pack::messages(entry).and_then(|messages| measure.recording(&messages))
        }
        .map(|signature| (entry.seat, signature.into_bytes()))
        .map_err(|error| format!("{} seat {}: {error}", entry.name, entry.seat))
    });
    (entries[0].name, shape.collect())
}

fn shapes_for(prefixes: &[String], without: &BTreeSet<String>) -> Result<Vec<Measured>, String> {
    let checkout = crate::data::checkout_ref()?;
    let windows = Windows::All.windows();
    let chunks: Vec<&'static [pack::Entry]> = recordings::entries()?
        .chunk_by(|a, b| a.name == b.name)
        .filter(|entries| {
            prefixes.is_empty()
                || prefixes
                    .iter()
                    .any(|prefix| matches_prefix(entries[0].name, prefix))
        })
        .filter(|entries| !left_out(entries[0].name, without))
        .collect();
    if chunks.len() <= 1 {
        let mut measure = Measure::new(checkout, &windows);
        return Ok(chunks
            .into_iter()
            .map(|entries| measure_entries(&mut measure, entries, false))
            .collect());
    }
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Measured>>> =
        Mutex::new((0..chunks.len()).map(|_| None).collect());
    runner::spread(chunks.len(), &next, || {
        let mut measure = Measure::new(checkout, &windows);
        let mut local = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(entries) = chunks.get(index) else {
                break;
            };
            local.push((index, measure_entries(&mut measure, entries, false)));
        }
        let mut guard = results
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (index, measured) in local {
            guard[index] = Some(measured);
        }
    });
    Ok(results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .map(|slot| slot.expect("every chunk is measured once"))
        .collect())
}

/// Groups matching recordings in the selected pack by signature. When `prefixes` is empty, every
/// recording is included, except those of the card slugs in `without`. The pack is sorted by name
/// and seat, so insertion chooses the first name in each group.
pub(crate) fn representatives_for(
    prefixes: &[String],
    without: &BTreeSet<String>,
) -> Result<Vec<Representative<'static>>, String> {
    let mut groups = HashMap::<Shape, Representative<'_>>::new();
    for (name, shape) in shapes_for(prefixes, without)? {
        let representative = groups
            .entry(shape?)
            .or_insert(Representative { name, count: 0 });
        representative.count += 1;
    }
    let mut selected: Vec<_> = groups.into_values().collect();
    selected.sort_unstable_by_key(|group| group.name);
    Ok(selected)
}

/// Merges `groups` and matching `fixtures` into `existing` for `prefixes`, leaving all unrelated
/// entries untouched. When `prefixes` is empty, replaces the whole set with `fixtures` and
/// `groups`.
pub(crate) fn merge_for(
    existing: &BTreeSet<String>,
    fixtures: &BTreeSet<String>,
    prefixes: &[String],
    groups: &[&str],
) -> BTreeSet<String> {
    if prefixes.is_empty() {
        let mut out = fixtures.clone();
        out.extend(groups.iter().map(|name| (*name).to_owned()));
        return out;
    }
    let in_scope = |name: &str| prefixes.iter().any(|prefix| matches_prefix(name, prefix));
    let mut out: BTreeSet<String> = existing
        .iter()
        .filter(|name| !in_scope(name))
        .cloned()
        .collect();
    out.extend(fixtures.iter().filter(|name| in_scope(name)).cloned());
    out.extend(groups.iter().map(|name| (*name).to_owned()));
    out
}

/// Adds the first recording of each card in `available` that `listed` holds no recording of. Every
/// signature of such a card belongs to an earlier card too, so grouping by signature leaves the card
/// out. The `corpus-cards` source check needs a name for each card, so that a card added with no
/// names fails its landing without building a recorder.
fn name_every_card<'a>(
    listed: &mut BTreeSet<String>,
    available: impl IntoIterator<Item = &'a str>,
) {
    let card = |name: &str| name.split_once('/').map(|(card, _)| card.to_owned());
    let mut present: BTreeSet<String> = listed.iter().filter_map(|name| card(name)).collect();
    for name in available {
        if card(name).is_some_and(|card| present.insert(card)) {
            listed.insert(name.to_owned());
        }
    }
}

/// Writes the representatives and fixtures in name order, scoped to `prefixes` when non-empty so
/// unrelated cards in `data/client/corpus.txt` stay untouched. Each card in scope keeps at least one
/// name ([`name_every_card`]). No recording of a card slug in `without` is kept.
pub(crate) fn update_for(
    prefixes: &[String],
    groups: &[Representative<'_>],
    without: &BTreeSet<String>,
) -> Result<usize, String> {
    let existing = if prefixes.is_empty() {
        BTreeSet::new()
    } else {
        names(&recordings::root())?
    };
    let fixture_names = fixtures()?;
    let group_names: Vec<&str> = groups.iter().map(|group| group.name).collect();
    let mut updated = merge_for(&existing, &fixture_names, prefixes, &group_names);
    let in_scope = recordings::entries()?
        .iter()
        .map(|entry| entry.name)
        .filter(|name| {
            prefixes.is_empty() || prefixes.iter().any(|prefix| matches_prefix(name, prefix))
        });
    name_every_card(&mut updated, in_scope);
    updated.retain(|name| !left_out(name, without));
    let mut contents = updated.iter().cloned().collect::<Vec<_>>().join("\n");
    contents.push('\n');
    let path = path();
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, contents)
        .and_then(|()| fs::rename(&temporary, &path))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(updated.len())
}

#[doc(hidden)]
pub mod internal_tests {
    use super::{
        BTreeSet, Sha256, fs, full_pack_files, full_pack_names, matches_prefix, names, pack, merge_for, name_every_card, resolve, shape_digest,
        stale_warning, stand_ins_for_played,
    };

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    pub fn a_recording_named_only_by_a_convention_is_in_the_full_pack() {
        let root = std::env::temp_dir().join(format!("vellum-full-pack-{}", std::process::id()));
        let conventions = root.join("data/client/conventions");
        fs::create_dir_all(&conventions).unwrap();
        fs::write(root.join("data/client/corpus.txt"), "listed/one\n").unwrap();
        let settled = conventions.join("settled.json");
        let hash = |text: &str| {
            fs::write(&settled, text).unwrap();
            let files = full_pack_files(&root).unwrap();
            pack::sources::selection_hash(&root, &files, &[]).unwrap()
        };
        let before = hash(r#"{"entries": {"A": {"recording": "only/named"}, "B": {"open": "x"}}}"#);
        assert_eq!(names(&root).unwrap(), set(&["listed/one"]));
        assert_eq!(
            full_pack_names(&root).unwrap(),
            set(&["listed/one", "only/named"])
        );
        assert_ne!(before, hash(r#"{"entries": {}}"#));
        fs::remove_dir_all(&root).unwrap();
    }

    pub fn shape_digest_separates_seat_boundaries_and_matches_sha256_vectors() {
        let mut empty = Sha256::new();
        empty.update(b"");
        assert_eq!(
            empty.finalize(),
            [
                0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
                0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
                0x78, 0x52, 0xb8, 0x55,
            ]
        );
        let mut abc = Sha256::new();
        abc.update(b"abc");
        assert_eq!(
            abc.finalize(),
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad,
            ]
        );

        let one_seat = vec![(0, vec![1, 2])];
        let two_seats = vec![(0, vec![1]), (2, vec![])];
        assert_eq!(shape_digest(&one_seat), shape_digest(&one_seat));
        assert_ne!(shape_digest(&one_seat), shape_digest(&two_seats));
    }

    pub fn bare_prefix_matches_card_directory_without_sibling_prefix_collision() {
        assert!(matches_prefix("island/play", "island"));
        assert!(matches_prefix("island/play", "island/"));
        assert!(matches_prefix("verbs-zones", "verbs-zones"));
        assert!(!matches_prefix("island-sanctuary/upkeep", "island"));
    }

    pub fn stale_generated_names_are_replaced_by_the_cards_generated_recordings() {
        let listed = set(&[
            "island/generated-1-old-words",
            "island/play",
            "opt/generated-2-gone",
            "swamp/generated-1-kept",
        ]);
        let available = [
            "island/generated-1-new-words",
            "island/generated-2-more",
            "island/play",
            "island/unlisted",
            "opt/cast",
            "swamp/generated-1-kept",
            "swamp/generated-2-unlisted",
        ];
        let expected = set(&[
            "island/generated-1-new-words",
            "island/generated-2-more",
            "island/play",
            "swamp/generated-1-kept",
        ]);
        let stale = ["island/generated-1-old-words", "opt/generated-2-gone"];

        let (names, found) = resolve(&listed, available).unwrap();
        assert_eq!(names, expected);
        assert_eq!(found, stale);
        let warning = stale_warning(&found).unwrap();
        assert!(warning.contains("2 stale"), "{warning}");
        assert!(
            warning.contains("`just client corpus --update island/ opt/`"),
            "{warning}"
        );

        // The recorder knows only the moments of the cards it played.
        let owned = |moments: &[&str]| moments.iter().map(|m| (*m).to_owned()).collect();
        let played = [
            (
                "island",
                owned(&[
                    "generated-1-new-words",
                    "generated-2-more",
                    "play",
                    "unlisted",
                ]),
            ),
            ("opt", owned(&["cast"])),
            (
                "swamp",
                owned(&["generated-1-kept", "generated-2-unlisted"]),
            ),
        ];
        let mut elsewhere = listed.clone();
        elsewhere.insert("forest/generated-1-not-played".to_owned());
        assert_eq!(stand_ins_for_played(&elsewhere, &played), (names, found));

        for unknown in ["island/old-name", "old-fixture", "story/old", "nobody/cast"] {
            let error = resolve(&set(&[unknown]), available).unwrap_err();
            assert!(error.contains(unknown), "{error}");
        }
    }

    pub fn a_card_that_looks_like_another_keeps_one_name() {
        let mut names = set(&["elvish-mystic/cast", "opening"]);

        name_every_card(
            &mut names,
            [
                "elvish-mystic/bounced",
                "elvish-mystic/cast",
                "llanowar-elves/bounced",
                "llanowar-elves/cast",
                "opening",
                "verbs-zones",
            ],
        );

        assert_eq!(
            names,
            set(&["elvish-mystic/cast", "llanowar-elves/bounced", "opening"])
        );
    }

    pub fn scoped_merge_replaces_only_requested_prefixes() {
        let existing = set(&[
            "island/old-name",
            "island-sanctuary/upkeep",
            "shahrazad/subgame",
        ]);
        let fixtures = set(&["island/fixture-one", "other/fixture"]);
        let prefixes = vec!["island/".to_owned()];

        let merged = merge_for(&existing, &fixtures, &prefixes, &["island/new-name"]);

        assert_eq!(
            merged,
            set(&[
                "island/fixture-one",
                "island/new-name",
                "island-sanctuary/upkeep",
                "shahrazad/subgame",
            ])
        );
    }
}
