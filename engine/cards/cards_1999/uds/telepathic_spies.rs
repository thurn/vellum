// Generated from the card store by `just card header`: notes go below the end marker.
//! Telepathic Spies {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, look at target opponent's hand.
// End of the generated card header.
// Provisional (unread 53b61fdd7c4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelepathicSpies
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
