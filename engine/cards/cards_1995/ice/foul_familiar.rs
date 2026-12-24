// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Familiar {2}{B}
//! Creature — Spirit, 3/1
//!
//! This creature can't block.
//! {B}, Pay 1 life: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread ad6e95692371, rulings, ui): `just set debt` says what is left to settle.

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
