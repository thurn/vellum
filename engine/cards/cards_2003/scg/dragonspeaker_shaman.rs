// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonspeaker Shaman {1}{R}{R}
//! Creature — Human Barbarian Shaman, 2/2
//!
//! Dragon spells you cast cost {2} less to cast.
// End of the generated card header.
// Phase draft 1a909367e71a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonspeakerShaman
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Dragon),
        SpellCost::Less(2),
    ))])
    .card();
