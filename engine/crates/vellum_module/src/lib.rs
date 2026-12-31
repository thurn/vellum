//! Static mode descriptions for the app to select before starting a game.
//! Only the selected mode goes to the session. The engine receives the resulting position.

mod setup;

pub use setup::{
    Assign, AssignedDeck, Assignment, BuiltList, BuiltSupplement, Play, Prepare, SeatChoice, Setup,
    SetupInput,
};
pub use vellum_card::{
    Ability, AttractionCard, BasicLandTypes, CardDef, Colors, DeckCondition, DeckRule, Face,
    Keywords, ManaColor, ManaCost, Seat, Subtype, Subtypes, Supertypes, TurnStep, Types, Zone,
    card,
};
pub use vellum_card_store::facts::deck_colors::{
    ColorRequirements, DeckColorRules, chooses_color, colors_to_mark, deck_identity, marked_colors,
    recorded_deck_color_choices, type_line, types,
};
pub use vellum_card_store::facts::is_legendary_type_line;
pub use vellum_card_store::{Color, ColorSet, Face as CardFace, Record as CardRecord};
pub use vellum_kernel::decision::Choice;
pub use vellum_kernel::format::{
    AttractionPrint, DeckRole, DeckRoles, FirstDraw, Format, FormatRules, Losses, Mulligan,
    SeatRange, SheetId, SimultaneousDraws, StartingLife, StartingPlayer, Supplement, TeamHands,
    TeamRules, Teams, ZoneRule,
};
pub use vellum_kernel::rng::SplitMix64;
pub use vellum_messages::{Arg, ModuleMessage, Msg};

/// Information available to the computer seat answering a module question.
/// Hand names are sorted so the order of internal card slots stays private.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetupQuestion<'a> {
    pub seat: Seat,
    pub hand: Vec<&'static str>,
    pub library_size: usize,
    pub prompt: &'a Msg,
    pub candidates: &'a [Msg],
}

/// Return a candidate index. A missing or invalid answer selects the first candidate.
pub type SetupPolicy = fn(&SetupQuestion<'_>) -> Choice;

/// A module's directory name or one of its mode ids, which requests and saves look modes up by.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ModuleId<'a>(&'a str);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdError {
    Invalid,
    Reserved,
}

impl<'a> ModuleId<'a> {
    /// Start with a lowercase ASCII letter. Use lowercase letters, digits and single
    /// hyphens between words, so replacing hyphens with underscores is unambiguous.
    pub const fn parse(name: &'a str) -> Result<Self, IdError> {
        match name.as_bytes() {
            b"constructed" | b"registry" => Err(IdError::Reserved),
            _ if valid_key(name) => Ok(Self(name)),
            _ => Err(IdError::Invalid),
        }
    }

    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

const fn valid_key(name: &str) -> bool {
    let bytes = name.as_bytes();
    let [b'a'..=b'z', ..] = bytes else {
        return false;
    };
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'a'..=b'z' | b'0'..=b'9' => (),
            b'-' if i + 1 < bytes.len() && bytes[i + 1] != b'-' => (),
            _ => return false,
        }
        i += 1;
    }
    true
}

/// One part of a deck, such as its library or the cards designated as commanders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeckList<'a> {
    pub role: DeckRole,
    pub cards: &'a [(u8, &'a str)],
}

/// A deck offered by a mode. Its key is local to the mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Deck {
    pub key: &'static str,
    /// The deck's own name, such as "Adeline".
    pub title: &'static str,
    pub lists: &'static [DeckList<'static>],
}

/// The session supplies snapshots with each face's name, type line, power, toughness
/// and Oracle text, and the card's color identity. Unknown names return `None`.
pub trait CardFacts {
    fn card(&self, name: &str) -> Option<CardRecord>;
}

/// Report every violation together. An empty list means the deck is legal.
pub type Validate = fn(&[DeckList<'_>], &dyn CardFacts) -> Vec<Msg>;

/// The deck order is the menu order. Only the keys identify a selection.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    /// The module's id for its first mode, and that id, a hyphen and a suffix for each
    /// further one, which `module.toml` lists in `modes`.
    pub id: ModuleId<'static>,
    /// The module's generated Fluent constructor for the mode's name.
    pub title: fn() -> Msg,
    pub format: Format,
    pub decks: &'static [Deck],
    pub validate: Option<Validate>,
    pub assign: Option<Assign>,
    pub prepare: Option<Prepare>,
    pub policy: Option<SetupPolicy>,
    /// Whether players build their decks from cards they opened, so that `assign` returns
    /// [`AssignedDeck::Limited`]. That sets how many Attractions and sticker sheets they bring
    /// ([`BuiltSupplement::check`]).
    pub limited: bool,
}

impl Mode {
    /// Declare a mode in a static initializer. An invalid id fails constant evaluation.
    /// For a name read from a file or request use [`ModuleId::parse`].
    pub const fn new(
        id: &'static str,
        title: fn() -> Msg,
        format: Format,
        decks: &'static [Deck],
    ) -> Self {
        let Ok(id) = ModuleId::parse(id) else {
            panic!("invalid or reserved module id");
        };
        Self {
            id,
            title,
            format,
            decks,
            validate: None,
            assign: None,
            prepare: None,
            policy: None,
            limited: false,
        }
    }

    pub fn deck(&self, key: &str) -> Option<&'static Deck> {
        self.decks.iter().find(|deck| deck.key == key)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogError {
    DuplicateMode(ModuleId<'static>),
    InvalidDeckKey(ModuleId<'static>, &'static str),
    DuplicateDeck(ModuleId<'static>, &'static str),
}

/// The app checks registrations once. Looking up a mode never runs a module callback.
#[derive(Debug)]
pub struct Modes(&'static [Mode]);

impl Modes {
    pub fn new(modes: &'static [Mode]) -> Result<Self, CatalogError> {
        for (i, mode) in modes.iter().enumerate() {
            let id = mode.id;
            if modes[..i].iter().any(|other| other.id == id) {
                return Err(CatalogError::DuplicateMode(id));
            }
            for (j, deck) in mode.decks.iter().enumerate() {
                let key = deck.key;
                if !valid_key(key) {
                    return Err(CatalogError::InvalidDeckKey(id, key));
                }
                if mode.decks[..j].iter().any(|other| other.key == key) {
                    return Err(CatalogError::DuplicateDeck(id, key));
                }
            }
        }
        Ok(Self(modes))
    }

    pub fn get(&self, id: &str) -> Option<&'static Mode> {
        self.0.iter().find(|mode| mode.id.as_str() == id)
    }
}
