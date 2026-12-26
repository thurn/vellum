// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Unity {1}{W}
//! Instant
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! Creatures you control get +1/+1 until end of turn. If this spell was kicked, those creatures get
//! +2/+1 until end of turn instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::DauntlessUnity
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &modify(
            CREATURES,
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        &modify(
            CREATURES,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
