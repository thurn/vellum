// Generated from the card store by `just card header`: notes go below the end marker.
//! Catastrophe {4}{W}{W}
//! Sorcery
//!
//! Destroy all lands or all creatures. Creatures destroyed this way can't be regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Catastrophe
    .abilities(&[Ability::spell().effect(&one_of(&[
        destroy_without_regenerating_creatures(permanents(Filter::Types(Types::LAND))),
        destroy_without_regenerating_creatures(permanents(creature())),
    ]))])
    .card();
