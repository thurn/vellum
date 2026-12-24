// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Resilience {W}
//! Instant
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Target creature you control gains indestructible until end of turn. If this spell was kicked,
//! instead any number of target creatures you control gain indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INDESTRUCTIBLE: &[Modification] = &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)];

pub static CARD: CardDef = Printed::DivineResilience
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()).unless_paid(CastingKind::Kicker),
            TargetSpec::permanent(creature_you_control())
                .range(0, u8::MAX)
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(nth_target(1), INDESTRUCTIBLE, Duration::EndOfTurn),
            &modify(target(), INDESTRUCTIBLE, Duration::EndOfTurn),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
