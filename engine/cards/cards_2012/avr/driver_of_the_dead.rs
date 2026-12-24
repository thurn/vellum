// Generated from the card store by `just card header`: notes go below the end marker.
//! Driver of the Dead {3}{B}
//! Creature — Vampire, 3/2
//!
//! When this creature dies, return target creature card with mana value 2 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriverOfTheDead
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
