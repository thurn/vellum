// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Pantheon {1}{G}
//! Creature — Centaur Shaman, 2/2
//!
//! Enchantment spells you cast cost {1} less to cast.
//! Whenever you cast an enchantment spell, you gain 1 life.
// End of the generated card header.
// Phase draft fcc1d5ce1d5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfThePantheon
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&gain_life(you(), 1)),
    ])
    .card();
