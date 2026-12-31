//! The options of a game between teams. They are vocabulary, so that a format and a card's
//! scenarios state them alike.

use crate::ids::Seat;

/// Which seats are teammates, and what a team shares. Each option is independent of the others,
/// so a mode may combine them freely within what the engine's `Format::new` accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is an option of its own that a mode turns on"
)]
pub struct TeamRules {
    /// The team of each seat, numbered from 0. Entries past the last seat are ignored.
    pub of_seat: [u8; Seat::MAX],
    /// Teams take turns, have priority, attack and block together (CR 805).
    pub shared_turns: bool,
    /// Teammates share one life total and their poison counters, and win and lose together
    /// (CR 810.8 to 810.10).
    pub shared_totals: bool,
    /// The seats whose loss is their team's loss, such as an emperor's (CR 104.3i). Entries
    /// past the last seat are ignored.
    pub leaders: [bool; Seat::MAX],
    /// Which teammates may look at a player's hand.
    pub hands: TeamHands,
    /// The team that plays first skips its first draw step (CR 103.8b).
    pub first_team_skips_draw: bool,
    /// Each creature can be handed to a teammate (CR 804).
    pub deploy_creatures: bool,
}

/// Which teammates may look at a player's hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TeamHands {
    Hidden,
    /// Those who sit next to the player (CR 811.5).
    Neighbors,
    /// Every teammate (CR 808.5 and 810.5).
    All,
}
