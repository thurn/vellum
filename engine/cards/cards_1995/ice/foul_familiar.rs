// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Familiar {2}{B}
//! Creature — Spirit, 3/1
//!
//! This creature can't block.
//! {B}, Pay 1 life: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft ad6e95692371: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulFamiliar
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(1)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
