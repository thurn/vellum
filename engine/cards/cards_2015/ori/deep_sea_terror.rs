// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Sea Terror {4}{U}{U}
//! Creature — Serpent, 6/6
//!
//! This creature can't attack unless there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 626b8aa66873, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepSeaTerror
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: None,
        },
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&graveyard_of(&Players::You)),
        Comparison::AtLeast,
        Amount::Fixed(7),
    )))])
    .card();
