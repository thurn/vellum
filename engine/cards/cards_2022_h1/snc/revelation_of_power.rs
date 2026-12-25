// Generated from the card store by `just card header`: notes go below the end marker.
//! Revelation of Power {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it has a counter on it, it also gains flying
//! and lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevelationOfPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), with_any_counter()),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::FLYING.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
