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
    /// The most cards or sheets one list may have. The rules set no limit, but a card's position
    /// in an Attraction deck is a `u8`.
    const MOST: usize = u8::MAX as usize;

    /// Reads the lists of `lists` whose roles are [`DeckRole::Attractions`] and
    /// [`DeckRole::StickerSheets`], and skips every other. Each entry names a printing by its set
    /// and collector number, `unf:218a` or `sunf:12`: the name of an Attraction does not say which
    /// of its numbers are lit up (see CR 718.1). `catalog` has every printing of an Attraction, each
    /// at its number.
    ///
    /// Whether the lists are large enough and free of repeats depends on how the deck was built
    /// (see CR 718.2a and CR 718.2b), which [`BuiltSupplement::check`] decides.
    ///
    /// # Errors
    ///
    /// If an entry names no printing, or asks for no copies of one.
    pub fn read(lists: &[BuiltList], catalog: &[AttractionCard]) -> Result<Self, Msg> {
        let mut read = Self::default();
        for list in lists {
            if !matches!(list.role, DeckRole::Attractions | DeckRole::StickerSheets) {
                continue;
            }
            // A guest sends these lists, so their size is checked before any copy is made.
            let total: usize = list.cards.iter().map(|&(n, _)| usize::from(n)).sum();
            if total > Self::MOST {
                return Err(Msg::error_deck_supplement_large(Self::MOST.to_string()));
            }
            for (copies, name) in &list.cards {
                let copies = usize::from(*copies);
                if copies == 0 {
                    return Err(Msg::error_deck_supplement_empty(name.as_str()));
                }
                match list.role {
                    DeckRole::Attractions => {
                        let print = printing(name, catalog)
                            .ok_or_else(|| Msg::error_deck_attraction_unknown(name.as_str()))?;
                        read.attractions.extend(std::iter::repeat_n(print, copies));
                    }
                    DeckRole::StickerSheets => {
                        let number = name.strip_prefix("sunf:").and_then(|n| n.parse().ok());
                        let sheet = number
                            .and_then(SheetId::try_new)
                            .ok_or_else(|| Msg::error_deck_sheet_unknown(name.as_str()))?;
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

    /// Whether a player may bring this. `catalog` is the one it was read from, and `pool` is what
    /// a limited player opened, or `None` for a constructed deck. Each half is optional, and what
    /// one has says nothing about the other.
    ///
    /// A constructed Attraction deck has at least ten cards with different English names, so two
    /// printings of one Attraction repeat it (see CR 718.2a), and constructed play takes at least
    /// ten different sticker sheets (see CR 123.2a). A limited Attraction deck has at least three
    /// cards of the pool, which may repeat (see CR 718.2b), and a limited player takes up to three
    /// sheets of the pool (see CR 123.2b).
    ///
    /// # Errors
    ///
    /// The first rule that this breaks.
    pub fn check(&self, catalog: &[AttractionCard], pool: Option<&Self>) -> Result<(), Msg> {
        let least = if pool.is_some() { 3 } else { 10 };
        let count = self.attractions.len();
        if (1..least).contains(&count) {
            return Err(Msg::error_deck_attraction_count(
                count.to_string(),
                least.to_string(),
            ));
        }
        let name = |print: AttractionPrint| {
            (catalog.get(usize::from(print.0))).map_or("", |card| card.name)
        };
        let sheets = self.sheets.len();
        if let Some(pool) = pool {
            if let Some(print) = beyond(&self.attractions, &pool.attractions) {
                return Err(Msg::error_deck_attraction_unopened(name(print)));
            }
            if sheets > 3 {
                return Err(Msg::error_deck_sheet_limit(sheets.to_string(), "3"));
            }
            return match beyond(&self.sheets, &pool.sheets) {
                Some(sheet) => Err(Msg::error_deck_sheet_unopened(sheet.number().to_string())),
                None => Ok(()),
            };
        }
        let names: Vec<_> = self.attractions.iter().map(|&print| name(print)).collect();
        if let Some(name) = repeated(&names) {
            return Err(Msg::error_deck_attraction_repeated(name));
        }
        if (1..10).contains(&sheets) {
            return Err(Msg::error_deck_sheet_count(sheets.to_string(), "10"));
        }
        match repeated(&self.sheets) {
            Some(sheet) => Err(Msg::error_deck_sheet_repeated(sheet.number().to_string())),
            None => Ok(()),
        }
    }

    pub fn as_supplement(&self) -> Supplement<'_> {
        Supplement {
            attractions: &self.attractions,
            sheets: &self.sheets,
        }
    }
}

/// The first of `items` that an earlier one equals.
fn repeated<T: Copy + PartialEq>(items: &[T]) -> Option<T> {
    (items.iter().enumerate())
        .find(|&(at, item)| items[..at].contains(item))
        .map(|(_, &item)| item)
}

/// The first of `picks` that `pool` has fewer copies of.
fn beyond<T: Copy + PartialEq>(picks: &[T], pool: &[T]) -> Option<T> {
    let copies = |of: &[T], item: T| of.iter().filter(|&&other| other == item).count();
    (picks.iter().copied()).find(|&pick| copies(picks, pick) > copies(pool, pick))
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
    /// A deck built from opened cards. Its lists may add an Attraction deck and sticker sheets,
    /// chosen from those `opened`, whose roles are [`DeckRole::Attractions`] and
    /// [`DeckRole::StickerSheets`].
    Limited {
        lists: Vec<BuiltList>,
        opened: Vec<BuiltList>,
    },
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
