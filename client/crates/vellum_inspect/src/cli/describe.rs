//! `describe`: what `info`, `tree` and `check` print for every spec moment of several cards, in
//! one process. `just client spec` formats it. Starting a process for each of those opened the
//! recordings pack again each time, so a sweep of 45 cards took more than an hour.

use serde_json::{Value, json};

use super::options::{Options, Usage, seat_word, side_of};
use super::{Printed, Ran, main};
use crate::{runner, scene};

/// The stack of a thread that runs one command: `info` and `tree` recurse deeper than a spawned
/// thread's usual stack holds on Windows.
const STACK_BYTES: usize = 64 * 1024 * 1024;

const SEATS: &str = "--seats";
const LAYOUTS: &str = "--layouts";
const MOMENT: &str = "--moment";

pub(super) const VALUES: &[&str] = &[SEATS, LAYOUTS, MOMENT];

/// One recording as one seat sees it, in one layout (`None` for the command's default).
struct Job {
    card: String,
    recording: String,
    seat: &'static str,
    layout: Option<String>,
}

pub(super) fn describe(options: &Options) -> Result<Printed, Usage> {
    if options.rest.is_empty() {
        return Err(Usage("describe needs at least one card's slug".to_owned()));
    }
    let seats: Vec<&str> = options
        .value(SEATS)
        .unwrap_or("you,opponent")
        .split(',')
        .collect();
    let layouts: Vec<Option<String>> = match options.value(LAYOUTS) {
        Some(list) => list.split(',').map(|l| Some(l.to_owned())).collect(),
        None => vec![None],
    };
    let moment = options.value(MOMENT);
    let mut jobs = Vec::new();
    for card in &options.rest {
        let prefix = format!("{card}/");
        for row in scene::list_limit(&prefix, None).map_err(Usage)? {
            let seat = seat_word(side_of(row.seat));
            let wanted = moment.is_none_or(|m| row.name == m || row.name == format!("{prefix}{m}"));
            if !row.name.starts_with(&prefix) || !seats.contains(&seat) || !wanted {
                continue;
            }
            for layout in &layouts {
                jobs.push(Job {
                    card: card.clone(),
                    recording: row.name.clone(),
                    seat,
                    layout: layout.clone(),
                });
            }
        }
    }
    let described = runner::each(&jobs, one);
    Ok(Printed::text(format!(
        "{}\n",
        json!({ "moments": described })
    )))
}

/// What `info`, each prompt's `tree` and `check` print for `job`.
fn one(job: &Job) -> Value {
    let mut view = vec!["--seat".to_owned(), job.seat.to_owned()];
    if let Some(layout) = &job.layout {
        view.extend(["--layout".to_owned(), layout.clone()]);
    }
    let run = |verb: &str, at: Option<&str>| {
        let mut args = vec![verb.to_owned(), job.recording.clone()];
        args.extend(view.iter().cloned());
        if let Some(at) = at {
            args.extend(["--at".to_owned(), at.to_owned()]);
        }
        on_own_stack(&args)
    };
    let info = run("info", None);
    let mut prompts: Vec<&str> = info.stdout.lines().filter_map(prompt).collect();
    if prompts.is_empty() {
        prompts.push("end");
    }
    let trees: Vec<Value> = prompts
        .iter()
        .map(|at| {
            let mut tree = printed(&run("tree", Some(at)));
            tree["at"] = json!(at);
            tree
        })
        .collect();
    json!({
        "card": job.card,
        "recording": job.recording,
        "seat": job.seat,
        "layout": job.layout,
        "info": printed(&info),
        "trees": trees,
        "check": printed(&run("check", None)),
    })
}

/// The `prompt:N` that a line of `info` lists, if it lists one.
fn prompt(line: &str) -> Option<&str> {
    let word = line.split_whitespace().next()?;
    let number = word.strip_prefix("prompt:")?;
    (line.starts_with(word) && number.parse::<u32>().is_ok()).then_some(word)
}

fn printed(ran: &Ran) -> Value {
    json!({ "code": ran.code, "text": format!("{}{}", ran.stdout, ran.stderr) })
}

/// Runs one command line on a thread with [`STACK_BYTES`] of stack. A panic fails that command
/// alone, as it does when the command is its own process.
fn on_own_stack(args: &[String]) -> Ran {
    let ran = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn_scoped(scope, || runner::caught(|| main(args)))
            .map_err(|error| error.to_string())
            .and_then(|thread| thread.join().unwrap_or_else(|_| Err("a panic".to_owned())))
    });
    ran.unwrap_or_else(|why| Ran {
        stdout: String::new(),
        stderr: format!("{why}\n"),
        code: 101,
    })
}
