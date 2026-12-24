// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Galleon {4}{U}
//! Creature — Human Pirate, 5/4
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread c88a457dd5cc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredGalleon
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
        },
        when: When::Never,
    })])
    .card();
