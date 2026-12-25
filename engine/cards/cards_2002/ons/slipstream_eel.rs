// Generated from the card store by `just card header`: notes go below the end marker.
//! Slipstream Eel {5}{U}{U}
//! Creature — Fish Beast, 6/6
//!
//! This creature can't attack unless defending player controls an Island.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 22eb769cf9f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipstreamEel
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::cycling(mana("{1}{U}")),
    ])
    .card();
