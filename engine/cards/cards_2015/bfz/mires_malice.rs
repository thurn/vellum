// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire's Malice {3}{B}
//! Sorcery
//!
//! Target opponent discards two cards.
//! Awaken 3—{5}{B} (If you cast this spell for {5}{B}, also put three +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiresMalice
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            discard(target_player(), 2),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{B}"),
        counters: 3,
    }])
    .card();
