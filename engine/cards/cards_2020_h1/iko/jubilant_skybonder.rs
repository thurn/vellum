// Generated from the card store by `just card header`: notes go below the end marker.
//! Jubilant Skybonder {1}{W/U}{W/U}
//! Creature — Human Wizard, 2/2
//!
//! Flying
//! Creatures you control with flying have "Spells your opponents cast that target this creature
//! cost {2} more to cast."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JubilantSkybonder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachOpponent,
        targets_this(),
        SpellCost::More(2),
    ))])
    .card();
