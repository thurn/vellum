// Generated from the card store by `just card header`: notes go below the end marker.
//! Join Forces {2}{W}
//! Instant
//!
//! Untap up to two target creatures. They each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 1dad675f4981, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoinForces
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
