// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Omenreader {3}{G}
//! Snow Creature — Centaur Shaman, 3/3
//!
//! As long as this creature is tapped, creature spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 269f5bd49769, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurOmenreader
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::CREATURE),
        SpellCost::Less(2),
    ))
    .only_if(&Condition::Is(Objects::This, Filter::Tapped))])
    .card();
