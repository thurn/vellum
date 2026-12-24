// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Pantheon {1}{G}
//! Creature — Centaur Shaman, 2/2
//!
//! Enchantment spells you cast cost {1} less to cast.
//! Whenever you cast an enchantment spell, you gain 1 life.
// End of the generated card header.
// Provisional (unread fcc1d5ce1d5a, rulings, ui): `just set debt` says what is left to settle.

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
