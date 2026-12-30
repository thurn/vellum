// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow Warrior {4}
//! Artifact Creature — Golem Warrior, 4/4
//!
//! This creature can't attack or block unless you tap an untapped creature you control not declared
//! as an attacking or blocking creature this combat. (This cost is paid as attackers or blockers
//! are declared.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowWarrior
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::AttackOrBlockCostPart(&CostPart::tap_n(
                    Filter::Types(Types::CREATURE),
                    1,
                )),
            }
        },
    )])
    .card();
