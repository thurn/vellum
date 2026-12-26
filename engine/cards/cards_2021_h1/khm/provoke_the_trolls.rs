// Generated from the card store by `just card header`: notes go below the end marker.
//! Provoke the Trolls {3}{R}
//! Instant
//!
//! Provoke the Trolls deals 3 damage to any target. If a creature is dealt damage this way, it gets
//! +5/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProvokeTheTrolls
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            // `Those` are the permanents that were dealt damage.
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &modify(
                    those(),
                    &[Modification::ModifyPt(5, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
