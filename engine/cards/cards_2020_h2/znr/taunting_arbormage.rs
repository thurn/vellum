// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunting Arbormage {2}{G}
//! Creature — Elf Wizard, 2/3
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! When this creature enters, if it was kicked, all creatures able to block target creature this
//! turn do so.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TauntingArbormage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustBlock(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
