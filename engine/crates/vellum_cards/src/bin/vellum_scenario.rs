//! `vellum_scenario render [--json] [NAME]...`: prints the rules text each named card's definition
//! renders to ([`vellum_card::render`]), each face under its name, or every card written in a file
//! when none is named, for comparing a definition with the card's Oracle text. With
//! `--json` it prints one JSON object per card and line, `{"name": .., "faces": [{"name": ..,
//! "text": ..}]}`, which `just card render` reads.
//!
//! `vellum_scenario dump [PATH] [--generated N] [--seed S] [--card NAME]... [--names FILE] [--cards FILE]`:
//! writes every card's scenarios as JSON lines, one scenario per line, to PATH or to standard
//! output, for the oracle exporters (architecture §17.2). The scenarios are each card's own and
//! its rules library entries', those of the scenarios generated for each card built from
//! library effects ([`vellum_cards::derive`]) that are exported to the oracles
//! ([`vellum_cards::mutation::witnesses_among`]), and the generated scenarios
//! ([`vellum_cards::generate`]) of the N seeds from S on (S is 1 by default; N is 0, so none,
//! by default). A seed whose script the runner refuses gives no scenario. A card complete from
//! the card store, which has no file, gets its generated scenarios only when a `--card` names
//! it: there are hundreds, and no sweep plays them all. When a `--card` names cards, only
//! their generated scenarios are made, so another card can't crash the dump. The lines are sorted by card, then by
//! scenario name, and are the same however many threads write them: one per core, or as many
//! as `IGNITE_CORES` grants. `--names FILE` writes only the scenarios FILE names, one
//! `CARD / SCENARIO` per line, and `--cards FILE` writes only the scenarios of the cards FILE
//! names, one `CARD` per line; both skip generating derived scenarios, choosing witnesses, and
//! generating random seeds for cards they do not select. It lives
//! here rather than in `vellum_scenario` because it needs the cards, and the cards depend on
//! that crate.
//!
//! `vellum_scenario run --card NAME`: plays one card's scenarios in the strict runner
//! ([`vellum_scenario::run`]), for `just card check`: the hand-written ones of its file, those of
//! the rules library's entries it is listed under, and the ones generated for it. It
//! prints a line per scenario and a count of each kind, and exits 1 when any fails, a
//! generated run could not be played or a scenario names a card it may not
//! ([`vellum_cards::scenario_names`]), and 2 when no card has that name.
//!
//! `vellum_scenario check [--card NAME]...`: runs each named card's check
//! ([`vellum_cards::card_check`]), or that of each card named on a line of standard input when
//! no `--card` names one, the cards shared among threads, and prints one JSON object per
//! card and line, `{"card": NAME, "outcome": "pass" | "fail", "failures": [..]}`, in the order
//! named, for the `card-scenarios` check family (`tools/src/vellum_tools/ignite/rust.py`). The
//! name [`vellum_cards::card_check::LIBRARY`] runs the check of the rules library's scenarios
//! that no card's check plays. A name no built card has, or a check that panics, is a failure of
//! that card. It exits 1 when any card fails.
//!
//! `vellum_scenario sources`: prints one JSON object per card file and line, `{"card": NAME,
//! "interaction": [..], "generated": [..]}`, in the order of the card files: the cards the
//! scenarios its check plays list as `interaction`, and its generated scenarios as the dump
//! writes their setup and actions. The `card-scenarios` family hashes them into each check's
//! digest, so an edit to one card file reruns only the checks whose sources it changed.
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
//! ([`vellum_cards::agree`]). Each line also holds both abilities as `Debug` prints them, under
//! `"draft_debug"` and `"audited_debug"`. An unknown card or index exits 2.

use std::fmt::Write as _;
use std::process::ExitCode;

use vellum_cards::{derive, generate};
use vellum_scenario::Scenario;

/// The seed of the first generated scenario: fixed, so a dump is the same each time.
const SEED: u64 = 1;

const USAGE: &str = "usage: vellum_scenario dump [PATH] [--generated N] [--seed S] [--card NAME]... \
                     [--names FILE] [--cards FILE] \
                     | run --card NAME | check [--card NAME]... | sources | generated --card NAME... \
                     | same FILE | render [--json] [NAME]... | inventory";

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "render") {
        return render(&args[1..]);
    }
    if let [command, file] = args.as_slice()
        && command == "same"
    {
        return same(file);
    }
    let mut named = Vec::new();
    while let Some(i) = args.iter().position(|a| a == "--card") {
        let Some(name) = args.get(i + 1).cloned() else {
            return usage();
        };
        named.push(name);
        args.drain(i..i + 2);
    }
    let mut generated = 0;
    if let Some(i) = args.iter().position(|a| a == "--generated") {
        let Some(Ok(n)) = args.get(i + 1).map(|n| n.parse()) else {
            return usage();
        };
        generated = n;
        args.drain(i..i + 2);
    }
    let mut seed = SEED;
    if let Some(i) = args.iter().position(|a| a == "--seed") {
        let Some(Ok(s)) = args.get(i + 1).map(|s| s.parse()) else {
            return usage();
        };
        seed = s;
        args.drain(i..i + 2);
    }
    let only = match take_lines_flag(&mut args, "--names") {
        Ok(set) => set,
        Err(code) => return code,
    };
    let only_cards = match take_lines_flag(&mut args, "--cards") {
        Ok(set) => set,
        Err(code) => return code,
    };
    let dump = Dump {
        generated,
        seed,
        named: &named,
        only: only.as_ref(),
        only_cards: only_cards.as_ref(),
    };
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

/// Parses an optional `flag FILE` pair from `args` into a set of non-empty lines.
fn take_lines_flag(
    args: &mut Vec<String>,
    flag: &str,
) -> Result<Option<std::collections::BTreeSet<String>>, ExitCode> {
    let Some(i) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    let Some(file) = args.get(i + 1) else {
        return Err(usage());
    };
    let text = std::fs::read_to_string(file).map_err(|e| {
        eprintln!("vellum_scenario: {file}: {e}");
        ExitCode::FAILURE
    })?;
    let lines = text
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    args.drain(i..i + 2);
    Ok(Some(lines))
}

/// What `dump` writes: the random scenarios of `generated` seeds from `seed` on, the generated
/// scenarios of the `named` cards complete from the store, and, when `only` or `only_cards` is
/// given, only the scenarios they select (`CARD / SCENARIO` labels or `CARD` names). When cards
/// are named, the generated scenarios of no other card are written.
struct Dump<'a> {
    generated: usize,
    seed: u64,
    named: &'a [String],
    only: Option<&'a std::collections::BTreeSet<String>>,
    only_cards: Option<&'a std::collections::BTreeSet<String>>,
}

impl Dump<'_> {
    fn card_matches(selector: &str, card: &str) -> bool {
        selector == card
            || selector.split(" // ").next() == Some(card)
            || card.split(" // ").next() == Some(selector)
    }

    fn matches_only_cards(&self, card: &str) -> bool {
        self.only_cards
            .is_none_or(|cards| cards.iter().any(|c| Self::card_matches(c, card)))
    }

    fn wants(&self, card: &str, scenario: &str) -> bool {
        self.matches_only_cards(card)
            && self
                .only
                .is_none_or(|only| only.contains(&format!("{card} / {scenario}")))
    }

    /// Whether `card` is one of the named cards. The tools may name a card with two faces by
    /// its card store name ("Front // Back"), and the engine knows it by its front face's.
    fn names(&self, card: &str) -> bool {
        self.named
            .iter()
            .any(|n| n == card || n.split(" // ").next() == Some(card))
    }

    /// Whether any scenario of `card` is wanted, so its derived scenarios and witnesses are worth
    /// generating.
    fn wants_card(&self, card: &str) -> bool {
        self.matches_only_cards(card)
            && self.only.is_none_or(|only| {
                let prefix = format!("{card} / ");
                only.iter().any(|n| n.starts_with(&prefix))
            })
    }

    fn is_scoped(&self) -> bool {
        self.only.is_some() || self.only_cards.is_some()
    }
}

/// Writes the dump to `out` (`path` names it in an error), as [`dump_lines`] gives it.
fn write_dump(dump: &Dump, mut out: impl std::io::Write, path: &str) -> ExitCode {
    let written = dump_lines(dump, |line| {
        out.write_all(line.as_bytes())?;
        out.write_all(b"\n")
    });
    match written.and_then(|()| out.flush()) {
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
/// ([`vellum_scenario::entry_json`]) passed to `write`, sorted by card, then by scenario name.
/// Threads play the scenarios a chunk at a time, so the lines stream out in order while only a
/// chunk of them is held.
fn dump_lines(
    dump: &Dump,
    mut write: impl FnMut(&str) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let random = if dump.generated > 0 && dump.wants_card(generate::CARD) {
        generate::scenarios(dump.generated, dump.seed)
    } else {
        Vec::new()
    };
    let mut cards = vellum_cards::scenarios().to_vec();
    // The rules library's entries' scenarios, each as its card's.
    for (card, of_entry) in vellum_cards::library::by_card() {
        cards.push((card, of_entry));
    }
    // The generated scenarios of the cards built from library effects, and of the named
    // cards complete from the store, each as its card's. A dump for named cards or a scoped
    // selection generates only the cards it will keep, so it skips unrelated cards and a draft
    // it was not asked for can't make it crash.
    let mut derived: Vec<(&'static vellum_card::CardDef, &[Scenario])> =
        if !dump.named.is_empty() || dump.is_scoped() {
            let defs: Vec<_> = vellum_cards::CARDS
                .cards()
                .iter()
                .copied()
                .filter(|def| {
                    (dump.named.is_empty() || dump.names(def.name)) && dump.wants_card(def.name)
                })
                .collect();
            derive_selected(&defs)
        } else {
            derive::all()
                .iter()
                .map(|&(card, generated)| (find(card).expect("a derived card is built"), generated))
                .collect()
        };
    for &def in vellum_cards::CARDS.from_store() {
        if dump.names(def.name) && dump.wants_card(def.name) {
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

    let threads = cores();
    for chunk in wanted.chunks(threads * 16) {
        // One contiguous part of the chunk per thread, joined in order.
        let parts: Vec<Vec<String>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .chunks(chunk.len().div_ceil(threads))
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|&(card, scenario)| {
                                vellum_scenario::entry_json(&vellum_cards::CARDS, card, scenario)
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

/// Generates derived scenarios for `defs`, shared across `cores()` threads in input order.
fn derive_selected(
    defs: &[&'static vellum_card::CardDef],
) -> Vec<(&'static vellum_card::CardDef, &'static [Scenario])> {
    let run = |part: &[&'static vellum_card::CardDef]| -> Vec<_> {
        part.iter()
            .map(|&def| (def, derive::of_card(def)))
            .filter(|&(_, s)| !s.is_empty())
            .collect()
    };
    if defs.len() <= 1 {
        return run(defs);
    }
    let threads = cores().min(defs.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = defs
            .chunks(defs.len().div_ceil(threads))
            .map(|part| scope.spawn(move || run(part)))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("generating derived scenarios panicked"))
            .collect()
    })
}

/// The threads a command shares its cards among: one per core, within Ignite's grant
/// (`IGNITE_CORES`) when it runs under the daemon.
fn cores() -> usize {
    let available = std::thread::available_parallelism().map_or(4, usize::from);
    std::env::var("IGNITE_CORES")
        .ok()
        .and_then(|value| value.parse::<std::num::NonZeroUsize>().ok())
        .map_or(available, |grant| grant.get().min(available))
}

/// Each card's generated scenarios that are exported to the oracles
/// ([`vellum_cards::mutation::witnesses_among`]), in the order of `derived`, the cards shared
/// among threads.
fn witnesses_of(
    derived: &[(&'static vellum_card::CardDef, &[Scenario])],
) -> Vec<(&'static str, Vec<Scenario>)> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let threads = cores();
    let next = AtomicUsize::new(0);
    let mut chosen: Vec<(usize, (&'static str, Vec<Scenario>))> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.min(derived.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&(def, generated)) = derived.get(i) else {
                            break;
                        };
                        let names = vellum_cards::mutation::witnesses_among(def, generated);
                        let kept = generated
                            .iter()
                            .filter(|s| names.contains(&s.name))
                            .copied()
                            .collect();
                        out.push((i, (def.name, kept)));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("choosing a card's witnesses panicked"))
            .collect()
    });
    chosen.sort_by_key(|&(i, _)| i);
    chosen.into_iter().map(|(_, entry)| entry).collect()
}

/// The card called `name`: by Vellum's name, or by the card store's, which names a double-faced
/// card "Front // Back" where Vellum names it by its front face (CR 712.6a).
fn find(name: &str) -> Option<&'static vellum_card::CardDef> {
    let front = name.split(" // ").next().unwrap_or(name);
    vellum_cards::CARDS
        .get(name)
        .or_else(|| vellum_cards::CARDS.get(front))
}

/// Plays the scenarios of the card called `name` in the strict runner.
fn run_card(name: &str) -> ExitCode {
    let Some(def) = find(name) else {
        eprintln!("vellum_scenario: no card named {name} is built");
        return ExitCode::from(2);
    };
    let written: Vec<&Scenario> =
        std::iter::once((def.name, vellum_cards::written_scenarios_for(def.name)))
            .chain(vellum_cards::library::by_card())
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
        match vellum_scenario::run(&vellum_cards::CARDS, scenario) {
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
    let naming = vellum_cards::scenario_names::problems(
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

/// Each named card's check, the cards shared among threads, one JSON line per card.
fn check_cards(names: &[String]) -> ExitCode {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let next = AtomicUsize::new(0);
    let mut lines: Vec<(usize, serde_json::Value, bool)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.min(names.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(name) = names.get(i) else { break };
                        let failures = check_card(name);
                        let line = serde_json::json!({
                            "card": name,
                            "outcome": if failures.is_empty() { "pass" } else { "fail" },
                            "failures": failures,
                        });
                        out.push((i, line, failures.is_empty()));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a card check's thread panicked"))
            .collect()
    });
    lines.sort_by_key(|&(i, ..)| i);
    let mut passed = true;
    for (_, line, pass) in lines {
        println!("{line}");
        passed &= pass;
    }
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Each card file's `sources` line, the cards shared among threads.
fn sources() -> ExitCode {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let defs = vellum_cards::CARDS.cards();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let next = AtomicUsize::new(0);
    let mut lines: Vec<(usize, String)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&def) = defs.get(i) else { break };
                        out.push((i, sources_of(def).to_string()));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a thread of `sources` panicked"))
            .collect()
    });
    lines.sort_by_key(|&(i, _)| i);
    for (_, line) in lines {
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// The `sources` line of `def`: the cards named as `interaction` by the scenarios its check
/// plays, the rules library's among them, and its generated scenarios.
fn sources_of(def: &'static vellum_card::CardDef) -> serde_json::Value {
    let generated = derive_card(def).map(|d| d.scenarios).unwrap_or_default();
    let library = vellum_cards::library::by_card()
        .filter(|&(card, _)| card == def.name || def.tokens.iter().any(|t| t.name == card))
        .flat_map(|(_, scenarios)| scenarios);
    let mut interaction: Vec<&str> = vellum_cards::written_scenarios_for(def.name)
        .iter()
        .chain(library)
        .chain(&generated)
        .flat_map(|s| s.interaction.iter().copied())
        .filter(|&card| card != def.name)
        .collect();
    interaction.sort_unstable();
    interaction.dedup();
    let generated: Vec<_> = generated.iter().map(vellum_scenario::Json).collect();
    serde_json::json!({
        "card": def.name,
        "interaction": interaction,
        "generated": generated,
    })
}

/// What the check of the card called `name` found, a panic among it.
fn check_card(name: &str) -> Vec<String> {
    use vellum_cards::card_check;

    let check: Box<dyn Fn() -> Vec<String> + std::panic::UnwindSafe> =
        if name == card_check::LIBRARY {
            Box::new(card_check::library)
        } else if let Some(def) = find(name) {
            Box::new(move || card_check::check(def))
        } else {
            return vec![format!("no card named {name} is built")];
        };
    std::panic::catch_unwind(check).unwrap_or_else(|panic| {
        let why = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("no message");
        vec![format!("{name}: the check panicked: {why}")]
    })
}

/// A Rust body cannot be read by the scenario generator.
fn derive_card(def: &'static vellum_card::CardDef) -> Option<derive::Generated> {
    (!derive::custom().contains(&def.name)).then(|| derive::for_card(def))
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
    let written = vellum_cards::written_scenarios_for(def.name).len()
        + vellum_cards::library::by_card()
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
    let report = vellum_cards::mutation::generated(def, scenarios);
    let exported = vellum_cards::mutation::witnesses_among(def, scenarios).len();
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
        let Some(compared) = vellum_cards::agree::compare(def, index, checked) else {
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
    let table = &vellum_cards::CARDS;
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
fn render(args: &[String]) -> ExitCode {
    let json = args.first().is_some_and(|a| a == "--json");
    let names = if json { &args[1..] } else { args };
    let defs: Vec<&'static vellum_card::CardDef> = if names.is_empty() {
        vellum_cards::CARDS.cards().to_vec()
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
                    let text = vellum_card::render::render_face(def, face);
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
                    let text = vellum_card::render::render_face(def, face);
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
