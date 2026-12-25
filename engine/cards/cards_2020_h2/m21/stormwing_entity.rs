// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormwing Entity {3}{U}{U}
//! Creature — Elemental, 3/3
//!
//! This spell costs {2}{U} less to cast if you've cast an instant or sorcery spell this turn.
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, scry 2.
// End of the generated card header.
// Provisional (unread 93de9be3e897, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormwingEntity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessMana(&mana("{2}{U}")),
        ))
        .on_the_stack()
        .only_if(&Condition::CastSpellThisTurn(
            Players::You,
            &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        )),
        Ability::prowess(),
        when_enters(&scry(you(), 2)),
    ])
    .card();
