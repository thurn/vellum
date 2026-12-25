// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Misstep {U/P}
//! Instant
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! Counter target spell with mana value 1.
// End of the generated card header.
// Provisional (unread 1816c952729e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalMisstep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_is(1)))
        .effect(&counter(target()))])
    .card();
