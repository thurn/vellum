// Generated from the card store by `just card header`: notes go below the end marker.
//! Eat to Extinction {3}{B}
//! Instant
//!
//! Exile target creature or planeswalker. Surveil 1. (Look at the top card of your library. You may
//! put that card into your graveyard.)
// End of the generated card header.
// Provisional (unread d2c8e12dc900, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EatToExtinction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[exile(target()), surveil(you(), 1)]))])
    .card();
