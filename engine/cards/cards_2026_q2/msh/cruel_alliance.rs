// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Alliance {2}{B}
//! Sorcery
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Exile target creature with mana value 3 or less. If this spell was cast using teamwork, instead
//! exile target creature and you gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelAlliance
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), mana_value_at_most(3)]))
                .unless_paid(CastingKind::Teamwork),
            TargetSpec::creature().if_paid(CastingKind::Teamwork),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Teamwork),
            &sequence(&[exile(nth_target(1)), gain_life(you(), 3)]),
            &exile(target()),
        ))])
    .casting(&[CastingOption::Teamwork(2)])
    .card();
