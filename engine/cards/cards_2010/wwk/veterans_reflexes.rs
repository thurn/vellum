// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Reflexes {W}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn. Untap that creature.
// End of the generated card header.
// Provisional (unread 4892fafdfef7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteransReflexes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
