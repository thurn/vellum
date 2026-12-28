// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrrhic Strike {2}{W}
//! Instant
//!
//! As an additional cost to cast this spell, you may blight 2. (You may put two -1/-1 counters on a
//! creature you control.)
//! Choose one. If this spell's additional cost was paid, choose both instead.
//! • Destroy target artifact or enchantment.
//! • Destroy target creature with mana value 3 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyrrhicStrike
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::blight(2)],
    }])
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(
                    Types::ARTIFACT.union(Types::ENCHANTMENT),
                ))],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    mana_value_at_least(3),
                ]))],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: Condition::Paid(CastingKind::Additional),
            max: 2,
            optional: false,
        }),
    )])
    .card();
