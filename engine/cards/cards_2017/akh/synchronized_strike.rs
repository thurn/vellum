// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronized Strike {2}{G}
//! Instant
//!
//! Untap up to two target creatures. They each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread c4203dfc0f85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynchronizedStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
