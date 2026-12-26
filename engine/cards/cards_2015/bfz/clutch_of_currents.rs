// Generated from the card store by `just card header`: notes go below the end marker.
//! Clutch of Currents {U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Awaken 3—{4}{U} (If you cast this spell for {4}{U}, also put three +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClutchOfCurrents
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{U}"),
        counters: 3,
    }])
    .card();
