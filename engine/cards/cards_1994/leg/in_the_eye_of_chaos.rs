// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Eye of Chaos {2}{U}
//! World Enchantment
//!
//! Whenever a player casts an instant spell, counter it unless that player pays {X}, where X is its
//! mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InTheEyeOfChaos
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::Types(Types::INSTANT),
        ))
        .where_x()
        .effect(&unless(
            &counter(Objects::TriggeredOn),
            that_player(),
            Cost::part(&CostPart::GenericFor(&Amount::ManaValue(Objects::TriggeredOn))),
        )),
    ])
    .card();
