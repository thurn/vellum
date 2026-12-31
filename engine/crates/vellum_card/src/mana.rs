//! Mana: costs, the kinds of mana, and what a mana ability produces.

mod colorless;
mod cost;
mod debug;
mod devotion;
mod hybrid;
mod life;
mod monocolored;
mod only_as;
mod payment;
mod phyrexian;
mod reduce;
mod repeats;
mod restriction;
mod snow;
mod term;
mod terms;

pub use devotion::devotion_symbols;
pub use hybrid::Hybrid;
pub use monocolored::Monocolored;
pub use payment::{HybridCounts, SymbolCount};
pub use restriction::{ActionSet, AlsoPays, CASTS_SPELLS_ONLY, ManaRestriction, Rider};

use crate::effect::Amount;
use crate::filter::Filter;

/// A mana cost: generic mana plus colored and colorless symbols, hybrid symbols, and any {X}.
///
/// A Phyrexian symbol, such as {B/P}, is held as an ordinary symbol of its color in
/// `symbols`. [`ManaCost::phyrexian`] counts how many of the symbols of one color,
/// [`ManaCost::phyrexian_color`], are Phyrexian ([CR 107.4f]): "Phyrexian mana symbols are colored mana symbols ... A Phyrexian
/// mana symbol represents a cost that can be paid either with one mana of its color or by
/// paying 2 life."
/// So the mana value and the colors read `symbols` as they would of {B}.
///
/// A hybrid Phyrexian symbol, such as {R/G/P}, is held among the hybrid symbols instead
/// ([`Hybrid::phyrexian_pair`]): "A hybrid Phyrexian mana symbol is both of its component colors."
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ManaCost<N = u8, S: SymbolCount = u8> {
    pub generic: N,
    /// Symbols by [`ManaColor`] index: W, U, B, R, G, C. A Phyrexian or colorless hybrid symbol is
    /// one of its color's.
    pub symbols: [S; 6],
    /// How many {X} symbols it has
    /// ([CR 107.3a](https://yawgatog.com/resources/magic-rules/#R1073a)): their value is
    /// announced as the spell is cast or the ability activated.
    pub x: u8,
    /// Its two-color hybrid symbols, such as {W/B}, its monocolored ones, such as {2/W}, its snow
    /// ones, {S} ([`ManaCost::snow`]), or how
    /// many of its symbols are Phyrexian or colorless hybrid, such as {C/W}. And whether colorless
    /// mana may pay its colored symbols ([`ManaCost::paid_with_colorless`]), which no printed cost
    /// says.
    pub hybrid: S::Hybrid,
}

// A cost is held by value in a decision's prompt and in the payloads of a pending question,
// whose sizes are asserted.
const _: () = assert!(size_of::<ManaCost>() == 12);

/// A kind of mana: the five colors and colorless.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ManaColor {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}

impl ManaColor {
    /// Every kind, in the order W, U, B, R, G, C that indexes [`ManaCost::symbols`].
    pub const ALL: [ManaColor; 6] = [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
        ManaColor::Colorless,
    ];

    /// Its index in [`ManaColor::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }
}

// `ManaColor::index` is the discriminant, so `ManaColor::ALL` lists the kinds in declaration
// order.
const _: () = {
    let mut i = 0;
    while i < ManaColor::ALL.len() {
        assert!(ManaColor::ALL[i].index() == i);
        i += 1;
    }
};

/// What a mana ability can produce: a set of [`ManaColor`]s and how much.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaSet {
    /// A bit per [`ManaColor`].
    pub colors: u8,
    pub amount: u8,
}

impl ManaSet {
    pub const NONE: ManaSet = ManaSet {
        colors: 0,
        amount: 0,
    };

    /// One mana of one kind.
    pub const fn one(color: ManaColor) -> ManaSet {
        ManaSet {
            colors: 1 << color.index(),
            amount: 1,
        }
    }

    /// `amount` mana of one kind, as "Add {U}{U}." says.
    pub const fn of(color: ManaColor, amount: u8) -> ManaSet {
        ManaSet {
            colors: 1 << color.index(),
            amount,
        }
    }

    /// `amount` mana of any one color, as "Add three mana of any one color." says: the
    /// five colors, not colorless.
    pub const fn any_color(amount: u8) -> ManaSet {
        ManaSet {
            colors: 0b1_1111,
            amount,
        }
    }

    pub fn includes(self, color: ManaColor) -> bool {
        self.colors & (1 << color.index()) != 0
    }
}

/// One part of what a mana ability makes: `amount` units of mana of the kinds in `kinds`. A
/// mana ability's product is a list of terms ([`crate::Ability::product`]), so "Add {W}{U}."
/// is a term of {W} and a term of {U}, and "Add {B} for each Swamp you control." is one term
/// whose amount counts the Swamps.
///
/// Where `kinds` has more than one kind, `uniform` says how the kinds are chosen
/// ([CR 106.1b]): "There are six types of mana: white, blue, black, red, green, and
/// colorless." With
/// `uniform` false each unit may be any kind of `kinds`, chosen apart, as "Add {W}{W}, {W}{U},
/// or {U}{U}." makes two units each white or blue. With `uniform` true all its units are one
/// kind chosen from `kinds`, as "Add three mana of any one color." says. Of a term of one
/// kind, `uniform` says nothing, and the builders set it false.
///
/// [CR 106.1b]: https://yawgatog.com/resources/magic-rules/#R1061b
/// The kinds of mana a [`Term`] can produce, fixed or read from the game state.
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kinds {
    /// A fixed set of mana types, a bit per [`ManaColor`].
    Fixed(u8),
    /// Any type of mana that a permanent matching the filter could produce ([CR 106.7]):
    /// "Some abilities produce mana based on the type of mana another permanent or permanents
    /// 'could produce.' The type of mana a permanent could produce at any time includes any
    /// type of mana that an ability of that permanent would produce if the ability were to
    /// resolve at that time, taking into account any applicable replacement effects in any
    /// possible order."
    CouldProduce(&'static Filter),
    /// Any color that a permanent matching the filter could produce: [`Kinds::CouldProduce`]
    /// without {C}, which is no color (see CR 105.1). Exotic Orchard.
    ColorsCouldProduce(&'static Filter),
    /// Any type the permanent sacrificed or untapped for the cost could produce ([rules](Term::paid_could_produce)).
    PaidCouldProduce,
    /// The colors of the cards exiled with the source by a linked ability.
    ColorsOfExiledWithThis,
    /// This color if a card exiled with the source by a linked ability has it, and otherwise no
    /// mana: one of the five terms of "For each color among the exiled cards used to craft this
    /// creature, add one mana of that color." ([`Term::if_exiled`]).
    IfExiledWithThis(ManaColor),
    /// "Add one mana of `color` if you control a permanent of that color": yields 1 mana of
    /// `color` when the controller controls at least one permanent with `color` (including
    /// multicolored permanents, without overcounting), else none
    /// ([`Term::EACH_COLOR_AMONG_YOUR_PERMANENTS`]).
    IfControlsColor(ManaColor),
    /// The colors of the ability's source ([CR 105.2]): "An object can be one or more of the five
    /// colors, or it can be no color at all." A source with no color makes no mana. The colors
    /// are those it has as the ability is activated, after every effect that changes them.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    ColorsOfThis,
    /// The colors of the controller's commander's identity (`GameTable::commander_identity`).
    CommanderIdentity,
    /// The color the source permanent chose as it entered ([`crate::ChosenKind::Color`]), as
    /// Heraldic Banner and Coldsteel Heart produce. With no chosen color, produces no mana.
    Chosen,
    /// The type of mana that the source permanent noted last ([`crate::KeywordEffect::NoteManaSpent`]),
    /// which may be colorless. With none noted, produces no mana (see CR 106.5). Where the note
    /// holds several types, the player picks one of them. Jeweled Amulet's "one mana of this
    /// artifact's last noted type".
    LastNoted,
    /// Any color among the cards in the controller's graveyard that the filter, one of type
    /// lines, accepts, as The Grey Havens' "any color among legendary creature cards in your
    /// graveyard". With none, produces no mana ([CR 106.5]): "If an ability would produce one
    /// or more mana of an undefined type, it produces no mana instead."
    ///
    /// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
    ColorsOfMatchingInGraveyard(&'static Filter),
    /// Any color among the permanents the filter accepts, as Plaza of Heroes' "any color among
    /// legendary permanents you control". The colors are those they have as the ability is
    /// activated. With none, produces no mana (see [CR 106.5]).
    ///
    /// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
    ColorsAmong(&'static Filter),
    /// "This artifact's last noted type and amount of mana", for one of the six types: as much mana
    /// of it as the source permanent noted last ([`crate::KeywordEffect::NoteManaAmountSpent`]).
    /// The note says how much, so the term's own amount is 1 ([`Term::LAST_NOTED_AMOUNTS`]). With
    /// none of this type noted, produces no mana of it (see CR 106.5). Ice Cauldron.
    LastNotedOf(ManaColor),
    /// One mana of this type, or none, as the player chooses while the ability resolves: the {C} of
    /// "Add {U} or {C}{U}.", whose other term is the {U} that is always added. A payment always takes
    /// it, since mana that it can't use is only lost. It is the first term of its ability's product
    /// ([`Term::or_with`]). Adarkar Unicorn.
    Optional(ManaColor),
    /// One color that the player chooses as the ability resolves, as much of it as their
    /// devotion to that color ([`Term::devotion_to_chosen`]): Nyx Lotus. The term's amount is
    /// the devotion to all five colors, which is no smaller than to any one of them.
    DevotionColor,
    /// Any of the five colors, a different one for each unit of the term: "Add two mana of
    /// different colors." Such a term is the whole product of its ability
    /// ([`Term::different_colors`]).
    DifferentColors,
    /// Any color marked on the source's deck entry ([`Term::deck_colors`]), or no mana.
    DeckColors,
    /// "Any color chosen as you drafted cards with this name" (Paliano, the High City): the
    /// colors the game's setup notes for the player, none in a game with no draft.
    ColorsNotedInDraft(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Term {
    /// The kinds of mana this term can produce.
    pub kinds: Kinds,
    pub amount: Amount,
    pub uniform: bool,
}

/// A mana cost in Scryfall's notation, parsed at compile time: `mana("{1}{U}")`. For costs
/// that are not a card's printed mana cost, such as a kicker cost or what "unless they pay"
/// asks for.
///
/// It reads the symbols a [`ManaCost`] can hold, as [`crate::mana_notation::read`] says.
///
/// # Panics
///
/// On anything else, and on Phyrexian and snow symbols [`crate::mana_notation::read`] refuses: in a `const` or `static`, at compile time.
pub const fn mana(notation: &str) -> ManaCost {
    match parse_mana(notation) {
        Ok(cost) => cost,
        Err(why) => panic!("{}", why),
    }
}

/// Parses a printed mana cost supplied at runtime.
///
/// # Errors
///
/// The notation contains a symbol this cost cannot represent.
pub const fn parse_mana(notation: &str) -> Result<ManaCost, &'static str> {
    match crate::mana_notation::read(notation) {
        // The notation's symbols are in the order W, U, B, R, G, C, as `ManaColor` indexes
        // them.
        Ok(read) => Ok(ManaCost {
            generic: read.generic,
            symbols: read.symbols,
            x: read.x,
            hybrid: Hybrid::of_word(read.hybrid),
        }),
        Err(why) => Err(why),
    }
}

/// The intrinsic mana ability of each basic land type, in the order of
/// [`crate::BasicLandTypes`] and of the mana each makes, W, U, B, R, G ([CR 305.6]): "An
/// object with the land card type and a basic land type has the intrinsic ability '{T}: Add
/// [mana symbol],' even if the text box doesn't actually contain that text or the object has
/// no text box. For Plains, [mana symbol] is {W}; for Islands, {U}; for Swamps, {B}; for
/// Mountains, {R}; and for Forests, {G}." The engine activates one of these for a land that
/// has the ability without its face writing it out ([`crate::Keywords::PLAINS_MANA`]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub static INTRINSIC_MANA: [crate::Ability; 5] = [
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
];

#[cfg(test)]
mod tests;
