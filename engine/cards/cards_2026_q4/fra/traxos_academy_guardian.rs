// Generated from the card store by `just card header`: notes go below the end marker.
//! Traxos, Academy Guardian {3}{U}
//! Legendary Artifact Creature — Dragon Construct, 1/5
//!
//! This spell costs {2} less to cast if you've cast a noncreature spell this turn.
//! Flying, vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread b0bb84edd5e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraxosAcademyGuardian
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::CastSpellThisTurn(
            Players::You,
            &Filter::Not(&Filter::Types(Types::CREATURE)),
        )),
        Ability::prowess(),
    ])
    .card();
