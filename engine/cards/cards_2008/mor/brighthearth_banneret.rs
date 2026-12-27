// Generated from the card store by `just card header`: notes go below the end marker.
//! Brighthearth Banneret {1}{R}
//! Creature — Elemental Warrior, 1/1
//!
//! Elemental spells and Warrior spells you cast cost {1} less to cast.
//! Reinforce 1—{1}{R} ({1}{R}, Discard this card: Put a +1/+1 counter on target creature.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrighthearthBanneret
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Elemental),
                Filter::Subtype(Subtype::Warrior),
            ]),
            SpellCost::Less(1),
        )),
        Ability::reinforce(1, mana("{1}{R}")),
    ])
    .card();
