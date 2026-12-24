// Generated from the card store by `just card header`: notes go below the end marker.
//! Force Void {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 3f1cee852952, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceVoid
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                unless_its_controller_pays(&counter(target()), mana("{1}")),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
