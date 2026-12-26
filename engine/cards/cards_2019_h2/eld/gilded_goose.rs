// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Goose {G}
//! Creature — Bird, 0/2
//!
//! Flying
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {1}{G}, {T}: Create a Food token.
//! {T}, Sacrifice a Food: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GildedGoose
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &FOOD,
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Food)),
            ]),
            ManaSet::any_color(1),
        ),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
