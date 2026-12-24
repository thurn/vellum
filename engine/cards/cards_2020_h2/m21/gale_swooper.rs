// Generated from the card store by `just card header`: notes go below the end marker.
//! Gale Swooper {3}{W}
//! Creature — Griffin, 3/2
//!
//! Flying
//! When this creature enters, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread e61c88cab5de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaleSwooper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
