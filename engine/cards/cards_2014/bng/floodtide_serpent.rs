// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodtide Serpent {4}{U}
//! Creature — Serpent, 4/4
//!
//! This creature can't attack unless you return an enchantment you control to its owner's hand.
//! (This cost is paid as attackers are declared.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodtideSerpent
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::AttackCostPart {
                    creatures: Objects::This,
                    cost: &CostPart::return_to_hand(Filter::Types(Types::ENCHANTMENT)),
                },
            }
        },
    )])
    .card();
