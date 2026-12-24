// Generated from the card store by `just card header`: notes go below the end marker.
//! Endangered Armodon {2}{G}{G}
//! Creature — Elephant, 4/5
//!
//! When you control a creature with toughness 2 or less, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 2d5ef268561c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndangeredArmodon
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                toughness_at_most(2),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))
    .effect(&sacrifice(this()))])
    .card();
