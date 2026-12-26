//! The emoji beside a ticket's ID, which says what kind of work the ticket is.

use super::components::{attrs, esc};

/// The label that names a ticket's kind of work outright, as `work:quality`. It overrides
/// everything the card would otherwise infer.
const OVERRIDE: &str = "work:";

/// One kind of work, and how a ticket that does not name its kind is recognized.
struct WorkKind {
    /// The name a `work:` label uses.
    name: &'static str,
    emoji: &'static str,
    /// What the emoji means, for its tooltip.
    meaning: &'static str,
    /// Labels that mark this kind. One ending in `:` matches every label it begins.
    labels: &'static [&'static str],
    ticket_types: &'static [&'static str],
    /// First words of a title that mark this kind, in lower case.
    verbs: &'static [&'static str],
}

const fn kind(name: &'static str, emoji: &'static str, meaning: &'static str) -> WorkKind {
    WorkKind {
        name,
        emoji,
        meaning,
        labels: &[],
        ticket_types: &[],
        verbs: &[],
    }
}

/// Every kind of work. A ticket is the first one it matches, so a specific job comes before the
/// general kind it is also an example of.
const KINDS: [WorkKind; 18] = [
    WorkKind {
        labels: &["justiciar"],
        ..kind("justiciar", "⚖️", "Justiciar")
    },
    WorkKind {
        labels: &["incident", "ci-incident"],
        ..kind("incident", "🚨", "Resolving an incident")
    },
    WorkKind {
        ticket_types: &["meta"],
        ..kind("scheduled", "🗓️", "Running a scheduled process")
    },
    WorkKind {
        ticket_types: &["epic"],
        ..kind("epic", "🗺️", "Epic")
    },
    WorkKind {
        labels: &["train-repair", "train-adaptation"],
        ..kind("train", "🚂", "Repairing a release train")
    },
    WorkKind {
        labels: &["regression"],
        ..kind("regression", "⏪", "Fixing a regression")
    },
    WorkKind {
        labels: &["flaky", "flaky-check"],
        ..kind("flaky", "🎲", "Fixing flaky checks")
    },
    WorkKind {
        labels: &["test-only-regression"],
        ticket_types: &["chore"],
        verbs: &["refactor", "split", "delete"],
        ..kind("quality", "🧹", "Improving code or test quality")
    },
    WorkKind {
        labels: &["found-by:", "sweep-failure", "nightly-failure"],
        ..kind("investigation", "🔬", "Investigating test findings")
    },
    WorkKind {
        labels: &["machine", "fleet"],
        ..kind("machine", "🖥️", "Fixing a machine or the fleet")
    },
    WorkKind {
        labels: &["improvement", "ci-cut", "check-budget", "count-creep"],
        ..kind("workflow", "⚡", "Improving workflow or efficiency")
    },
    WorkKind {
        labels: &["bug-report"],
        ..kind("report", "💬", "Handling a bug report")
    },
    WorkKind {
        labels: &["review", "audit"],
        verbs: &["review", "review:"],
        ..kind("review", "👀", "Reviewing or auditing")
    },
    WorkKind {
        verbs: &["verify", "confirm"],
        ..kind("verify", "✅", "Confirming a result")
    },
    WorkKind {
        verbs: &["run", "measure", "record"],
        ..kind("process", "📊", "Running or measuring something")
    },
    WorkKind {
        labels: &["docs"],
        ..kind("docs", "📝", "Writing documentation")
    },
    WorkKind {
        labels: &["hub"],
        ..kind("upkeep", "⚙️", "Upkeep")
    },
    WorkKind {
        ticket_types: &["bug"],
        ..kind("bug", "⚒️", "Fixing a bug")
    },
];

/// The first letter of the ID of a scheduled ticket, and so of every round copied from one. A
/// round is an ordinary task, and only its ID says that a schedule filed it.
const SCHEDULED_ID: char = 'M';

/// The kind of a ticket that matches none of [`KINDS`].
const FEATURE: WorkKind = kind("feature", "✨", "Building a feature");

impl WorkKind {
    fn matches(&self, ticket_type: &str, verb: &str, labels: &[String]) -> bool {
        self.ticket_types.contains(&ticket_type)
            || self.verbs.contains(&verb)
            || labels.iter().any(|label| {
                self.labels.iter().any(|known| {
                    label == known || (known.ends_with(':') && label.starts_with(known))
                })
            })
    }
}

/// The kind of a ticket: the one its `work:` label names, or else the first it matches. A
/// `work:` label that names no kind is ignored.
fn kind_of(id: &str, ticket_type: &str, title: &str, labels: &[String]) -> &'static WorkKind {
    let named = labels
        .iter()
        .filter_map(|label| label.strip_prefix(OVERRIDE))
        .find_map(|name| {
            KINDS
                .iter()
                .chain([&FEATURE])
                .find(|kind| kind.name == name)
        });
    let ticket_type = if id.starts_with(SCHEDULED_ID) {
        "meta"
    } else {
        ticket_type
    };
    let verb = title
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    named
        .or_else(|| {
            KINDS
                .iter()
                .find(|kind| kind.matches(ticket_type, &verb, labels))
        })
        .unwrap_or(&FEATURE)
}

/// A card's ticket ID, already formatted for display, after the emoji for its kind of work.
pub fn marked_id(id: &str, ticket_type: &str, title: &str, labels: &[String]) -> String {
    let kind = kind_of(id, ticket_type, title, labels);
    format!(
        "<span class=\"c-card-id\"><span class=\"c-work-kind\" role=\"img\"{}>{}</span>{}</span>",
        attrs(&[
            ("aria-label", Some(kind.meaning)),
            ("data-tip", Some(kind.meaning)),
        ]),
        esc(kind.emoji),
        super::components::mono(id)
    )
}

#[cfg(test)]
mod tests {
    use super::kind_of;

    fn emoji(ticket_type: &str, title: &str, labels: &[&str]) -> &'static str {
        let labels: Vec<String> = labels.iter().map(|label| (*label).to_owned()).collect();
        kind_of("T1", ticket_type, title, &labels).emoji
    }

    #[test]
    fn a_ticket_shows_its_most_specific_kind_of_work() {
        for (ticket_type, title, labels, expected) in [
            ("task", "A loop is stuck", &["hub", "justiciar"][..], "⚖️"),
            ("bug", "Regression: a check", &["regression", "hub"], "⏪"),
            (
                "bug",
                "Investigate findings",
                &["found-by:fuzz", "hub"],
                "🔬",
            ),
            ("task", "Verify staging failure", &["hub"], "✅"),
            ("task", "Review: the queue", &[], "👀"),
            ("bug", "No verdict for a day", &["hub"], "⚙️"),
            ("bug", "Text overlaps a total", &["tier:light"], "⚒️"),
            // A label that only says where a ticket runs is not its kind of work.
            ("task", "Add a prompt", &["needs:fleet", "machine:a"], "✨"),
            ("task", "", &[], "✨"),
        ] {
            assert_eq!(emoji(ticket_type, title, labels), expected, "{title}");
        }
    }

    #[test]
    fn a_round_of_a_scheduled_ticket_shows_as_scheduled() {
        assert_eq!(kind_of("M1.2", "task", "Balance the pool", &[]).emoji, "🗓️");
    }

    #[test]
    fn a_work_label_overrides_what_the_card_infers() {
        assert_eq!(emoji("bug", "Fix", &["regression", "work:quality"]), "🧹");
        assert_eq!(emoji("bug", "Fix", &["work:feature"]), "✨");
        assert_eq!(emoji("bug", "Fix", &["work:unknown"]), "⚒️");
    }
}
