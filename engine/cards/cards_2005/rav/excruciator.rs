// Generated from the card store by `just card header`: notes go below the end marker.
//! Excruciator {6}{R}{R}
//! Creature — Avatar, 7/7
//!
//! Damage that would be dealt by this creature can't be prevented.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excruciator
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamageBy {
            combat_only: false,
            source: Filter::OneOf(&Objects::This),
        },
        when: When::Never,
    })])
    .card();
