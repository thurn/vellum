//! `vellum_scenario render [--json] [NAME]...`: prints the rules text each named card's definition
//! renders to ([`vellum_card_text`]), each face under its name, or every card written in a file
//! when none is named, for comparing a definition with the card's Oracle text. With
//! `--json` it prints one JSON object per card and line, `{"name": .., "faces": [{"name": ..,
//! "text": ..}]}`, which `just card render` reads.
//!
//! `vellum_scenario timed`: plays each timed test read from standard input, one record of the
//! neutral format to a line, and prints one report for each ([`crate::timed`]).
//!
//! `vellum_scenario dump [PATH] [--checkpoints] [--mana-pools] [--generated N] [--pairs N] [--windows N] [--seed S] [--card NAME]... [--names FILE] [--cards FILE]`:
//! Write one JSON line per scenario to PATH or stdout for the oracle exporters (§17.2).
//! Include written and rules library scenarios, generated witnesses from [`crate::derive`]
//! selected by [`crate::mutation::witnesses_among`], and random scenarios, pairs and windows from seed S
//! (all counts default to 0 and S to 1). `--checkpoints` adds assertions at priority after each cast.
//! Either `--mana-pools` or `--checkpoints` includes nonempty mana pools in the action trace.
//! Skip seeds whose scripts the runner refuses.
//!
//! `--card` limits witness generation to named cards, including those complete from the
//! store, which otherwise get no witnesses. This keeps an unrelated draft from breaking a
//! scoped dump. `--names` selects one `CARD / SCENARIO` per line and `--cards` one `CARD`
//! per line. Both skip generation and witness selection for cards they exclude.
//! `--shrink FILE` replays edits from FILE against the single scenario selected by
//! `--names` and writes one reply per edit (`vellum_scenario::write_edits`).
//!
//! Lines sort by card and scenario name regardless of the core grant (`IGNITE_CORES_FILE`,
//! `IGNITE_CORES`). `--page OFFSET SIZE` takes a page of sorted card names and appends
//! `# ROWS MORE` with the scenario count and whether another page follows, so the nightly
//! listing can resume at a card boundary.
//!
//! `vellum_scenario run --card NAME`: plays one card's scenarios in the strict runner
//! ([`vellum_scenario::run`]), for `just card check`: the hand-written ones of its file, those of
//! the rules library's entries it is listed under, and the ones generated for it. It
//! prints a line per scenario and a count of each kind, and exits 1 when any fails, a
//! generated run could not be played or a scenario names a card it may not
//! ([`crate::scenario_names`]), and 2 when no card has that name.
//!
//! `vellum_scenario check [--card NAME]...`: runs each named card's check
//! ([`crate::card_check`]), or that of each card named on a line of standard input when
//! no `--card` names one, the cards and each card's scenarios and mutants shared among as many
//! threads as `IGNITE_CORES` grants, and prints and flushes one JSON object per
//! card and line as each card finishes, `{"card": NAME, "outcome": "pass" | "fail", "failures":
//! [..], "unproven": [..], "differs": [..]}` ([`crate::card_check::Findings`], and what differs
//! in the card's paired games, as `pairs` below plays them), for the `card-scenarios` check
//! family (`tools/src/vellum_tools/ignite/rust.py`). A card passes when both lists are empty.
//! The name [`crate::card_check::LIBRARY`] runs the check of the rules library's scenarios that
//! no card's check plays, and [`crate::card_check::NAMES`] checks which cards every
//! hand-written scenario names ([`crate::scenario_names::hand_written_problems`]) and plays
//! none. [`crate::card_check::DEFINITIONS`] runs the definition check of every card, and plays
//! none either. A name no built card has, or a check that panics, is a failure of that card. It
//! exits 1 when any card fails.
//!
//! `vellum_scenario sources`: prints one JSON object per card file and line, `{"card": NAME,
//! "interaction": [..], "digest": HASH}`, in the order of the card files: the cards the
//! hand-written scenarios its check plays list as `interaction`, and a hash of what decides its
//! generated scenarios ([`crate::derive::plan`]), which are not played. The few cards
//! that need play to say what decides them get the hash of the scenarios, whose `interaction`
//! cards are listed too. The `card-scenarios` family puts the hash in each check's digest, so an
//! edit to one card file reruns only the checks whose sources it changed.
//!
//! `vellum_scenario pairs [--json] NAME... | --every N`: plays each card's scenarios as paired
//! games, with alike tokens in one slot and in a slot each, and prints where they differ and
//! whether each card was tested (`command/pairs.rs`).
//!
//! `vellum_scenario inventory` lists the runtime card definitions and their face names,
//! including definitions generated from the store.
//!
//! `vellum_scenario generated --card NAME...` reports which definition mutations survive each
//! named card's generated scenarios, one line of JSON per card with its name under `"card"` and
//! how many of its generated scenarios the dump exports under `"exported"`, for
//! `just card check` and `just card ingest`. A card whose generated runs could not be played gets
//! a line with `"failures"` instead, and the command then exits 1.
//!
//! `vellum_scenario same FILE` reads a JSON list of `{"card", "ability", "audited"}` from FILE and
//! prints one JSON line for each with `"same"` added: whether the ability at index `ability` of
//! `card`'s first face has the same value as the first ability of `audited`'s
//! ([`crate::agree`]). Each line also holds both abilities as `Debug` prints them, under
//! `"draft_debug"` and `"audited_debug"`. An unknown card or index exits 2.

mod pairs;
mod selectors;
mod timed;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::process::ExitCode;

use crate::{crew::Crew, derive, generate};
use selectors::{Cards, Page, PageStream, Random, take_lines_flag, write_pages};
use vellum_engine::CardTable;
use vellum_scenario::{DumpOptions, Scenario};

const USAGE: &str = "usage: vellum_scenario dump [PATH] [--checkpoints] [--mana-pools] [--generated N] [--pairs N] [--windows N] [--seed S] [--card NAME]... \
                     [--names FILE] [--cards FILE] [--page OFFSET SIZE | --pages OFFSET SIZE | --shrink FILE] \
                     | run --card NAME | check [--card NAME]... | sources | generated --card NAME... \
                     | same FILE | pairs [--json] NAME... | pairs [--json] --every N | timed | render [--json] [NAME]... | render --json --written | inventory";

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

/// Runs the scenario command against the supplied card registry.
pub fn scenario_command() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "render") {
        return render(&args[1..]);
    }
    if let [command, file] = args.as_slice()
        && command == "same"
    {
        return same(file);
    }
    if args.first().is_some_and(|a| a == "pairs") {
        return pairs::run(&args[1..]);
    }
    if args == ["timed"] {
        return timed::run();
    }
    let mut named = Vec::new();
    while let Some(i) = args.iter().position(|a| a == "--card") {
        let Some(name) = args.get(i + 1).cloned() else {
            return usage();
        };
        named.push(name);
        args.drain(i..i + 2);
    }
    let Some(random) = Random::take(&mut args) else {
        return usage();
    };
    let only = match take_lines_flag(&mut args, "--names") {
        Ok(set) => set,
        Err(code) => return code,
    };
    let only_cards = match take_lines_flag::<Vec<_>>(&mut args, "--cards") {
        Ok(set) => set,
        Err(code) => return code,
    };
    let edits = match take_lines_flag::<Vec<_>>(&mut args, "--shrink") {
        Ok(edits) => edits,
        Err(code) => return code,
    };
    if edits.is_some() && args.first().is_none_or(|arg| arg != "dump") {
        return usage();
    }
    let options = DumpOptions {
        checkpoints: take_flag(&mut args, "--checkpoints"),
        mana_pools: take_flag(&mut args, "--mana-pools"),
    };
    let mut dump = Dump {
        options,
        random,
        named: Cards::new(&named),
        only: only.as_ref(),
        only_cards: only_cards.as_ref().map(Cards::new),
        page: None,
        pages: None,
        edits: edits.as_deref(),
    };
    dump.pages = match PageStream::take(&mut args) {
        Ok(pages) => pages,
        Err(code) => return code,
    };
    dump.page = match Page::take(&mut args, &dump) {
        Ok(page) => page,
        Err(code) => return code,
    };
    if let Some(edits) = dump.edits {
        if dump.page.is_some()
            || dump.pages.is_some()
            || edits.is_empty()
            || only
                .as_ref()
                .is_none_or(|names: &BTreeSet<String>| names.len() != 1)
        {
            return usage();
        }
    } else if dump.page.is_some() && dump.pages.is_some() {
        return usage();
    }
    match (args.as_slice(), named.as_slice()) {
        ([command], []) if command == "inventory" => inventory(),
        ([command], []) if command == "sources" => sources(),
        ([run], [card]) if run == "run" => run_card(card),
        ([check], []) if check == "check" => {
            let listed: Vec<String> = std::io::stdin()
                .lines()
                .map_while(Result::ok)
                .filter(|line| !line.trim().is_empty())
                .collect();
            check_cards(&listed)
        }
        ([check], _) if check == "check" => check_cards(&named),
        ([generated], [_, ..]) if generated == "generated" => generated_cards(&named),
        ([command], _) if command == "dump" => write_dump(&dump, std::io::stdout().lock(), "-"),
        ([command, path], _) if command == "dump" => match std::fs::File::create(path) {
            Ok(file) => write_dump(&dump, std::io::BufWriter::new(file), path),
            Err(e) => {
                eprintln!("vellum_scenario: {path}: {e}");
                ExitCode::FAILURE
            }
        },
        _ => usage(),
    }
}

fn take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    let Some(index) = args.iter().position(|arg| arg == flag) else {
        return false;
    };
    args.remove(index);
    true
}

/// What `dump` writes: the requested random scenarios, the generated
/// scenarios of the `named` cards complete from the store, and, when `only` or `only_cards` is
/// given, only the scenarios they select (`CARD / SCENARIO` labels or `CARD` names). When cards
/// are named, the generated scenarios of no other card are written.
struct Dump<'a> {
    options: DumpOptions,
    edits: Option<&'a [String]>,
    random: Random,
    named: Cards<'a>,
    only: Option<&'a BTreeSet<String>>,
    only_cards: Option<Cards<'a>>,
    page: Option<Page>,
    pages: Option<PageStream>,
}

impl Dump<'_> {
    fn matches_only_cards(&self, card: &str) -> bool {
        self.only_cards
            .as_ref()
            .is_none_or(|cards| cards.matches(card))
            && self
                .page
                .as_ref()
                .is_none_or(|page| page.cards.contains(card))
    }

    fn wants(&self, card: &str, scenario: &str) -> bool {
        self.matches_only_cards(card)
            && self
                .only
                .is_none_or(|only| only.contains(&format!("{card} / {scenario}")))
    }

    /// Whether any scenario of `card` is wanted, so its derived scenarios and witnesses are worth
    /// generating.
    fn wants_card(&self, card: &str) -> bool {
        self.matches_only_cards(card)
            && self
                .only
                .is_none_or(|only| selectors::has_label(only, card))
    }
}

/// Writes the dump to `out` (`path` names it in an error), as [`dump_lines`] gives it.
fn write_dump(dump: &Dump, mut out: impl std::io::Write, path: &str) -> ExitCode {
    let written = if let Some(stream) = &dump.pages {
        write_pages(dump, stream, &mut out)
    } else {
        let mut rows = 0;
        dump_lines(dump, |line| {
            rows += 1;
            out.write_all(line.as_bytes())?;
            out.write_all(b"\n")
        })
        .and_then(|()| {
            if let Some(page) = &dump.page {
                writeln!(out, "# {rows} {}", page.more)?;
            }
            out.flush()
        })
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vellum_scenario: {path}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The scenarios a dump writes: every card's hand-written scenarios, the witnesses among the
/// generated ones of the cards built from library effects and of the named cards complete from
/// the store, then the random ones of the dump's seeds, each wanted one as a line of JSON
/// passed to `write`, sorted by card, then by scenario name.
/// Threads play the scenarios a chunk at a time, so the lines stream out in order while only a
/// chunk of them is held.
fn dump_lines(dump: &Dump, write: impl FnMut(&str) -> std::io::Result<()>) -> std::io::Result<()> {
    let random = dump.random.scenarios(dump.wants_card(generate::CARD));
    let mut cards = crate::scenarios().to_vec();
    // The rules library's entries' scenarios, each as its card's.
    for (card, of_entry) in crate::library::by_card() {
        cards.push((card, of_entry));
    }
    // The generated scenarios of the cards built from library effects, and of the named
    // cards complete from the store, each as its card's. A dump for named cards or a scoped
    // selection generates only the cards it will keep, so it skips unrelated cards and a draft
    // it was not asked for can't make it crash.
    let defs: Vec<_> = crate::CARDS
        .cards()
        .iter()
        .copied()
        .filter(|def| {
            (dump.named.is_empty() || dump.named.contains(def.name)) && dump.wants_card(def.name)
        })
        .collect();
    let mut derived: Vec<(&'static vellum_card::CardDef, &[Scenario])> = Vec::new();
    for part in defs.chunks(REPORTED) {
        derived.extend(crew().map(part, |&def| (def, derive::of_card(def))));
        report("generated scenarios for", derived.len(), defs.len());
    }
    derived.retain(|(_, scenarios)| !scenarios.is_empty());
    for &def in crate::CARDS.from_store() {
        if dump.named.contains(def.name) && dump.wants_card(def.name) {
            derived.push((def, derive::for_card(def).scenarios.leak()));
        }
    }
    let witnesses = witnesses_of(&derived);
    cards.extend(witnesses.iter().map(|(card, s)| (*card, s.as_slice())));
    cards.push((generate::CARD, random.as_slice()));
    let mut wanted: Vec<(&str, &Scenario)> = cards
        .iter()
        .flat_map(|&(card, scenarios)| scenarios.iter().map(move |s| (card, s)))
        .collect();
    wanted.retain(|(card, s)| dump.wants(card, s.name));
    wanted.sort_by(|a, b| (a.0, a.1.name).cmp(&(b.0, b.1.name)));

    if let Some(edits) = dump.edits {
        return vellum_scenario::write_edits(&crate::CARDS, &wanted, edits, dump.options, write);
    }
    write_wanted(&wanted, dump.options, write)
}

fn write_wanted(
    wanted: &[(&str, &Scenario)],
    options: DumpOptions,
    mut write: impl FnMut(&str) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut rest = wanted;
    while !rest.is_empty() {
        // Asked for each chunk, because the grant can change while the dump runs.
        let threads = cores();
        let (chunk, after) = rest.split_at(rest.len().min(threads * 16));
        rest = after;
        // One contiguous part of the chunk per thread, joined in order.
        let parts: Vec<Vec<String>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .chunks(chunk.len().div_ceil(threads))
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|&(card, scenario)| {
                                options.entry_json(&crate::CARDS, card, scenario)
                            })
                            .collect()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("writing a scenario's line panicked"))
                .collect()
        });
        for line in parts.iter().flatten() {
            write(line)?;
        }
    }
    Ok(())
}

/// The threads a command shares its cards among, as many as [`cores`] says while it works.
fn crew() -> Crew {
    Crew::following(cores)
}

/// The threads a command runs now: one per core, within Ignite's grant when it runs under the
/// daemon. The daemon keeps the grant's current size in the file `IGNITE_CORES_FILE` names, and
/// `IGNITE_CORES` is the size it started with.
fn cores() -> usize {
    let available = std::thread::available_parallelism().map_or(4, usize::from);
    let size = |text: String| text.trim().parse::<std::num::NonZeroUsize>().ok();
    std::env::var_os("IGNITE_CORES_FILE")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(size)
        .or_else(|| std::env::var("IGNITE_CORES").ok().and_then(size))
        .map_or(available, |grant| grant.get().min(available))
}

/// Each card's generated scenarios that are exported to the oracles
/// ([`crate::mutation::witnesses_among`]), in the order of `derived`, the cards shared
/// among threads.
fn witnesses_of(
    derived: &[(&'static vellum_card::CardDef, &[Scenario])],
) -> Vec<(&'static str, Vec<Scenario>)> {
    let mut chosen = Vec::with_capacity(derived.len());
    for part in derived.chunks(REPORTED) {
        chosen.extend(crew().map(part, |&(def, generated)| {
            let names = crate::mutation::witnesses_among(def, generated);
            let kept = generated
                .iter()
                .filter(|s| names.contains(&s.name))
                .copied()
                .collect();
            (def.name, kept)
        }));
        report("chose witnesses for", chosen.len(), derived.len());
    }
    chosen
}

/// How many cards a dump works through between two lines of progress ([`report`]).
const REPORTED: usize = 500;

/// Says on the standard error how far a dump of more than a few cards has come. It writes its
/// first scenario only after it has worked through every card, which takes ten minutes on a slow
/// machine, and Ignite ends a listing that prints nothing for 15 minutes.
fn report(done: &str, cards: usize, of: usize) {
    if of > REPORTED {
        eprintln!("vellum_scenario: {done} {cards} of {of} cards");
    }
}

/// The card called `name`: by Vellum's name, or by the card store's, which names a double-faced
/// card "Front // Back" where Vellum names it by its front face (CR 712.6a).
fn find(name: &str) -> Option<&'static vellum_card::CardDef> {
    find_in(&crate::CARDS, name)
}

fn find_in(table: &CardTable, name: &str) -> Option<&'static vellum_card::CardDef> {
    let front = name.split(" // ").next().unwrap_or(name);
    table.get(name).or_else(|| table.get(front))
}

/// Plays the scenarios of the card called `name` in the strict runner.
fn run_card(name: &str) -> ExitCode {
    let Some(def) = find(name) else {
        eprintln!("vellum_scenario: no card named {name} is built");
        return ExitCode::from(2);
    };
    let written: Vec<&Scenario> =
        std::iter::once((def.name, crate::written_scenarios_for(def.name)))
            .chain(crate::library::by_card())
            .filter(|&(card, _)| card == def.name)
            .flat_map(|(_, scenarios)| scenarios)
            .collect();
    let derived = derive_card(def);
    let mut failed = 0;
    for (kind, scenario) in written.iter().map(|&s| ("hand-written", s)).chain(
        derived
            .iter()
            .flat_map(|d| &d.scenarios)
            .map(|s| ("generated", s)),
    ) {
        match vellum_scenario::run(&crate::CARDS, scenario) {
            Ok(()) => println!("pass {kind}: {}", scenario.name),
            Err(e) => {
                failed += 1;
                println!("fail {kind}: {e}");
            }
        }
    }
    let unplayable = derived.as_ref().map_or(&[][..], |d| &d.failures[..]);
    for why in unplayable {
        println!("fail generated: a run could not be played: {why}");
    }
    let naming = crate::scenario_names::problems(
        def.name,
        written
            .iter()
            .copied()
            .chain(derived.iter().flat_map(|d| &d.scenarios)),
    );
    for problem in &naming {
        println!("fail names: {problem}");
    }
    let failed = failed + naming.len();
    let cut = match derived.as_ref().map_or(0, |generated| generated.cut) {
        0 => String::new(),
        cut => format!(" ({cut} generated answers cut at the per-opening limit)"),
    };
    let generated = derived.as_ref().map_or(0, |d| d.scenarios.len());
    let custom = if derived.is_none() {
        " (a Rust body: none generated)"
    } else {
        ""
    };
    println!(
        "{} hand-written, {generated} generated{custom}, {} failed{cut}",
        written.len(),
        failed + unplayable.len()
    );
    if failed + unplayable.len() == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Each named card's check, one JSON line per card, printed and flushed as each card finishes so
/// a hung or preempted batch does not lose the verdicts of cards that already finished. The cards
/// are shared among threads, and so are the scenarios and mutants of each, so that one slow card
/// is not left on one thread.
fn check_cards(names: &[String]) -> ExitCode {
    use std::io::Write as _;

    let crew = crew();
    let results = crew.map(names, |name| {
        let found = check_card(name, &crew);
        let differs = find(name).map(pairs::differences).unwrap_or_default();
        let passed = found.failures.is_empty() && found.unproven.is_empty() && differs.is_empty();
        let line = serde_json::json!({
            "card": name,
            "outcome": if passed { "pass" } else { "fail" },
            "failures": found.failures,
            "unproven": found.unproven,
            "differs": differs,
        });
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
        passed
    });
    if results.into_iter().all(|pass| pass) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Each card file's `sources` line, the cards shared among threads.
fn sources() -> ExitCode {
    let mut library_by_card: BTreeMap<&'static str, Vec<&'static [Scenario]>> = BTreeMap::new();
    for (card, scenarios) in crate::library::by_card() {
        library_by_card.entry(card).or_default().push(scenarios);
    }
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    // The registry lists scenarios in card order. Look up each definition by name once
    // instead of scanning the scenario table for each card.
    for line in crew().map(crate::scenarios(), |&(name, written)| {
        let def = crate::CARDS
            .get(name)
            .expect("one definition per card file");
        // `check` plays the scenarios again with the engine checks this skips.
        vellum_scenario::without_engine_checks(|| sources_of(def, written, &library_by_card))
    }) {
        use std::io::Write as _;
        if writeln!(out, "{line}").is_err() {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// The `sources` line of `def`: the cards named as `interaction` by the scenarios its check
/// plays, the rules library's among them, and the digest of its generated scenarios' plan
/// ([`derive::plan`]), or of the scenarios themselves for a card that has no plan.
fn sources_of(
    def: &'static vellum_card::CardDef,
    written: &[Scenario],
    library_by_card: &BTreeMap<&'static str, Vec<&'static [Scenario]>>,
) -> String {
    let plan = derive::plan(def);
    let generated = match &plan {
        Some(_) => Vec::new(),
        None => derive_card(def).map_or_default(|d| d.scenarios),
    };
    let mut interaction: Vec<&str> = written
        .iter()
        .chain(
            library_by_card
                .get(def.name)
                .into_iter()
                .flat_map(|lists| lists.iter().flat_map(|s| s.iter())),
        )
        .chain(def.tokens.iter().flat_map(|t| {
            library_by_card
                .get(t.name)
                .into_iter()
                .flat_map(|lists| lists.iter().flat_map(|s| s.iter()))
        }))
        .chain(&generated)
        .flat_map(|s| s.interaction.iter().copied())
        .chain(plan.iter().flat_map(|plan| plan.custom.iter().copied()))
        .filter(|&card| card != def.name)
        .collect();
    interaction.sort_unstable();
    interaction.dedup();
    let digest = plan.map_or_else(|| derive::digest::scenarios(&generated), |plan| plan.digest);
    let mut line = String::with_capacity(128 + interaction.len() * 24);
    line.push_str("{\"card\":");
    line.push_str(&json_string(def.name));
    line.push_str(",\"digest\":\"");
    line.push_str(&digest);
    line.push_str("\",\"interaction\":[");
    for (i, card) in interaction.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        line.push_str(&json_string(card));
    }
    line.push_str("]}");
    line
}

/// What the check of the card called `name` found, a panic among it.
fn check_card(name: &str, crew: &Crew) -> crate::card_check::Findings {
    use crate::card_check::{self, Findings};

    let failed = |failures| Findings {
        failures,
        unproven: Vec::new(),
    };
    let check: Box<dyn Fn() -> Findings> = if name == card_check::LIBRARY {
        Box::new(move || failed(card_check::library()))
    } else if name == card_check::NAMES {
        Box::new(move || failed(crate::scenario_names::hand_written_problems()))
    } else if name == card_check::DEFINITIONS {
        Box::new(move || failed(card_check::definitions()))
    } else if let Some(def) = find(name) {
        Box::new(move || card_check::check(def, crew))
    } else {
        return failed(vec![format!("no card named {name} is built")]);
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)).unwrap_or_else(|panic| {
        let why = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("no message");
        failed(vec![format!("{name}: the check panicked: {why}")])
    })
}

/// A Rust body cannot be read by the scenario generator.
fn derive_card(def: &'static vellum_card::CardDef) -> Option<derive::Generated> {
    (!derive::has_custom_body(def)).then(|| derive::for_card(def))
}

/// Prints the mutation report of each card in `names`, one JSON line each, in one process so
/// that a batch of cards pays for one start.
fn generated_cards(names: &[String]) -> ExitCode {
    let mut code = ExitCode::SUCCESS;
    for name in names {
        let Some(def) = find(name) else {
            eprintln!("vellum_scenario: no card named {name} is built");
            return ExitCode::from(2);
        };
        if !generated_card(def) {
            code = ExitCode::FAILURE;
        }
    }
    code
}

/// Prints one card's mutation report; false when its generated runs could not be played.
fn generated_card(def: &'static vellum_card::CardDef) -> bool {
    let written = crate::written_scenarios_for(def.name).len()
        + crate::library::by_card()
            .filter(|&(card, _)| card == def.name)
            .map(|(_, scenarios)| scenarios.len())
            .sum::<usize>();
    let derived = derive_card(def);
    let (scenarios, cut) = if let Some(derived) = &derived {
        if !derived.failures.is_empty() {
            eprintln!("{}", derived.failures.join("\n"));
            println!(
                "{}",
                serde_json::json!({"card": def.name, "failures": derived.failures})
            );
            return false;
        }
        (derived.scenarios.as_slice(), derived.cut)
    } else {
        (&[][..], 0)
    };
    let report = crate::mutation::generated(def, scenarios, &crew());
    let exported = crate::mutation::witnesses_among(def, scenarios).len();
    println!(
        "{}",
        serde_json::json!({
            "card": def.name,
            "written": written,
            "generated": scenarios.len(),
            "exported": exported,
            "mutants": report.mutants,
            "survivors": report.survivors,
            "blind": report.blind,
            "kinds": report.kinds,
            "unmutated": report.unmutated,
            "cut": cut,
        })
    );
    true
}

/// Prints, for each pair in the JSON list in `file`, whether the draft's ability has the same
/// value as the audited card's.
fn same(file: &str) -> ExitCode {
    let pairs: Vec<serde_json::Value> = match std::fs::read_to_string(file)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
    {
        Ok(pairs) => pairs,
        Err(e) => {
            eprintln!("vellum_scenario: {file}: {e}");
            return ExitCode::from(2);
        }
    };
    for pair in pairs {
        let card = pair["card"].as_str().unwrap_or_default();
        let audited = pair["audited"].as_str().unwrap_or_default();
        let index = pair["ability"]
            .as_u64()
            .and_then(|i| usize::try_from(i).ok());
        let (Some(def), Some(checked), Some(index)) = (find(card), find(audited), index) else {
            eprintln!("vellum_scenario: no built card for {pair}");
            return ExitCode::from(2);
        };
        let Some(compared) = crate::agree::compare(def, index, checked) else {
            eprintln!("vellum_scenario: no such ability: {pair}");
            return ExitCode::from(2);
        };
        let mut line = pair;
        line["same"] = compared.same().into();
        line["draft_debug"] = compared.draft.into();
        line["audited_debug"] = compared.audited.into();
        println!("{line}");
    }
    ExitCode::SUCCESS
}

fn inventory() -> ExitCode {
    let table = &crate::CARDS;
    let cards: Vec<_> = table
        .cards()
        .iter()
        .chain(table.from_store())
        .map(|def| {
            let faces: Vec<_> = def
                .printed_face_ixs()
                .map(|face| def.face_name(face))
                .collect();
            serde_json::json!({"name": def.name, "faces": faces})
        })
        .collect();
    println!("{}", serde_json::json!(cards));
    ExitCode::SUCCESS
}

/// Prints the rendered rules text of the cards named, or of every card written in a file.
/// With `--json --written`, reads one name per line from stdin and skips names with no file.
fn render(args: &[String]) -> ExitCode {
    let json = args.first().is_some_and(|a| a == "--json");
    let names = if json { &args[1..] } else { args };
    let defs: Vec<&'static vellum_card::CardDef> = if json && names == ["--written"] {
        // The check reads only file-backed cards. A missing name is itself a check result.
        // Reading names from stdin keeps an entire allowlist within the Windows argument limit.
        let Ok(names) = std::io::stdin().lines().collect::<Result<Vec<_>, _>>() else {
            eprintln!("vellum_scenario: could not read card names from stdin");
            return ExitCode::FAILURE;
        };
        let table = CardTable::new(crate::CARDS.cards());
        names
            .iter()
            .filter_map(|name| find_in(&table, name))
            .collect()
    } else if names.is_empty() {
        crate::CARDS.cards().to_vec()
    } else {
        let mut defs = Vec::new();
        for name in names {
            let Some(def) = find(name) else {
                eprintln!("vellum_scenario: no card named {name:?}");
                return ExitCode::FAILURE;
            };
            defs.push(def);
        }
        defs
    };
    if json {
        for def in defs {
            let faces: Vec<String> = def
                .printed_face_ixs()
                .map(|face| {
                    let text = vellum_card_text::render_face(def, face);
                    format!(
                        "{{\"name\": {}, \"text\": {}}}",
                        json_string(def.face_name(face)),
                        json_string(&text)
                    )
                })
                .collect();
            println!(
                "{{\"name\": {}, \"faces\": [{}]}}",
                json_string(def.name),
                faces.join(", ")
            );
        }
        return ExitCode::SUCCESS;
    }
    let texts: Vec<String> = defs
        .iter()
        .map(|def| {
            def.printed_face_ixs()
                .map(|face| {
                    let text = vellum_card_text::render_face(def, face);
                    format!("{}\n{text}", def.face_name(face))
                })
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .collect();
    println!("{}", texts.join("\n\n"));
    ExitCode::SUCCESS
}

/// `text` as a JSON string literal (RFC 8259 §7): quotes, backslashes and control characters
/// escaped, everything else as it is.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
