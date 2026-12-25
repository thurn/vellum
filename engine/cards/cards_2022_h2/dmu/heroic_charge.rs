// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Charge {2}{W}{W}
//! Instant
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! Creatures you control get +2/+1 until end of turn. If this spell was kicked, those creatures
//! also gain trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::HeroicCharge
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(YOUR_CREATURES),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                permanents(YOUR_CREATURES),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
