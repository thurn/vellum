// Generated from the card store by `just card header`: notes go below the end marker.
//! Lay Bare {2}{U}{U}
//! Instant
//!
//! Counter target spell. Look at its controller's hand.
// End of the generated card header.
// Provisional (unread 655db0275e70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LayBare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            look_at(you(), hand_of(&its_controller())),
        ]))])
    .card();
