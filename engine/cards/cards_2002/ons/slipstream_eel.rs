// Generated from the card store by `just card header`: notes go below the end marker.
//! Slipstream Eel {5}{U}{U}
//! Creature — Fish Beast, 6/6
//!
//! This creature can't attack unless defending player controls an Island.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3a4b68c44b17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipstreamEel
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::cycling(mana("{1}{U}")),
    ])
    .card();
