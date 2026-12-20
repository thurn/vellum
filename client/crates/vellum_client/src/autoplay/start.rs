//! Where a run's game starts: dealt from a deck and played to its end, or at a card spec
//! moment and played until the viewer's first decision there has been finished.

use std::fmt;
use std::io::{self, Write};

use vellum_session::Seat;

use super::{REGULAR_WINDOW, Run, command};
use crate::options;

/// Where a run's game starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// A game of a deck dealt from the run's seed, played with random input to its end.
    Deck {
        /// A key in `vellum_protocol::DECKS`.
        deck: String,
    },
    /// The game of a card spec moment, started as `just client spec` starts it live
    /// (`vellum_cli::specs::prepare`). The run takes no random actions: it waits for the
    /// viewer's first decision there, hands it to a `Completer`, and passes once that decision
    /// has closed and the next view has arrived.
    Scenario {
        /// The card, by its name or slug.
        card: String,
        /// The moment's name in the card's spec, as `just client spec <card>` lists it.
        scenario: String,
    },
}

impl Start {
    /// Its part of a file name: the deck, or the card and scenario joined by a dash.
    #[must_use]
    pub fn file_part(&self) -> String {
        match self {
            Self::Deck { deck } => deck.clone(),
            Self::Scenario { card, scenario } => format!("{card}-{scenario}"),
        }
    }
}

/// Its option on the command line: `--deck <deck>` or `--scenario <card>/<scenario>`.
impl fmt::Display for Start {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Deck { deck } => write!(f, "--deck {deck}"),
            Self::Scenario { card, scenario } => write!(f, "--scenario {card}/{scenario}"),
        }
    }
}

/// Plays one `seed deck seat` line at a time for Ignite. Each game gets a fresh client and
/// session, while `crate::data::embedded` shares the parsed client data across games.
/// Each reply is the JSON encoding of the single game's `Result`, including its repeat command.
///
/// # Errors
///
/// Returns an error if the stream breaks. A failed game gets its own reply like any other.
pub fn batch() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lines() {
        let result = game(&line?).and_then(|run| command(&run, false));
        serde_json::to_writer(&mut out, &result)?;
        writeln!(out)?;
        out.flush()?;
    }
    Ok(())
}

fn game(line: &str) -> Result<Run, String> {
    let mut fields = line.split_whitespace();
    let (Some(seed), Some(deck), Some(seat), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("expected <seed> <deck> <seat>".to_owned());
    };
    Ok(Run {
        seed: options::seed(seed)?,
        start: Start::Deck {
            deck: options::deck(deck)?,
        },
        seat: if options::seat(seat)? == 0 {
            Seat::P0
        } else {
            Seat::P1
        },
        size: REGULAR_WINDOW,
    })
}
