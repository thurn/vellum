//! Inputs and effects for the two stages of starting a game.

use crate::{
    AttractionCard, AttractionPrint, CardFacts, Choice, Deck, DeckRole, Msg, Seat, SheetId,
    Supplement, Zone,
};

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

/// What a player brings beside their deck, with every identifier checked against the catalogs: what
/// a table takes ([`BuiltSupplement::as_supplement`]).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BuiltSupplement {
    pub attractions: Vec<AttractionPrint>,
    pub sheets: Vec<SheetId>,
}

impl BuiltSupplement {
    /// Reads the lists of `lists` whose roles are [`DeckRole::Attractions`] and
    /// [`DeckRole::StickerSheets`], and skips every other. Each entry names a printing by its set
    /// and collector number, `unf:218a` or `sunf:12`: the name of an Attraction does not say which
    /// of its numbers are lit up (see CR 718.1). `catalog` has every printing of an Attraction, each
    /// at its number.
    ///
    /// Whether the lists are large enough and free of repeats depends on how the deck was built
    /// (see CR 718.2a and CR 718.2b), so that is the caller's to check.
    ///
    /// # Errors
    ///
    /// If an entry names no printing, or asks for no copies of one.
    pub fn read(lists: &[BuiltList], catalog: &[AttractionCard]) -> Result<Self, Msg> {
        let mut read = Self::default();
        for list in lists {
            for (copies, name) in &list.cards {
                let refused = || Msg::error_cause(format!("no supplement is {copies} of {name}"));
                let copies = usize::from(*copies);
                match list.role {
                    DeckRole::Attractions => {
                        let print = printing(name, catalog).filter(|_| copies > 0);
                        let print = print.ok_or_else(refused)?;
                        read.attractions.extend(std::iter::repeat_n(print, copies));
                    }
                    DeckRole::StickerSheets => {
                        let number = name.strip_prefix("sunf:").and_then(|n| n.parse().ok());
                        let sheet = number.and_then(SheetId::try_new).filter(|_| copies > 0);
                        let sheet = sheet.ok_or_else(refused)?;
                        read.sheets.extend(std::iter::repeat_n(sheet, copies));
                    }
                    DeckRole::Library
                    | DeckRole::Sideboard
                    | DeckRole::SharedLibrary
                    | DeckRole::Commander
                    | DeckRole::Companion => {}
                }
            }
        }
        Ok(read)
    }

    pub fn as_supplement(&self) -> Supplement<'_> {
        Supplement {
            attractions: &self.attractions,
            sheets: &self.sheets,
        }
    }
}

/// The printing that `name`, a set code and a collector number, names in `catalog`.
fn printing(name: &str, catalog: &[AttractionCard]) -> Option<AttractionPrint> {
    let (set, number) = name.split_once(':')?;
    let at = (catalog.iter()).position(|card| card.set == set && card.number == number)?;
    u16::try_from(at).ok().map(AttractionPrint)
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
