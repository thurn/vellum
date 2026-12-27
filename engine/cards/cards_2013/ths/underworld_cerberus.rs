// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Cerberus {3}{B}{R}
//! Creature — Dog, 6/6
//!
//! This creature can't be blocked except by three or more creatures.
//! Cards in graveyards can't be the targets of spells or abilities.
//! When this creature dies, exile it and each player returns all creature cards from their
//! graveyard to their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderworldCerberus
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetGraveyardCards,
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            return_to_hand(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Types(Types::CREATURE),
            }),
        ])),
    ])
    .card();
