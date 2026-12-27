// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Outburst {3}{W}{W}
//! Sorcery
//!
//! Destroy all nonland creatures.
//! Awaken 4—{5}{W}{W}{W} (If you cast this spell for {5}{W}{W}{W}, also put four +1/+1 counters on
//! target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarOutburst
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        )
        .effect(&sequence(&[
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]))),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(target(), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{W}{W}{W}"),
        counters: 4,
    }])
    .card();
