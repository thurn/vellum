//! A value a permanent chose as it entered: a color, a creature type, a planeswalker type, a card
//! name, a player, a basic land type or a card type ([`vellum_card::Replacement::choose_as_enters`]).
//!
//! See [CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a): "If a replacement effect
//! that modifies how a permanent enters the battlefield requires a choice, that choice is made
//! before the permanent enters the battlefield." The permanent remembers it
//! ([`crate::Memo::Chosen`]) until it leaves the battlefield, and its abilities read it
//! ([`State::chosen`]).
//!
//! Each kind of value but a player is a catalog, numbered so that a prompt's candidate is a
//! number ([`ChosenValue::candidates`]): a color by its place in [`Colors::EACH`], a creature
//! type or planeswalker type by the game's number for it, a card name by its number in the game table, a basic land
//! type by its place in [`BASIC_LAND_TYPES`] and a card type by its place in [`CARD_TYPES`]. A
//! player is offered as a player ([`ChosenValue::players`]) and numbered by its seat. A creature type
//! or a name no card of the game has would have the same consequences as every other such
//! one, since nothing in the game reads it, so one candidate, [`ANOTHER`], stands for them all.
//!
//! Implements: none. Encodes the values a player can choose as a permanent enters.

use vellum_card::{ChosenKind, Colors, TextWord, Types};

use crate::PlayerSet;
use crate::ids::{CardId, Seat};
use crate::layout::{Layout, Small};
use crate::relayout::card;
use crate::state::State;
use crate::subtypes::CREATURE_TYPES;
use crate::table::GameTable;

/// The number of the candidate that stands for every creature type, planeswalker type or card name
/// the game has no card of. No subtype number is this high, and the names from this place in the
/// catalog on are numbered one higher ([`ChosenValue::number`]), so no name has it.
pub const ANOTHER: u8 = u8::MAX;

/// The number that stands for no creature type chosen, as for a permanent that became a copy of
/// Cavern of Souls and so chose nothing as it entered. It is no candidate, so
/// [`ChosenValue::of_number`] reads no creature type from it and nothing is of that type, not
/// even a changeling (see [CR 607.2d]): "The second ability refers only to a choice made as a
/// result of the first ability."
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
pub const NONE_CHOSEN: u8 = ANOTHER - 1;

/// The basic land types in the order a choice of one offers them, the order of the mana each
/// one's intrinsic ability makes ([`vellum_card::BasicLandTypes`]), by name (see
/// [CR 205.3i]): "Of that list, Forest, Island, Mountain, Plains, and Swamp are the basic land
/// types."
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
pub const BASIC_LAND_TYPES: [&str; BASIC_LAND_TYPE_COUNT as usize] =
    ["Plains", "Island", "Swamp", "Mountain", "Forest"];

/// How many basic land types a choice of one offers.
const BASIC_LAND_TYPE_COUNT: u8 = 5;

/// How many nonbasic land types the pinned land-type catalog has (see [CR 205.3i]).
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
pub const NONBASIC_LAND_TYPE_COUNT: u8 = {
    let mut count = 0u8;
    let mut i = 0;
    while i < vellum_card::Subtype::ALL.len() {
        if crate::subtypes::is_nonbasic_land_type(vellum_card::Subtype::ALL[i]) {
            count += 1;
        }
        i += 1;
    }
    count
};

/// How many land types there are, basic and nonbasic.
const LAND_TYPE_COUNT: u8 = BASIC_LAND_TYPE_COUNT + NONBASIC_LAND_TYPE_COUNT;

/// The `n`th land type (see [CR 205.3i]: "Of that list, Forest, Island, Mountain, Plains, and
/// Swamp are the basic land types."): the five basic ones, then the nonbasic ones.
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
pub fn land_type(n: u8) -> Option<vellum_card::Subtype> {
    match vellum_card::BasicLandTypes::SUBTYPES.get(usize::from(n)) {
        Some(&(_, subtype)) => Some(subtype),
        None => nonbasic_land_type(n - BASIC_LAND_TYPE_COUNT),
    }
}

// The landwalk abilities a card grants are listed in the order of the types chosen among.
const _: () = {
    let types = vellum_card::phrases::NONBASIC_LANDWALK_TYPES;
    assert!(types.len() == NONBASIC_LAND_TYPE_COUNT as usize);
    let mut n = 0;
    while n < NONBASIC_LAND_TYPE_COUNT {
        assert!(matches!(nonbasic_land_type(n), Some(t) if t as u16 == types[n as usize] as u16));
        n += 1;
    }
};

/// The `n`th nonbasic land type in the pinned land-type catalog (see [CR 205.3i]), including
/// compound subtype names such as `Power-Plant` and `Urza's`.
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
pub const fn nonbasic_land_type(n: u8) -> Option<vellum_card::Subtype> {
    let mut seen = 0u8;
    let mut i = 0;
    while i < vellum_card::Subtype::ALL.len() {
        let subtype = vellum_card::Subtype::ALL[i];
        if crate::subtypes::is_nonbasic_land_type(subtype) {
            if seen == n {
                return Some(subtype);
            }
            seen += 1;
        }
        i += 1;
    }
    None
}

/// How many card types a choice of one offers.
const CARD_TYPE_COUNT: u8 = 9;

/// The two parities, in the order they are offered and numbered.
pub const PARITIES: [&str; PARITY_COUNT as usize] = ["Odd", "Even"];

const PARITY_COUNT: u8 = 2;

/// The two directions around the table, in the order they are offered and numbered.
pub const DIRECTIONS: [&str; DIRECTION_COUNT as usize] = ["Left", "Right"];

const DIRECTION_COUNT: u8 = 2;

/// The number of colorless among the values of [`ChosenKind::ColorOrColorless`], after those of
/// the five colors.
const COLORLESS: u8 = 5;

/// The number of artifacts among the values of [`ChosenKind::ArtifactOrColor`], after those of
/// the five colors.
const ARTIFACTS: u8 = 5;

/// Added to a set's bits to number a [`ChosenValue::Color`] of more than one color, which is no
/// candidate of a question ([`ChosenKind::TwoColors`] asks one color at a time).
const SEVERAL: u8 = 64;

/// The card types a choice of one offers, in the rules' order (see [CR 205.2a]): "The card
/// types are artifact, battle, conspiracy, creature, dungeon, enchantment, instant, kindred,
/// land, phenomenon, plane, planeswalker, scheme, sorcery, and vanguard." Only the nine a game
/// can contain are offered, as Fertile Imagination's reminder lists them.
///
/// [CR 205.2a]: https://yawgatog.com/resources/magic-rules/#R2052a
pub const CARD_TYPES: [(Types, &str); CARD_TYPE_COUNT as usize] = [
    (Types::ARTIFACT, "Artifact"),
    (Types::BATTLE, "Battle"),
    (Types::CREATURE, "Creature"),
    (Types::ENCHANTMENT, "Enchantment"),
    (Types::INSTANT, "Instant"),
    (Types::KINDRED, "Kindred"),
    (Types::LAND, "Land"),
    (Types::PLANESWALKER, "Planeswalker"),
    (Types::SORCERY, "Sorcery"),
];

/// A value a permanent chose as it entered.
///
/// Append new variants at the end: a state hashes one by its position in this enum, so inserting
/// one changes the canonical hash of existing games.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChosenValue<L: Layout = Small> {
    /// One color, one bit of the set, or colorless, the empty set, where the choice offers it
    /// ([`ChosenKind::ColorOrColorless`]).
    Color(Colors),
    /// A creature type, by the game's number for it, or `None` for a type no card of the game
    /// names.
    CreatureType(Option<u8>),
    /// A planeswalker type, by the game's number for it, or `None` for a type no card of the game
    /// names.
    PlaneswalkerType(Option<u8>),
    /// A card name, numbered by the game table, or `None` for a name no card of the game has.
    /// Front faces keep their card's index. Second faces or halves have their own numbers
    /// after the card indices.
    Name(Option<L::Card>),
    /// A color word or a basic land type a text-changing effect names
    /// ([`vellum_card::TextWord`]), by its number, which a byte holds where the word would
    /// take more room in a memo.
    Word(u8),
    /// A player, as Stuffy Doll chooses one, or an opponent, as Nyxathid does.
    Player(Seat),
    /// A basic land type, by its place in [`BASIC_LAND_TYPES`].
    BasicLandType(u8),
    /// A card type, by its place in [`CARD_TYPES`].
    CardType(u8),
    /// Odd (0) or even (1).
    Parity(u8),
    /// An anchor word, by the game's number for it ([`GameTable::anchor`]). The number names the
    /// face whose word it is as well, so a permanent that becomes a copy of another card with
    /// anchor words has neither of that card's abilities (see [CR 607.2m]).
    ///
    /// [CR 607.2m]: https://yawgatog.com/resources/magic-rules/#R6072m
    Anchor(u8),
    /// A number chosen in a range (see [CR 608.2d], see [CR 614.12a]).
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    Number(u8),
    /// Artifacts, chosen instead of a color where the choice offers them
    /// ([`ChosenKind::ArtifactOrColor`]).
    Artifacts,
    /// A color, one bit of the set, and a creature type, by the game's number for it or
    /// [`ANOTHER`] ([`ChosenKind::ColorAndCreatureType`]). Its number ([`ChosenValue::number`]) is
    /// the creature type's alone.
    ColorAndCreatureType { color: Colors, creature_type: u8 },
    /// A nonbasic land type, by its place in [`nonbasic_land_type`].
    NonbasicLandType(u8),
    /// Two different players, as Sower of Discord chooses them ([`ChosenKind::TwoPlayers`]). Its
    /// number ([`ChosenValue::number`]) has a bit for each seat.
    TwoPlayers(PlayerSet),
    /// A word that the entering face lists, by the game's number for it ([`GameTable::anchor`]), and
    /// the players who chose it ([`ChosenKind::WordOfEach`]). A permanent has one for each word that
    /// somebody chose. Its number ([`ChosenValue::number`]) is the word's alone.
    WordOf { word: u8, players: PlayerSet },
    /// The keywords a permanent chose ([`ChosenKind::Keywords`]), each by its bit among
    /// [`vellum_card::Keywords`]. One that chose a single keyword holds it twice.
    Keywords { first: u8, second: u8 },
    /// A land type, basic or nonbasic, by its place in [`land_type`].
    LandType(u8),
    /// Left (0) or right (1).
    Direction(u8),
    /// The second basic land type chosen ([`ChosenKind::SecondBasicLandType`]), by its place in
    /// [`BASIC_LAND_TYPES`].
    SecondBasicLandType(u8),
}

/// Filler for a fixed-capacity list's unused places, never a value of its own.
impl<L: Layout> Default for ChosenValue<L> {
    fn default() -> Self {
        ChosenValue::Name(None)
    }
}

/// The numbers of the values of `kind` a player may choose in the game of `t`, in the
/// order a prompt lists them: the five colors; the creature types the game numbers, then
/// [`ANOTHER`], and the planeswalker types likewise; the names of the game's cards in game order, then [`ANOTHER`]; the ten
/// words of [`TextWord`]; the five basic land types; the nine card types; the anchor words of
/// every card of the game. A player is no
/// catalog, and offers none here ([`ChosenValue::players`]). It reads nothing of a state, so it is
/// no function of the layout, and is compiled once for both.
pub fn numbers(t: &GameTable, kind: ChosenKind) -> impl Iterator<Item = u16> + '_ {
    // One chain of the four catalogs, all but one empty: a boxed iterator would allocate
    // at every question, on the hot path.
    let colors = match kind {
        ChosenKind::Color | ChosenKind::TwoColors => Some(0..COLORLESS),
        ChosenKind::ColorOrColorless => Some(0..COLORLESS + 1),
        ChosenKind::ArtifactOrColor => Some(0..ARTIFACTS + 1),
        ChosenKind::CreatureType
        | ChosenKind::ColorAndCreatureType
        | ChosenKind::PlaneswalkerType
        | ChosenKind::CardName
        | ChosenKind::Word
        | ChosenKind::Player
        | ChosenKind::Opponent
        | ChosenKind::TwoPlayers
        | ChosenKind::BasicLandType
        | ChosenKind::NonbasicLandType
        | ChosenKind::CardType
        | ChosenKind::Direction
        | ChosenKind::Parity
        | ChosenKind::Anchor
        | ChosenKind::WordOfEach
        | ChosenKind::Keywords
        | ChosenKind::LandType
        | ChosenKind::SecondBasicLandType
        | ChosenKind::Number { .. } => None,
    };
    let words = match kind {
        ChosenKind::Word => Some(0..TextWord::COUNT),
        ChosenKind::BasicLandType | ChosenKind::SecondBasicLandType => {
            Some(0..BASIC_LAND_TYPE_COUNT)
        }
        ChosenKind::NonbasicLandType => Some(0..NONBASIC_LAND_TYPE_COUNT),
        ChosenKind::LandType => Some(0..LAND_TYPE_COUNT),
        ChosenKind::CardType => Some(0..CARD_TYPE_COUNT),
        ChosenKind::Parity => Some(0..PARITY_COUNT),
        ChosenKind::Direction => Some(0..DIRECTION_COUNT),
        ChosenKind::Anchor => Some(0..t.anchor_count()),
        ChosenKind::Color
        | ChosenKind::TwoColors
        | ChosenKind::ColorOrColorless
        | ChosenKind::ArtifactOrColor
        | ChosenKind::ColorAndCreatureType
        | ChosenKind::CreatureType
        | ChosenKind::PlaneswalkerType
        | ChosenKind::CardName
        | ChosenKind::Player
        | ChosenKind::Opponent
        | ChosenKind::TwoPlayers
        | ChosenKind::WordOfEach
        | ChosenKind::Keywords
        | ChosenKind::Number { .. } => None,
    };
    let range = if let ChosenKind::Number { min, max } = kind {
        Some(min..=max)
    } else {
        None
    };
    let types = if kind == ChosenKind::CreatureType {
        Some(CREATURE_TYPES)
    } else if kind == ChosenKind::PlaneswalkerType {
        Some(Types::PLANESWALKER)
    } else {
        None
    };
    let subtypes = types.map(|types| t.subtypes().numbered(types).map(|(n, _)| n));
    let names =
        (kind == ChosenKind::CardName).then(|| t.names().iter().map(|&place| name_number(place)));
    let another = matches!(
        kind,
        ChosenKind::CreatureType | ChosenKind::PlaneswalkerType | ChosenKind::CardName
    )
    .then_some(u16::from(ANOTHER));
    (colors.into_iter().flatten())
        .chain(words.into_iter().flatten())
        .chain(range.into_iter().flatten())
        .chain(subtypes.into_iter().flatten())
        .map(u16::from)
        .chain(names.into_iter().flatten())
        .chain(another)
}

/// The candidate number of the card name at `place` in the game's catalog
/// ([`GameTable::names`]): the place itself below [`ANOTHER`], and one more from there on, so that
/// [`ANOTHER`] is the number of no name.
fn name_number(place: usize) -> u16 {
    let number = place + usize::from(place >= usize::from(ANOTHER));
    u16::try_from(number).expect("a game has no more names than the widest layout numbers")
}

/// The place in the game's catalog of the card name with candidate number `n` ([`name_number`]),
/// or `None` for [`ANOTHER`].
pub fn name_place(n: u16) -> Option<usize> {
    let another = u16::from(ANOTHER);
    (n != another).then(|| usize::from(n) - usize::from(n > another))
}

/// Whether the layers can compare a permanent with the value of `kind` that the permanent with a
/// static ability chose. The value is that one's memo, made before it entered (see CR 614.12a). The
/// color, types and subtypes compared with it are the layers', the name is settled in layers 1
/// and 3, and the mana value in layer 1.
pub(crate) const fn layers_read(kind: ChosenKind) -> bool {
    matches!(
        kind,
        ChosenKind::Color
            | ChosenKind::CreatureType
            | ChosenKind::PlaneswalkerType
            | ChosenKind::BasicLandType
            | ChosenKind::LandType
            | ChosenKind::CardType
            | ChosenKind::CardName
            | ChosenKind::Direction
            | ChosenKind::Parity
    )
}

impl<L: Layout> ChosenValue<L> {
    /// Whether it is the parity of `mana_value`, as "each creature with mana value of the chosen
    /// quality" asks: zero is even. No other kind of value is.
    #[inline]
    pub fn is_parity_of(self, mana_value: u64) -> bool {
        matches!(self, ChosenValue::Parity(parity) if mana_value.is_multiple_of(2) == (parity == 1))
    }

    /// The kind of value it is.
    #[inline]
    pub fn kind(self) -> ChosenKind {
        match self {
            ChosenValue::Color(_) => ChosenKind::Color,
            ChosenValue::Artifacts => ChosenKind::ArtifactOrColor,
            ChosenValue::ColorAndCreatureType { .. } => ChosenKind::ColorAndCreatureType,
            ChosenValue::CreatureType(_) => ChosenKind::CreatureType,
            ChosenValue::PlaneswalkerType(_) => ChosenKind::PlaneswalkerType,
            ChosenValue::Name(_) => ChosenKind::CardName,
            ChosenValue::Word(_) => ChosenKind::Word,
            ChosenValue::Player(_) => ChosenKind::Player,
            ChosenValue::TwoPlayers(_) => ChosenKind::TwoPlayers,
            ChosenValue::BasicLandType(_) => ChosenKind::BasicLandType,
            ChosenValue::NonbasicLandType(_) => ChosenKind::NonbasicLandType,
            ChosenValue::LandType(_) => ChosenKind::LandType,
            ChosenValue::SecondBasicLandType(_) => ChosenKind::SecondBasicLandType,
            ChosenValue::CardType(_) => ChosenKind::CardType,
            ChosenValue::Parity(_) => ChosenKind::Parity,
            ChosenValue::Direction(_) => ChosenKind::Direction,
            ChosenValue::Anchor(_) => ChosenKind::Anchor,
            ChosenValue::WordOf { .. } => ChosenKind::WordOfEach,
            ChosenValue::Number(_) => ChosenKind::ANY_NUMBER,
            ChosenValue::Keywords { .. } => ChosenKind::Keywords,
        }
    }

    /// The numbers of the values of `kind` a player may choose in the game of `t` ([`numbers`]).
    pub fn candidates(t: &GameTable, kind: ChosenKind) -> impl Iterator<Item = u16> + '_ {
        numbers(t, kind)
    }

    /// The players `chooser` may choose for `kind` in the game of `s`, in turn order from the
    /// chooser: every player in the game for a player, the chooser's opponents for an
    /// opponent (see [CR 102.2]): "In a two-player game, a player's opponent is the other
    /// player." No player for a kind that is no player.
    ///
    /// [CR 102.2]: https://yawgatog.com/resources/magic-rules/#R1022
    pub fn players(
        s: &State<L>,
        chooser: Seat,
        kind: ChosenKind,
    ) -> impl Iterator<Item = Seat> + Clone + use<L> {
        let players = match kind {
            ChosenKind::Player | ChosenKind::TwoPlayers => s.players(),
            ChosenKind::Opponent => s.opponents_of(chooser),
            ChosenKind::Color
            | ChosenKind::TwoColors
            | ChosenKind::ColorOrColorless
            | ChosenKind::ArtifactOrColor
            | ChosenKind::ColorAndCreatureType
            | ChosenKind::CreatureType
            | ChosenKind::PlaneswalkerType
            | ChosenKind::CardName
            | ChosenKind::Word
            | ChosenKind::BasicLandType
            | ChosenKind::NonbasicLandType
            | ChosenKind::LandType
            | ChosenKind::SecondBasicLandType
            | ChosenKind::CardType
            | ChosenKind::Direction
            | ChosenKind::Parity
            | ChosenKind::Anchor
            | ChosenKind::WordOfEach
            | ChosenKind::Keywords
            | ChosenKind::Number { .. } => PlayerSet::NOBODY,
        };
        s.players_in_turn_order_from(chooser, players)
    }

    /// The value of `kind` that candidate number `n` stands for, if any
    /// ([`ChosenValue::candidates`]), or for a player the player in seat `n`.
    pub fn of_number(kind: ChosenKind, n: u16) -> Option<ChosenValue<L>> {
        // Only card names have more numbers than a byte holds.
        if kind == ChosenKind::CardName {
            return Some(ChosenValue::Name(match name_place(n) {
                Some(place) => Some(L::Card::try_from_index(place)?),
                None => None,
            }));
        }
        let n = u8::try_from(n).ok()?;
        let named = (n != ANOTHER).then_some(n);
        Some(match kind {
            ChosenKind::ColorOrColorless if n == COLORLESS => ChosenValue::Color(Colors::NONE),
            ChosenKind::ArtifactOrColor if n == ARTIFACTS => ChosenValue::Artifacts,
            ChosenKind::Color | ChosenKind::ColorOrColorless | ChosenKind::ArtifactOrColor
                if n >= SEVERAL =>
            {
                ChosenValue::Color(Colors(n - SEVERAL))
            }
            ChosenKind::Color
            | ChosenKind::ColorOrColorless
            | ChosenKind::ArtifactOrColor
            | ChosenKind::TwoColors => ChosenValue::Color(*Colors::EACH.get(usize::from(n))?),
            // Two questions, of a color and of a creature type, have its candidates. And the number
            // of a word says nothing of who chose it.
            ChosenKind::ColorAndCreatureType | ChosenKind::WordOfEach | ChosenKind::Keywords => {
                return None;
            }
            ChosenKind::Word => {
                TextWord::of_number(n)?;
                ChosenValue::Word(n)
            }
            ChosenKind::CreatureType => {
                (n != NONE_CHOSEN).then_some(ChosenValue::CreatureType(named))?
            }
            ChosenKind::PlaneswalkerType => {
                (n != NONE_CHOSEN).then_some(ChosenValue::PlaneswalkerType(named))?
            }
            ChosenKind::Player | ChosenKind::Opponent => ChosenValue::Player(Seat::try_new(n)?),
            ChosenKind::TwoPlayers => {
                let seats = (0..8_u8).filter(|&seat| n & (1 << seat) != 0);
                let mut players = PlayerSet::NOBODY;
                for seat in seats {
                    players.insert(Seat::try_new(seat)?);
                }
                (players.count() == 2).then_some(ChosenValue::TwoPlayers(players))?
            }
            ChosenKind::BasicLandType => {
                BASIC_LAND_TYPES.get(usize::from(n))?;
                ChosenValue::BasicLandType(n)
            }
            ChosenKind::SecondBasicLandType => {
                BASIC_LAND_TYPES.get(usize::from(n))?;
                ChosenValue::SecondBasicLandType(n)
            }
            ChosenKind::NonbasicLandType => {
                nonbasic_land_type(n)?;
                ChosenValue::NonbasicLandType(n)
            }
            ChosenKind::LandType => (n < LAND_TYPE_COUNT).then_some(ChosenValue::LandType(n))?,
            ChosenKind::CardType => {
                CARD_TYPES.get(usize::from(n))?;
                ChosenValue::CardType(n)
            }
            ChosenKind::Parity => {
                PARITIES.get(usize::from(n))?;
                ChosenValue::Parity(n)
            }
            ChosenKind::Direction => {
                DIRECTIONS.get(usize::from(n))?;
                ChosenValue::Direction(n)
            }
            ChosenKind::Anchor => ChosenValue::Anchor(n),
            ChosenKind::Number { min, max } => {
                (min..=max).contains(&n).then_some(ChosenValue::Number(n))?
            }
            ChosenKind::CardName => return None,
        })
    }

    /// The number of the candidate it is ([`ChosenValue::candidates`]), or a player's seat.
    pub fn number(self) -> u16 {
        if let ChosenValue::Name(Some(card)) = self {
            name_number(card.index())
        } else {
            u16::from(self.byte())
        }
    }

    /// [`ChosenValue::number`] of a value that is no card name of the game, which a byte holds.
    pub fn byte(self) -> u8 {
        let byte = |i: usize| u8::try_from(i).expect("a chosen value's number fits a byte");
        match self {
            ChosenValue::Color(Colors::NONE) => COLORLESS,
            ChosenValue::Artifacts => ARTIFACTS,
            ChosenValue::Color(color) => {
                (Colors::EACH.iter().position(|&c| c == color)).map_or(SEVERAL + color.0, byte)
            }
            ChosenValue::CreatureType(n) | ChosenValue::PlaneswalkerType(n) => n.unwrap_or(ANOTHER),
            ChosenValue::ColorAndCreatureType { creature_type, .. } => creature_type,
            ChosenValue::WordOf { word, .. } => word,
            ChosenValue::Keywords { first, .. } => first,
            ChosenValue::Name(_) => ANOTHER,
            ChosenValue::Word(n)
            | ChosenValue::BasicLandType(n)
            | ChosenValue::NonbasicLandType(n)
            | ChosenValue::LandType(n)
            | ChosenValue::SecondBasicLandType(n)
            | ChosenValue::CardType(n)
            | ChosenValue::Direction(n)
            | ChosenValue::Parity(n)
            | ChosenValue::Anchor(n)
            | ChosenValue::Number(n) => n,
            ChosenValue::Player(seat) => seat.get(),
            ChosenValue::TwoPlayers(players) => {
                (players.in_seat_order()).fold(0, |seats, player| seats | (1 << player.get()))
            }
        }
    }

    /// What it is called: "Red", "Goblin", "Counterspell", "Swamp", "Creature", or for a value
    /// no card of the game has, "Another creature type", "Another planeswalker type" or "Another
    /// card". A player is called by seat, "Player 1"; a session shows the player's name instead.
    pub fn name(self, t: &GameTable) -> String {
        match self {
            ChosenValue::Color(color) => {
                let names: Vec<&str> = (Colors::EACH.iter().zip(Colors::NAMES))
                    .filter_map(|(&c, name)| color.intersects(c).then_some(name))
                    .collect();
                if names.is_empty() {
                    "Colorless".to_owned()
                } else {
                    names.join(" and ")
                }
            }
            ChosenValue::Artifacts => "Artifacts".to_owned(),
            // "Red Goblin", or "Red, another creature type".
            ChosenValue::ColorAndCreatureType {
                color,
                creature_type,
            } => {
                let color = ChosenValue::<L>::Color(color).name(t);
                match t.subtypes().subtype(creature_type) {
                    Some(subtype) => format!("{color} {}", subtype.name()),
                    None => format!("{color}, another creature type"),
                }
            }
            ChosenValue::CreatureType(Some(n)) => t.subtypes().subtype(n).map_or_else(
                || "Another creature type".to_owned(),
                |s| s.name().to_owned(),
            ),
            ChosenValue::CreatureType(None) => "Another creature type".to_owned(),
            ChosenValue::PlaneswalkerType(n) => n
                .and_then(|n| t.subtypes().subtype(n))
                .map_or("Another planeswalker type", |subtype| subtype.name())
                .to_owned(),
            ChosenValue::Name(Some(c)) => t
                .chosen_name(c.index())
                .unwrap_or("Another card")
                .to_owned(),
            ChosenValue::Name(None) => "Another card".to_owned(),
            ChosenValue::Word(n) => TextWord::of_number(n)
                .map_or("No word", TextWord::name)
                .to_owned(),
            ChosenValue::Player(seat) => format!("Player {}", seat.index() + 1),
            ChosenValue::TwoPlayers(players) => {
                let names: Vec<String> = (players.in_seat_order())
                    .map(|seat| ChosenValue::<L>::Player(seat).name(t))
                    .collect();
                names.join(" and ")
            }
            ChosenValue::BasicLandType(n) | ChosenValue::SecondBasicLandType(n) => {
                BASIC_LAND_TYPES[usize::from(n)].to_owned()
            }
            ChosenValue::NonbasicLandType(n) => nonbasic_land_type(n)
                .map_or("Nonbasic land type", vellum_card::Subtype::name)
                .to_owned(),
            ChosenValue::LandType(n) => land_type(n)
                .map_or("Land type", vellum_card::Subtype::name)
                .to_owned(),
            ChosenValue::CardType(n) => CARD_TYPES[usize::from(n)].1.to_owned(),
            ChosenValue::Parity(n) => PARITIES[usize::from(n)].to_owned(),
            ChosenValue::Direction(n) => DIRECTIONS[usize::from(n)].to_owned(),
            ChosenValue::Anchor(n) => t.anchor(n).map_or("No word", |a| a.word()).to_owned(),
            // "war: Player 1 and Player 3".
            ChosenValue::WordOf { word, players } => {
                let word = ChosenValue::<L>::Anchor(word).name(t);
                let names: Vec<String> = (players.in_seat_order())
                    .map(|seat| ChosenValue::<L>::Player(seat).name(t))
                    .collect();
                format!("{word}: {}", names.join(" and "))
            }
            ChosenValue::Number(n) => n.to_string(),
            ChosenValue::Keywords { first, second } => {
                let name = |bit: u8| {
                    let keyword = vellum_card::Keywords(1 << bit);
                    (vellum_card::Keywords::NAMED.iter())
                        .find(|(member, _)| *member == keyword)
                        .map_or_else(String::new, |(_, name)| {
                            name.to_ascii_lowercase().replace('_', " ")
                        })
                };
                if first == second {
                    name(first)
                } else {
                    format!("{} and {}", name(first), name(second))
                }
            }
        }
    }

    /// The value of X a filter that reads it ([`vellum_card::Filter::Chosen`]) is evaluated
    /// with: its number plus one, so that X of zero, which a reader that passes no chosen value
    /// gives, is no value and nothing passes. A player is its seat plus one.
    #[inline]
    pub fn x(self) -> u32 {
        u32::from(self.number()) + 1
    }

    /// The value of `kind` that X stands for ([`ChosenValue::x`]), if any.
    #[inline]
    pub fn of_x(kind: ChosenKind, x: u32) -> Option<ChosenValue<L>> {
        let n = u16::try_from(x.checked_sub(1)?).ok()?;
        ChosenValue::of_number(kind, n)
    }

    /// Whether an object with these card types, colors and subtypes has the value (see
    /// [CR 607.2d]): "The second ability refers only to a choice made as a result of the first
    /// ability." A changeling has every creature type, including one no card of the game names
    /// ([`ANOTHER`]). A player, a word or a name is no characteristic, and nothing has one here.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    pub fn is_of(
        self,
        t: &GameTable,
        types: Types,
        colors: Colors,
        subtypes: crate::subtypes::GameSubtypes,
    ) -> bool {
        match self {
            ChosenValue::Color(color) => colors.intersects(color),
            ChosenValue::Artifacts => types.intersects(Types::ARTIFACT),
            ChosenValue::CreatureType(n) => subtypes.has_creature_type(n.unwrap_or(ANOTHER)),
            ChosenValue::PlaneswalkerType(n) => n.is_some_and(|n| subtypes.has_numbered(n)),
            ChosenValue::BasicLandType(n) | ChosenValue::SecondBasicLandType(n) => {
                let (_, subtype) = vellum_card::BasicLandTypes::SUBTYPES[usize::from(n)];
                subtypes.contains(t.subtypes(), subtype)
            }
            ChosenValue::NonbasicLandType(n) => nonbasic_land_type(n)
                .is_some_and(|subtype| subtypes.contains(t.subtypes(), subtype)),
            ChosenValue::LandType(n) => {
                land_type(n).is_some_and(|subtype| subtypes.contains(t.subtypes(), subtype))
            }
            ChosenValue::CardType(n) => types.intersects(CARD_TYPES[usize::from(n)].0),
            ChosenValue::ColorAndCreatureType {
                color,
                creature_type,
            } => colors.intersects(color) && subtypes.has_creature_type(creature_type),
            // A mana value is no characteristic given here: the filter reads it itself.
            ChosenValue::Name(_)
            | ChosenValue::Word(_)
            | ChosenValue::Player(_)
            | ChosenValue::TwoPlayers(_)
            | ChosenValue::Direction(_)
            | ChosenValue::Parity(_)
            | ChosenValue::Anchor(_)
            | ChosenValue::WordOf { .. }
            | ChosenValue::Keywords { .. }
            | ChosenValue::Number(_) => false,
        }
    }

    /// The chosen card name, when a card in the game has it.
    pub fn card_name(self, t: &GameTable) -> Option<&'static str> {
        if let ChosenValue::Name(Some(number)) = self {
            t.chosen_name(number.index())
        } else {
            None
        }
    }

    /// The color and the creature type it holds, if it holds both: no type for one no card of the
    /// game names.
    #[inline]
    pub fn color_and_creature_type(self) -> Option<(Colors, Option<u8>)> {
        if let ChosenValue::ColorAndCreatureType {
            color,
            creature_type,
        } = self
        {
            Some((color, (creature_type != ANOTHER).then_some(creature_type)))
        } else {
            None
        }
    }

    /// The word it is, if it is one.
    #[inline]
    pub fn word(self) -> Option<TextWord> {
        match self {
            ChosenValue::Word(n) => TextWord::of_number(n),
            ChosenValue::Color(_)
            | ChosenValue::Artifacts
            | ChosenValue::ColorAndCreatureType { .. }
            | ChosenValue::CreatureType(_)
            | ChosenValue::PlaneswalkerType(_)
            | ChosenValue::Name(_)
            | ChosenValue::Player(_)
            | ChosenValue::TwoPlayers(_)
            | ChosenValue::BasicLandType(_)
            | ChosenValue::NonbasicLandType(_)
            | ChosenValue::LandType(_)
            | ChosenValue::SecondBasicLandType(_)
            | ChosenValue::CardType(_)
            | ChosenValue::Direction(_)
            | ChosenValue::Parity(_)
            | ChosenValue::Anchor(_)
            | ChosenValue::WordOf { .. }
            | ChosenValue::Keywords { .. }
            | ChosenValue::Number(_) => None,
        }
    }

    /// The player it is, if it is one.
    #[inline]
    pub fn player(self) -> Option<Seat> {
        match self {
            ChosenValue::Player(seat) => Some(seat),
            ChosenValue::TwoPlayers(_)
            | ChosenValue::Color(_)
            | ChosenValue::Artifacts
            | ChosenValue::ColorAndCreatureType { .. }
            | ChosenValue::CreatureType(_)
            | ChosenValue::PlaneswalkerType(_)
            | ChosenValue::Name(_)
            | ChosenValue::Word(_)
            | ChosenValue::BasicLandType(_)
            | ChosenValue::NonbasicLandType(_)
            | ChosenValue::LandType(_)
            | ChosenValue::SecondBasicLandType(_)
            | ChosenValue::CardType(_)
            | ChosenValue::Direction(_)
            | ChosenValue::Parity(_)
            | ChosenValue::Anchor(_)
            | ChosenValue::WordOf { .. }
            | ChosenValue::Keywords { .. }
            | ChosenValue::Number(_) => None,
        }
    }

    /// The two players it is, if it is two ([`ChosenKind::TwoPlayers`]).
    #[inline]
    pub fn two_players(self) -> Option<PlayerSet> {
        if let ChosenValue::TwoPlayers(players) = self {
            Some(players)
        } else {
            None
        }
    }

    /// Whether it is a value: a color is one color, or the two of [`ChosenKind::TwoColors`].
    #[inline]
    pub(crate) fn holds(self) -> bool {
        match self {
            ChosenValue::Color(color) => matches!(color.0.count_ones(), 1 | 2),
            ChosenValue::ColorAndCreatureType { color, .. } => color.0.is_power_of_two(),
            ChosenValue::Artifacts
            | ChosenValue::CreatureType(_)
            | ChosenValue::PlaneswalkerType(_)
            | ChosenValue::Name(_)
            | ChosenValue::Word(_)
            | ChosenValue::Player(_)
            | ChosenValue::TwoPlayers(_)
            | ChosenValue::BasicLandType(_)
            | ChosenValue::NonbasicLandType(_)
            | ChosenValue::LandType(_)
            | ChosenValue::SecondBasicLandType(_)
            | ChosenValue::CardType(_)
            | ChosenValue::Direction(_)
            | ChosenValue::Parity(_)
            | ChosenValue::Anchor(_)
            | ChosenValue::WordOf { .. }
            | ChosenValue::Keywords { .. }
            | ChosenValue::Number(_) => true,
        }
    }

    /// The value in layout `M`: a card at the same index.
    #[inline]
    pub fn relayout<M: Layout>(self) -> ChosenValue<M> {
        match self {
            ChosenValue::Color(color) => ChosenValue::Color(color),
            ChosenValue::Artifacts => ChosenValue::Artifacts,
            ChosenValue::ColorAndCreatureType {
                color,
                creature_type,
            } => ChosenValue::ColorAndCreatureType {
                color,
                creature_type,
            },
            ChosenValue::CreatureType(n) => ChosenValue::CreatureType(n),
            ChosenValue::PlaneswalkerType(n) => ChosenValue::PlaneswalkerType(n),
            ChosenValue::Name(c) => ChosenValue::Name(c.map(card)),
            ChosenValue::Word(word) => ChosenValue::Word(word),
            ChosenValue::Player(seat) => ChosenValue::Player(seat),
            ChosenValue::TwoPlayers(players) => ChosenValue::TwoPlayers(players),
            ChosenValue::BasicLandType(n) => ChosenValue::BasicLandType(n),
            ChosenValue::NonbasicLandType(n) => ChosenValue::NonbasicLandType(n),
            ChosenValue::LandType(n) => ChosenValue::LandType(n),
            ChosenValue::SecondBasicLandType(n) => ChosenValue::SecondBasicLandType(n),
            ChosenValue::CardType(n) => ChosenValue::CardType(n),
            ChosenValue::Parity(n) => ChosenValue::Parity(n),
            ChosenValue::Direction(n) => ChosenValue::Direction(n),
            ChosenValue::Anchor(n) => ChosenValue::Anchor(n),
            ChosenValue::WordOf { word, players } => ChosenValue::WordOf { word, players },
            ChosenValue::Number(n) => ChosenValue::Number(n),
            ChosenValue::Keywords { first, second } => ChosenValue::Keywords { first, second },
        }
    }
}
