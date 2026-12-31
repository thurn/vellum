// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchdog {3}
//! Artifact Creature — Dog, 1/2
//!
//! This creature blocks each combat if able.
//! As long as this creature is untapped, all creatures attacking you get -1/-0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNTAPPED: Condition = Condition::Is(Objects::This, Filter::Not(&Filter::Tapped));

pub static CARD: CardDef = Printed::Watchdog
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::You),
            ])),
            condition: Some(UNTAPPED),
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
    ])
    .card();
