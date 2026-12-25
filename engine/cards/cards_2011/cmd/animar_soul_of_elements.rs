// Generated from the card store by `just card header`: notes go below the end marker.
//! Animar, Soul of Elements {G}{U}{R}
//! Legendary Creature — Elemental, 1/1
//!
//! Protection from white and from black
//! Whenever you cast a creature spell, put a +1/+1 counter on Animar.
//! Creature spells you cast cost {1} less to cast for each +1/+1 counter on Animar.
// End of the generated card header.
// Provisional (unread b8b01f276099, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimarSoulOfElements
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE.union(Colors::BLACK),
            ))],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::LessBy(&Amount::Counters(Objects::This, CounterKind::PlusOne)),
        )),
    ])
    .card();
