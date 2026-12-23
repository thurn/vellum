// Generated from the card store by `just card header`: notes go below the end marker.
//! Full Bore {R}
//! Instant
//!
//! Target creature you control gets +3/+2 until end of turn. If that creature was cast for its warp
//! cost, it also gains trample and haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FullBore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::WasCastWith(target(), CastingKind::Warp),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
