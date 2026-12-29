// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Rivalry {2}{B}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay X life.
//! Destroy all artifacts and creatures with mana value X or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousRivalry
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
        mana_value_at_most_x(),
    ]))))])
    .card();
