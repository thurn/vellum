// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil Spout {1}{W}{U}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
//! Awaken 4—{4}{W}{U} (If you cast this spell for {4}{W}{U}, also put four +1/+1 counters on target
//! land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilSpout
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
            put_into_library(target(), LibraryPosition::Top),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{W}{U}"),
        counters: 4,
    }])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
