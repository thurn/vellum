//! Builds the native recordings pack with `vellum_cli`'s fixture and card spec recorders.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use vellum_cli::specs::{self, Moment, View};
use vellum_cli::{Catalog, fixture};
use vellum_session::ipc::FixtureMessage;
use vellum_session::{Seat, card_records};

use vellum_inspect::pack::{Copies, NoCopies, Recorded, Recorder};
use vellum_inspect::recordings::FIXTURE_DEFINITIONS;
use vellum_inspect::{corpus, full_pack, moment_names, pack, recordings};

/// Every implemented card and what is built from their files, which the recorders play with.
/// This program links the cards and hands them to `vellum_cli`'s library, which names no card
/// crate, so an edit to a card file recompiles none of that library.
static CATALOG: Catalog = Catalog {
    cards: &vellum_cards::CARDS,
    scenarios: vellum_cards::scenarios,
    library_scenarios: || vellum_cards::library::by_card().collect(),
    derived_scenarios: |def| vellum_cards::derive::for_card(def).scenarios,
    fuzz_deck_from: vellum_cards::decks::fuzz_deck_from,
    keystone_family: vellum_cards::decks::keystone_family,
    shortcuts: vellum_cards::SHORTCUTS,
};

/// `vellum_cli`'s recorders, reading the fixture definitions in the repository at `root`.
pub struct Cli {
    pub root: PathBuf,
    pub selection: Selection,
    /// What each recording reads beyond the cards its messages name, made on first use.
    pub extra: OnceLock<reads::Extra>,
}

/// Which fixtures and card spec moments an invocation records.
pub enum Selection {
    Corpus(BTreeSet<String>),
    /// The part of the corpus that these groups make up (`full_pack::group`), and the groups.
    Groups(BTreeSet<String>, BTreeSet<String>),
    /// Exact recording names from the full pack (fixtures or `<slug>/<moment>`).
    Recordings(BTreeSet<String>),
    All,
    Prefix(String),
    Cards(BTreeSet<String>),
    /// Cards, moments, fixtures and stories, each matched as `just client corpus --update`
    /// matches it (`corpus::matches_prefix`).
    Names(Vec<String>),
}

impl Selection {
    pub fn parse(root: &Path, arguments: &[String]) -> Result<Self, String> {
        match arguments {
            [] => full_pack::names(root).map(Self::Corpus),
            [all] if all == "--all" => Ok(Self::All),
            [switch, groups @ ..] if switch == full_pack::GROUPS && !groups.is_empty() => {
                let groups: BTreeSet<String> = groups.iter().cloned().collect();
                let mut names = full_pack::names(root)?;
                names.retain(|name| groups.contains(full_pack::group(name)));
                Ok(Self::Groups(names, groups))
            }
            [switch, names @ ..] if switch == full_pack::RECORDINGS && !names.is_empty() => {
                Ok(Self::Recordings(names.iter().cloned().collect()))
            }
            [switch, prefix] if switch == "--prefix" && !prefix.is_empty() => Ok(Self::Prefix(
                prefix.trim_start_matches("client:").to_owned(),
            )),
            [switch, cards @ ..] if switch == "--cards" => {
                Ok(Self::Cards(cards.iter().cloned().collect()))
            }
            [switch, names @ ..] if switch == "--names" && !names.is_empty() => {
                Ok(Self::Names(names.to_vec()))
            }
            _ => Err(
                "usage: record [--all | --groups <group>... | --prefix <recording> | --cards <card>... \
                 | --names <prefix>...]"
                    .into(),
            ),
        }
    }

    fn fixture(&self, name: &str) -> bool {
        match self {
            Self::All | Self::Corpus(_) => true,
            Self::Groups(_, groups) => groups.contains(full_pack::group(name)),
            Self::Recordings(names) => names.contains(name),
            Self::Prefix(prefix) => matches_prefix(name, prefix),
            Self::Cards(_) => false,
            Self::Names(names) => names.iter().any(|each| corpus::matches_prefix(name, each)),
        }
    }

    fn card(&self, spec: &specs::Spec) -> bool {
        match self {
            Self::All => true,
            Self::Corpus(names) | Self::Groups(names, _) | Self::Recordings(names) => {
                lists_card(names, &spec.slug)
            }
            Self::Prefix(prefix) => {
                spec.slug.starts_with(prefix.as_str())
                    || prefix
                        .strip_prefix(&spec.slug)
                        .is_some_and(|rest| rest.starts_with('/'))
            }
            Self::Cards(cards) => cards.contains(spec.card),
            Self::Names(names) => names.iter().any(|each| card_of(each) == spec.slug),
        }
    }

    fn moment(&self, name: &str) -> bool {
        match self {
            Self::Corpus(names) | Self::Groups(names, _) | Self::Recordings(names) => {
                names.contains(name)
            }
            Self::Prefix(prefix) => matches_prefix(name, prefix),
            Self::All | Self::Cards(_) => true,
            Self::Names(names) => names.iter().any(|each| corpus::matches_prefix(name, each)),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Manifest {
    Declared,
    /// Check every corpus name, or stop when one is known to be missing.
    Verified {
        stop_on_missing: bool,
    },
    /// Keep declared names so missing required recordings fail when replayed.
    /// Discover current moments only for groups with generated names.
    Interface,
}

/// Lists full-pack entries by name and seat without playing each viewer's recording.
pub fn manifest(root: &Path, mode: Manifest) -> Result<String, String> {
    let source = root.join(FIXTURE_DEFINITIONS);
    let definitions = fixture::definitions(&source)?;
    let mut names = full_pack::names(root)?;
    match mode {
        Manifest::Declared => {}
        Manifest::Verified { stop_on_missing } => {
            let cards: Vec<_> = specs::cards(&CATALOG)
                .iter()
                .filter(|spec| lists_card(&names, &spec.slug))
                .collect();
            let stop = stop_on_missing.then(|| corpus::names(root)).transpose()?;
            let fixtures = definitions.iter().map(fixture::Definition::name).collect();
            names = verified_names(&names, &cards, stop.as_ref(), &fixtures);
        }
        Manifest::Interface => {
            let generated: BTreeSet<_> = names
                .extract_if(.., |name| {
                    corpus::generated_card(name).is_some_and(|slug| !slug.is_empty())
                })
                .collect();
            if !generated.is_empty() {
                let cards: Vec<_> = specs::cards(&CATALOG)
                    .iter()
                    .filter(|spec| lists_card(&generated, &spec.slug))
                    .collect();
                names.extend(verified_names(&generated, &cards, None, &BTreeSet::new()));
            }
        }
    }
    let mut entries: BTreeMap<(String, u8), usize> = BTreeMap::new();
    let mut fixture_names: BTreeSet<String> = BTreeSet::new();
    for def in &definitions {
        fixture_names.insert(def.name().to_owned());
        let players = def.player_count().unwrap_or(2);
        let seats = match def.seats() {
            Err(why) if !matches!(mode, Manifest::Declared) => {
                return Err(format!("fixture {}: {why}", def.name()));
            }
            seats => seats.unwrap_or_else(|_| vec![Seat::P0]),
        };
        for seat in seats {
            entries.insert((def.name().to_owned(), seat.get()), players);
        }
    }
    for name in names {
        // A convention may name a scene the inspector makes, such as a stress board. The pack
        // holds no entry for it, and the inspector lists it itself, from the viewer's seat only.
        if !fixture_names.contains(&name) && !recordings::standalone(&name) {
            for view in View::ALL {
                entries.insert((name.clone(), view.seat().get()), 2);
            }
        }
    }
    let mut out = String::new();
    for ((name, seat), players) in entries {
        let _ = writeln!(out, "{name}\t{seat}\t{players}");
    }
    Ok(out)
}

fn lists_card(names: &BTreeSet<String>, slug: &str) -> bool {
    let prefix = format!("{slug}/");
    names
        .range(prefix.clone()..)
        .next()
        .is_some_and(|name| name.starts_with(&prefix))
}

/// This program's kept moment names, or none when the program cannot be read.
fn moment_store() -> Option<&'static moment_names::Store> {
    static STORE: OnceLock<Option<moment_names::Store>> = OnceLock::new();
    STORE
        .get_or_init(|| {
            std::env::current_exe()
                .map_err(|why| why.to_string())
                .and_then(|program| moment_names::Store::new(&pack::cache_dir(), &program))
                .inspect_err(|why| eprintln!("record: moment names are not kept: {why}"))
                .ok()
        })
        .as_ref()
}

/// Plays each card's moments, keeps their names for later runs of this program, and returns them.
fn generate_moments(cards: &[&specs::Spec]) -> moment_names::Names {
    let next = AtomicUsize::new(0);
    vellum_inspect::runner::spread(cards.len(), &next, || {
        while let Some(spec) = cards.get(next.fetch_add(1, Ordering::Relaxed)) {
            spec.moments();
        }
    });
    let played: moment_names::Names = cards
        .iter()
        .map(|spec| {
            let moments = spec.moments().iter().map(|m| m.name.to_string()).collect();
            (spec.slug.clone(), moments)
        })
        .collect();
    if let Some(store) = moment_store()
        && let Err(why) = store.add(played.clone())
    {
        eprintln!("record: moment names are not kept: {why}");
    }
    played
}

/// [`selected_moments`] for a listing, which needs only the names: it plays no card whose names
/// this program has kept. `stop` is the corpus list when the listing may end at the first sign
/// of a missing line. It then plays first the cards with a line that the program listing before
/// this one did not have, so that a newly wrong line is found without playing the corpus.
fn verified_names(
    names: &BTreeSet<String>,
    cards: &[&specs::Spec],
    stop: Option<&BTreeSet<String>>,
    fixtures: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let mut known = moment_store().map_or_else(Default::default, moment_names::Store::load);
    let unplayed = |known: &moment_names::Names| -> Vec<_> {
        cards
            .iter()
            .filter(|spec| !known.contains_key(&spec.slug))
            .copied()
            .collect()
    };
    if let Some(listed) = stop {
        let slugs = cards.iter().map(|spec| spec.slug.as_str()).collect();
        if !moment_names::any_missing(listed, fixtures, &slugs, &known)
            && let Some(previous) = moment_store().and_then(moment_names::Store::previous)
        {
            let suspects = moment_names::suspects(listed, &previous);
            let mut first = unplayed(&known);
            first.retain(|spec| suspects.contains(spec.slug.as_str()));
            known.extend(generate_moments(&first));
        }
        if moment_names::any_missing(listed, fixtures, &slugs, &known) {
            let mut found = stand_ins(names, cards, &known);
            found.extend(
                names
                    .iter()
                    .filter(|name| !known.contains_key(card_of(name)))
                    .cloned(),
            );
            return found;
        }
    }
    let rest = unplayed(&known);
    known.extend(generate_moments(&rest));
    stand_ins(names, cards, &known)
}

/// A generated name that the card no longer makes selects its current generated moments.
fn selected_moments(names: &BTreeSet<String>, cards: &[&specs::Spec]) -> BTreeSet<String> {
    let played = generate_moments(cards);
    stand_ins(names, cards, &played)
}

/// The names to use for the listed `names` of the `cards` whose moments `known` holds.
fn stand_ins(
    names: &BTreeSet<String>,
    cards: &[&specs::Spec],
    known: &moment_names::Names,
) -> BTreeSet<String> {
    let played: Vec<(&str, Vec<String>)> = cards
        .iter()
        .filter_map(|spec| Some((spec.slug.as_str(), known.get(&spec.slug)?.clone())))
        .collect();
    let selected = corpus::stand_ins_for_played(names, &played);
    if let Some(warning) = corpus::stale_warning(&selected.stale) {
        eprintln!("{warning}");
    }
    selected.names
}

/// The card a name belongs to: its first part.
fn card_of(name: &str) -> &str {
    name.split_once('/').map_or(name, |(slug, _)| slug)
}

/// A test prefix may extend past the recording's name into the seat and window.
fn matches_prefix(name: &str, prefix: &str) -> bool {
    name.starts_with(prefix)
        || prefix
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// One recording still to make.
enum Job<'a> {
    Fixture(&'a fixture::Definition, Seat),
    Moment(&'a str, &'static Moment, View),
}

impl Recorder for Cli {
    /// Every selected fixture and card spec moment, from both seats, on as many threads as
    /// Ignite grants. A fixture that has one viewer (a board with
    /// a prop, which stands only in its human's view) is recorded from that
    /// seat alone ([`fixture::Definition::seats`]).
    fn record(&self, write: &(dyn Fn(Recorded) -> io::Result<()> + Sync)) -> io::Result<()> {
        self.record_except(&NoCopies, write)
    }

    /// The cards a recording read ([`crate::reads`]).
    fn reads(&self, recorded: &Recorded, json: Option<&[u8]>) -> Option<BTreeSet<String>> {
        let source = self.root.join(FIXTURE_DEFINITIONS);
        let extra = self
            .extra
            .get_or_init(|| reads::Extra::new(&CATALOG, &source));
        extra.reads(&CATALOG, &recorded.name, json?)
    }

    /// [`Recorder::record`], leaving out the fixtures and moments `copies` supplies. A card
    /// whose every moment is copied is not played to find its moments.
    fn record_except(
        &self,
        copies: &dyn Copies,
        write: &(dyn Fn(Recorded) -> io::Result<()> + Sync),
    ) -> io::Result<()> {
        let source = self.root.join(FIXTURE_DEFINITIONS);
        let definitions = match fixture::definitions(&source) {
            Ok(definitions) => definitions,
            Err(why) => {
                // No fixture can be named, so the failure is a recording of its own.
                write(Recorded {
                    name: "fixtures".to_owned(),
                    seat: Seat::P0,
                    messages: Err(why),
                })?;
                Vec::new()
            }
        };
        let mut cards: Vec<_> = specs::cards(&CATALOG)
            .iter()
            .filter(|spec| self.selection.card(spec))
            .collect();
        // A card complete from the store has no file, so `specs::cards` leaves it out. A prefix
        // or name with its whole slug (`dryad-arbor`, as `just client spec` lists it) or one of
        // its moments (`dryad-arbor/<moment>`) records that card's spec.
        let asked: &[String] = match &self.selection {
            Selection::Prefix(prefix) if cards.is_empty() => std::slice::from_ref(prefix),
            Selection::Names(names) => names,
            _ => &[],
        };
        let mut slugs: BTreeSet<&str> = asked.iter().map(|name| card_of(name)).collect();
        for spec in &cards {
            slugs.remove(spec.slug.as_str());
        }
        cards.extend(
            slugs
                .into_iter()
                .filter_map(|slug| specs::spec(&CATALOG, slug)),
        );
        cards.retain(|spec| !copies.copy_all(&format!("{}/", spec.slug)));
        let listed = match &self.selection {
            Selection::Corpus(names)
            | Selection::Groups(names, _)
            | Selection::Recordings(names) => Some(selected_moments(names, &cards)),
            _ => {
                generate_moments(&cards);
                None
            }
        };
        let mut jobs = Vec::new();
        for def in definitions
            .iter()
            .filter(|def| self.selection.fixture(def.name()))
        {
            match def.seats() {
                Ok(_) if copies.copy(def.name()) => {}
                Ok(seats) => jobs.extend(seats.into_iter().map(|seat| Job::Fixture(def, seat))),
                Err(why) => write(Recorded {
                    name: def.name().to_owned(),
                    seat: Seat::P0,
                    messages: Err(format!("fixture {}: {why}", def.name())),
                })?,
            }
        }
        for spec in &cards {
            for moment in spec.moments() {
                let name = format!("{}/{}", spec.slug, moment.name);
                let selected = listed.as_ref().map_or_else(
                    || self.selection.moment(&name),
                    |names| names.contains(&name),
                );
                if selected && !copies.copy(&name) {
                    jobs.extend(View::ALL.map(|view| Job::Moment(&spec.slug, moment, view)));
                }
            }
        }
        // The whole catalog takes most of an hour, so it says how far it is.
        record_all(&jobs, matches!(self.selection, Selection::All), write)
    }
}

impl Job<'_> {
    /// The name and seat its recording has in the pack.
    fn key(&self) -> (String, Seat) {
        match self {
            Job::Fixture(def, seat) => (def.name().to_owned(), *seat),
            Job::Moment(card, moment, view) => (
                format!("{card}/{}", moment.name),
                match view {
                    View::Yours => Seat::P0,
                    View::Theirs => Seat::P1,
                },
            ),
        }
    }
}

/// Records `jobs` on as many threads as Ignite grants, and prints how many there are and how far
/// it is when `report` is set.
fn record_all(
    jobs: &[Job],
    report: bool,
    write: &(dyn Fn(Recorded) -> io::Result<()> + Sync),
) -> io::Result<()> {
    if report {
        eprintln!("record: making {} recordings", jobs.len());
    }
    let made = AtomicUsize::new(0);
    let write_error = Mutex::new(None);
    let next = AtomicUsize::new(0);
    vellum_inspect::runner::spread(jobs.len(), &next, || {
        while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            if let Err(error) = write(record_caught(&CATALOG, job)) {
                next.store(jobs.len(), Ordering::Relaxed);
                write_error
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get_or_insert(error);
                break;
            }
            let done = made.fetch_add(1, Ordering::Relaxed) + 1;
            if report && (done.is_multiple_of(500) || done == jobs.len()) {
                eprintln!("record: made {done}/{} recordings", jobs.len());
            }
        }
    });
    write_error
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .map_or(Ok(()), Err)
}

/// [`record`], with a panic made this recording's own failure. The pack then names the one
/// recording that cannot be made, and every other recording is still made.
fn record_caught(catalog: &'static Catalog, job: &Job) -> Recorded {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| record(catalog, job))).unwrap_or_else(
        |payload| {
            let why = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("no message");
            let (name, seat) = job.key();
            Recorded {
                messages: Err(format!("{name}: panicked: {why}")),
                name,
                seat,
            }
        },
    )
}

fn record(catalog: &'static Catalog, job: &Job) -> Recorded {
    match job {
        Job::Fixture(def, seat) => Recorded {
            name: job.key().0,
            seat: *seat,
            messages: fixture::record_from(catalog, def, *seat)
                .map(|messages| with_card_records(catalog, messages))
                .map_err(|why| format!("fixture {}: {why}", def.name())),
        },
        Job::Moment(card, moment, view) => Recorded {
            name: job.key().0,
            seat: job.key().1,
            messages: specs::recording(catalog, moment, *view)
                .map(|messages| with_card_records(catalog, messages))
                .map_err(|why| format!("{card}/{}: {why}", moment.name)),
        },
    }
}

/// `messages` headed by the card records of every card they name, as `vellum_cli`'s fixture
/// files are.
fn with_card_records(catalog: &Catalog, mut messages: Vec<FixtureMessage>) -> Vec<FixtureMessage> {
    messages.insert(0, card_records::fixture_message(&messages, catalog.cards));
    messages
}

pub mod reads {
    //! Which card files a recording read, so that a later pack copies it while none of them
    //! changes (`vellum_inspect::pack`'s `reuse`). A card file is named by its card's module, as
    //! `vellum_card_build` spells it from the card's name.
    //!
    //! A recording reads the cards its messages name, from either seat, and for a game played from
    //! decks every card of both decks, since an agent's choices depend on cards it cannot see. A
    //! spec moment also reads its own card's file. A recording is never copied when what it read
    //! cannot be told: it failed, it names a card whose module cannot be spelled, it plays a fuzz
    //! deck (which can hold any card).

    use std::collections::{BTreeSet, HashMap};
    use std::path::Path;
    use std::sync::OnceLock;

    use vellum_cli::{Catalog, fixture, specs};

    /// The module of the card each card or face name belongs to, `None` for a name whose module
    /// cannot be spelled. Cards complete from the store are here too: a file written for one later
    /// changes what a recording naming it reads.
    fn modules(catalog: &'static Catalog) -> &'static HashMap<&'static str, Option<String>> {
        static MODULES: OnceLock<HashMap<&'static str, Option<String>>> = OnceLock::new();
        MODULES.get_or_init(|| {
            let mut found = HashMap::new();
            let cards = catalog.cards;
            for card in cards.cards().iter().chain(cards.from_store()) {
                let module = vellum_card_build::names::card_module(card.name).ok();
                let faces = card.faces.iter().map(|face| face.name);
                for name in std::iter::once(card.name).chain(faces) {
                    if !name.is_empty() {
                        found.entry(name).or_insert_with(|| module.clone());
                    }
                }
            }
            found
        })
    }

    /// What each recording reads beyond the cards its messages name, by recording: a fixture's
    /// decks' cards and a spec moment's card, by the fixture's name or the spec's slug. `None`
    /// where that cannot be told.
    pub struct Extra(HashMap<String, Option<BTreeSet<String>>>);

    impl Extra {
        pub fn new(catalog: &'static Catalog, definitions: &Path) -> Self {
            let mut found = HashMap::new();
            for spec in specs::cards(catalog) {
                let module = vellum_card_build::names::card_module(spec.card).ok();
                found.insert(spec.slug.clone(), module.map(|m| BTreeSet::from([m])));
            }
            let text = std::fs::read_to_string(definitions).unwrap_or_default();
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            let fixtures = parsed["fixtures"].as_array().cloned().unwrap_or_default();
            for definition in fixtures {
                let Some(name) = definition["name"].as_str() else {
                    continue;
                };
                let decks = definition["decks"].as_array().map(|decks| {
                    decks
                        .iter()
                        .map(|deck| deck.as_str().unwrap_or_default().to_owned())
                        .collect::<Vec<_>>()
                });
                let read = if definition["table"]["deck"].is_string() {
                    None
                } else if let Some(decks) = decks {
                    deck_modules(catalog, decks)
                } else {
                    Some(BTreeSet::new())
                };
                found.insert(name.to_owned(), read);
            }
            Self(found)
        }

        /// What the recording called `name`, whose messages are the JSON text `json`, read, or
        /// `None` when that cannot be told.
        pub fn reads(
            &self,
            catalog: &'static Catalog,
            name: &str,
            json: &[u8],
        ) -> Option<BTreeSet<String>> {
            // A moment's recording is named `<slug>/<moment>`, and a fixture's by its own name.
            let key = match self.0.get(name) {
                Some(_) => name,
                None => name.split_once('/').map_or("", |(slug, _)| slug),
            };
            let mut read = self.0.get(key)?.clone()?;
            let text = std::str::from_utf8(json).ok()?;
            let modules = modules(catalog);
            // A card's name holds no quote, so a JSON string that is a name is a piece of the text
            // between two quotes. A piece after an escaped quote can only add a card.
            for piece in text.split('"') {
                if let Some(module) = modules.get(piece) {
                    read.insert(module.clone()?);
                }
            }
            Some(read)
        }
    }

    /// The modules of every card both `decks` hold, or `None` for a fuzz deck or a deck that cannot
    /// be dealt.
    fn deck_modules(catalog: &'static Catalog, decks: Vec<String>) -> Option<BTreeSet<String>> {
        if decks.iter().any(|deck| deck.contains("fuzz:")) {
            return None;
        }
        let decks: [String; 2] = decks.try_into().ok()?;
        let (_, lists) = fixture::start_decks(catalog, &decks).ok()?;
        let mut found = BTreeSet::new();
        for (_, name) in lists.iter().flatten() {
            found.insert(vellum_card_build::names::card_module(name).ok()?);
        }
        Some(found)
    }
}
