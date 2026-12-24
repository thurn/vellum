// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstoppable Plan {2}{U}
//! Enchantment
//!
//! At the beginning of your end step, untap all nonland permanents you control.
// End of the generated card header.
// Provisional (unread 13810c342575, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstoppablePlan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
