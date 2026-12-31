// Generated from the card store by `just card header`: notes go below the end marker.
//! Exalted Dragon {4}{W}{W}
//! Creature — Dragon, 5/5
//!
//! Flying
//! This creature can't attack unless you sacrifice a land. (This cost is paid as attackers are
//! declared.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExaltedDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::AttackCostPart {
                    creatures: Objects::This,
                    cost: &CostPart::sacrifice(Filter::Types(Types::LAND)),
                },
            }
        },
    )])
    .card();
