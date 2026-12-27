// Generated from the card store by `just card header`: notes go below the end marker.
//! Gather the Pack {1}{G}
//! Sorcery
//!
//! Reveal the top five cards of your library. You may put a creature card from among them into your
//! hand. Put the rest into your graveyard.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, put up
//! to two creature cards from among the revealed cards into your hand instead of one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Hand { reveal: false },
    different: None,
};

static TWO_CREATURES: Choose = Choose {
    count: 2,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Hand { reveal: false },
    different: None,
};

pub static CARD: CardDef = Printed::GatherThePack
    .abilities(&[Ability::spell().effect(&if_else(
        spell_mastery(),
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::ChooseRevealed(&TWO_CREATURES),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        &Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::ChooseRevealed(&ONE_CREATURE),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
