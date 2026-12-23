// Generated from the card store by `just card header`: notes go below the end marker.
//! Ahriman {2}{B}
//! Creature — Eye Horror, 2/2
//!
//! Flying, deathtouch
//! {3}, Sacrifice another creature or artifact: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ahriman
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .effect(&draw(you(), 1))])
    .card();
