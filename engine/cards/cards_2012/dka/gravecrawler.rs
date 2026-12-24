// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravecrawler {B}
//! Creature — Zombie, 2/1
//!
//! This creature can't block.
//! You may cast this card from your graveyard as long as you control a Zombie.
// End of the generated card header.
// Provisional (unread 3addf191261e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravecrawler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
