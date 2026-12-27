// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Path {1}{B}{B}
//! Sorcery
//!
//! Destroy target creature or planeswalker.
//! Awaken 4—{5}{B}{B} (If you cast this spell for {5}{B}{B}, also put four +1/+1 counters on target
//! land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousPath
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{B}{B}"),
        counters: 4,
    }])
    .card();
