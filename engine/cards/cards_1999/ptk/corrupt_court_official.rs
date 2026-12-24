// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupt Court Official {1}{B}
//! Creature — Human Advisor, 1/1
//!
//! When this creature enters, target opponent discards a card.
// End of the generated card header.
// Provisional (unread c838251a5650, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptCourtOfficial
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
