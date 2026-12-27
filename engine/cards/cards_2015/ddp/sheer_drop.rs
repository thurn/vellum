// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheer Drop {2}{W}
//! Sorcery
//!
//! Destroy target tapped creature.
//! Awaken 3—{5}{W} (If you cast this spell for {5}{W}, also put three +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheerDrop
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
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
                &awaken_land(nth_target(1), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{W}"),
        counters: 3,
    }])
    .card();
