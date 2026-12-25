// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Gatekeeper {1}{B}
//! Creature — Horror, 1/1
//!
//! When this creature dies, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 81ba64fabe11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalGatekeeper
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            1,
        ))],
    )
    .card();
