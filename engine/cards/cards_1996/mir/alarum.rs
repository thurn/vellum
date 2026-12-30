// Generated from the card store by `just card header`: notes go below the end marker.
//! Alarum {1}{W}
//! Instant
//!
//! Untap target nonattacking creature. It gets +1/+3 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Alarum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Attacking),
        ])))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(1, 3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
