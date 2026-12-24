// Generated from the card store by `just card header`: notes go below the end marker.
//! Kingpin's Enforcers {2}{B}
//! Creature — Human Villain, 2/3
//!
//! Lifelink
//! {2}{B}, Sacrifice an artifact or creature: Draw a card.
// End of the generated card header.
// Provisional (unread 92d40680335c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingpinsEnforcers
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))],
    ))
    .effect(&draw(you(), 1))])
    .card();
