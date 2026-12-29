//! Inputs and effects for the two stages of starting a game.

use crate::{CardFacts, Choice, Deck, DeckRole, Msg, Seat, Zone};

/// A room and a solo game may deal the same requested decks in different orders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Play {
    Solo,
    Room,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SeatChoice<'a> {
    pub seat: Seat,
    pub human: bool,
    /// The requested deck key, if the player picked one.
    pub deck: Option<&'a str>,
}

/// The session presents the seats in table order. Use the seed with [`crate::SplitMix64`]
/// for any random assignment so the same request always gets the same decks.
#[derive(Clone, Copy, Debug)]
pub struct SetupInput<'a> {
    pub seed: u64,
    pub play: Play,
    pub options: &'a [(&'a str, &'a str)],
    pub seats: &'a [SeatChoice<'a>],
    pub decks: &'static [Deck],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuiltList {
    pub role: DeckRole,
    pub cards: Vec<(u8, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssignedDeck {
    Offered(String),
    Built(Vec<BuiltList>),
}

/// A shared library is assigned once. The session checks the seats, keys, roles,
/// card names and layout capacity before committing a start.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Assignment {
    pub seat: Seat,
    pub deck: AssignedDeck,
}

/// Replace picks or construct new lists before the session builds a position.
pub type Assign = fn(SetupInput<'_>, &dyn CardFacts) -> Result<Vec<Assignment>, Msg>;

/// Position operations supplied by the session for either storage layout.
/// The session records answers and random results for replay.
pub trait Setup {
    /// Move the first matching card from the top of the owner's library without an event.
    fn place(&mut self, owner: Seat, card: &str, zone: Zone) -> Result<(), Msg>;

    /// Have the first matching library card enter the battlefield through the rules.
    fn enter(&mut self, owner: Seat, card: &str) -> Result<(), Msg>;

    fn shuffle_library(&mut self, owner: Seat) -> Result<(), Msg>;

    /// Return a checked choice from the given candidates.
    fn choose(&mut self, seat: Seat, prompt: Msg, candidates: &[Msg]) -> Result<Choice, Msg>;
}

/// A function pointer cannot capture the session. The mutable borrow is fresh for
/// each call and neither the return value nor an error can carry it out of setup.
///
/// A function that requires permanent access cannot serve as a callback.
///
/// ```compile_fail
/// use vellum_module::{Msg, Prepare, Setup, SetupInput};
///
/// fn retain(_: SetupInput<'_>, _: &'static mut dyn Setup) -> Result<(), Msg> {
///     Ok(())
/// }
/// const CALLBACK: Prepare = retain;
/// ```
pub type Prepare = fn(SetupInput<'_>, &mut dyn Setup) -> Result<(), Msg>;
