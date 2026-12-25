// Generated from the card store by `just card header`: notes go below the end marker.
//! Troublesome Spirit {2}{U}{U}
//! Creature — Spirit, 3/4
//!
//! Flying
//! At the beginning of your end step, tap all lands you control.
// End of the generated card header.
// Provisional (unread 454237358198, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TroublesomeSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Tap(
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
