// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Spinnerets {G}
//! Instant
//!
//! Target creature gets +1/+3 until end of turn. Put a reach counter on it. Untap it.
// End of the generated card header.
// Provisional (unread 6f5dbfef64f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenSpinnerets
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 3)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::Reach, 1),
            Effect::Untap(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
