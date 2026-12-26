// Generated from the card store by `just card header`: notes go below the end marker.
//! Shed Weakness {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. You may remove a -1/-1 counter from it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShedWeakness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            may(you(), &remove_counters(target(), CounterKind::MinusOne, 1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
