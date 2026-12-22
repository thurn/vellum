// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfield Mystic {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! Enchantment spells you cast cost {1} less to cast.
//! Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Phase draft 565f97fc67ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StarfieldMystic
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
            SpellCost::Less(1),
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
