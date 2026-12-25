// Generated from the card store by `just card header`: notes go below the end marker.
//! Compleat Devotion {1}{W}
//! Instant
//!
//! Target creature you control gets +2/+2 until end of turn. If that creature has toxic, draw a
//! card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompleatDevotion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(Condition::Is(target(), Filter::WithToxic), &draw(you(), 1)),
        ]))])
    .card();
