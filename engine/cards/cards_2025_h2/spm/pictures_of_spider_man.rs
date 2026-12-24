// Generated from the card store by `just card header`: notes go below the end marker.
//! Pictures of Spider-Man {2}{G}
//! Artifact
//!
//! When this artifact enters, look at the top five cards of your library. You may reveal up to two
//! creature cards from among them and put them into your hand. Put the rest on the bottom of your
//! library in a random order.
//! {1}, {T}, Sacrifice this artifact: Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PicturesOfSpiderMan
    .abilities(&[
        when_enters(&dig_choose(
            you(),
            5,
            &Choose {
                count: 2,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
