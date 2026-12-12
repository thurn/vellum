//! A seeded fixture plays a game between agents, so any change to the engine, the agents or
//! a test deck can change where that game goes. When the game ends before the fixture's stop
//! (a `late-game` game no longer lasting to turn 16, or a `choice-trigger-order` game no
//! longer reaching an order prompt), the fixture is played again from the next seeds in turn,
//! and the first game that reaches the stop is recorded. The stop and its conditions are what
//! a fixture promises, not the seed: before this, each such change failed every check that
//! reads the fixture until someone picked a new seed by hand, and on 2026-12-12 that held
//! `master` back three times in one day.

use vellum_session::ipc::FixtureMessage;

use super::Definition;

/// How many seeds after the definition's are tried before the fixture fails. Each failed seed
/// costs one whole game, and a stop that none of nine games reaches needs a new definition.
pub(super) const MORE_SEEDS: u64 = 8;

/// Why one game's recording could not be made.
pub(super) struct Missed {
    why: String,
    /// The game ended before the stop, which another seed may reach.
    ended: bool,
}

impl Missed {
    pub(super) fn ended(why: String) -> Missed {
        Missed { why, ended: true }
    }
}

impl From<String> for Missed {
    fn from(why: String) -> Missed {
        Missed { why, ended: false }
    }
}

/// The recording `play` makes from `def`'s seed, or from the first of the next
/// [`MORE_SEEDS`] seeds whose game reaches the stop. A board, which has no seed, is played
/// once. Each seat's recording walks the same seeds, so both see the same game.
pub(super) fn record(
    def: &Definition,
    mut play: impl FnMut(Option<u64>) -> Result<Vec<FixtureMessage>, Missed>,
) -> Result<Vec<FixtureMessage>, String> {
    let Some(first) = def.seed else {
        return play(None).map_err(|missed| missed.why);
    };
    let mut seed = first;
    loop {
        match play(Some(seed)) {
            Ok(messages) => return Ok(messages),
            Err(missed) if missed.ended && seed.wrapping_sub(first) < MORE_SEEDS => {
                seed = seed.wrapping_add(1);
            }
            Err(Missed { why, ended: true }) => {
                return Err(format!(
                    "{why} at seeds {first} to {seed}: give the fixture a seed whose game \
                     reaches its stop"
                ));
            }
            Err(missed) => return Err(missed.why),
        }
    }
}
