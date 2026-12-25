// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel of Wrath {2}{W}{W}
//! Creature — Angel, 3/4
//!
//! Kicker {B} and/or {R} (You may pay an additional {B} and/or {R} as you cast this spell.)
//! Flying, lifelink
//! When this creature enters, if it was kicked, it deals 2 damage to any target.
//! When this creature enters, if it was kicked twice, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchangelOfWrath
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Any(&[
                Condition::Paid(CastingKind::Kicker),
                Condition::Paid(CastingKind::SecondKicker),
            ]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::All(&[
                Condition::Paid(CastingKind::Kicker),
                Condition::Paid(CastingKind::SecondKicker),
            ]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{B}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{R}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();
