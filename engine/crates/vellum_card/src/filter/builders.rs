//! Filters a card file writes as a function or a constant.

use super::Filter;
use crate::characteristics::{Colors, Subtype, Supertypes, Types};
use crate::counter::CounterKind;
use crate::words::{ColorWords, SubtypeWord};

/// [`Filter::WithCounter`] of one kind: "with a [kind] counter on it", as Dauthi Voidwalker's
/// "card with a void counter on it" and Aquastrand Spider's "creature with a +1/+1 counter on
/// it".
pub const fn with_counter(kind: CounterKind) -> Filter {
    Filter::WithCounter(Some(kind))
}

/// [`Filter::WithCounter`] of any kind: "with a counter on it", and under [`Filter::Not`],
/// Heartless Act's "with no counters on it".
pub const fn with_any_counter() -> Filter {
    Filter::WithCounter(None)
}

/// [`Filter::ColorCount`] of 2: "that's exactly two colors", as Niv-Mizzet, Supreme says.
pub const fn two_colors() -> Filter {
    Filter::ColorCount(2)
}

// A `Filter` is held by value in slices of every card's targets and effects, so a variant that
// grows it grows them all.
const _: () = assert!(size_of::<Filter>() == 24);

impl Filter {
    /// "Outlaw" ([CR 700.12]): "The term outlaw refers to an object that has the Assassin,
    /// Mercenary, Pirate, Rogue, and/or Warlock creature types." On the battlefield it takes
    /// permanents, creature or not ([CR 700.12a]): "Only outlaw permanents are considered for
    /// these effects unless otherwise specified."
    ///
    /// [CR 700.12]: https://yawgatog.com/resources/magic-rules/#R70012
    /// [CR 700.12a]: https://yawgatog.com/resources/magic-rules/#R70012a
    pub const OUTLAW: Filter = Filter::AnyOf(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Subtype(Subtype::Mercenary),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Rogue),
        Filter::Subtype(Subtype::Warlock),
    ]);

    /// The ten color pairs, each as "a card that's exactly those colors"
    /// ([`crate::Taken::OneOfEachColorPair`]).
    pub const COLOR_PAIRS: Filter = Filter::AnyOf(&[
        Filter::All(&[
            Filter::Colors(Colors::WHITE),
            Filter::Colors(Colors::BLUE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::WHITE),
            Filter::Colors(Colors::BLACK),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLUE),
            Filter::Colors(Colors::BLACK),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLUE),
            Filter::Colors(Colors::RED),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::RED),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::GREEN),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::RED),
            Filter::Colors(Colors::GREEN),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::RED),
            Filter::Colors(Colors::WHITE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::GREEN),
            Filter::Colors(Colors::WHITE),
            Filter::ColorCount(2),
        ]),
        Filter::All(&[
            Filter::Colors(Colors::GREEN),
            Filter::Colors(Colors::BLUE),
            Filter::ColorCount(2),
        ]),
    ]);

    /// The three qualities that each make an object historic ([`Filter::Historic`]).
    pub const HISTORIC_PARTS: [Filter; 3] = [
        Filter::Types(Types::ARTIFACT),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Subtype(Subtype::Saga),
    ];

    /// Whether an object with these card types and supertypes is historic
    /// ([`Filter::Historic`]). `saga` says whether it has the Saga subtype, and is asked only of
    /// an object that is neither an artifact nor legendary.
    #[inline]
    pub fn is_historic(types: Types, supertypes: Supertypes, saga: impl FnOnce() -> bool) -> bool {
        types.intersects(Types::ARTIFACT) || supertypes.intersects(Supertypes::LEGENDARY) || saga()
    }

    /// Has `subtype`, as the card's text prints it.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Subtype(subtype: Subtype) -> Filter {
        Filter::SubtypeWord(SubtypeWord::new(subtype))
    }

    /// Is at least one of `colors`, as the card's text prints them.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Colors(colors: Colors) -> Filter {
        Filter::ColorWords(ColorWords::new(colors))
    }
}
