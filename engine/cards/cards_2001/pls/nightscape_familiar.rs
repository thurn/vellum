// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightscape Familiar {1}{B}
//! Creature — Zombie, 1/1
//!
//! Blue spells and red spells you cast cost {1} less to cast.
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread db20bce093ac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightscapeFamiliar
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::RED)]),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
