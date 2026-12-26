// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl Lake Ancient {5}{U}{U}
//! Creature — Leviathan, 6/7
//!
//! Flash
//! This spell can't be countered.
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Return three lands you control to their owner's hand: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PearlLakeAncient
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::prowess(),
        Ability::activated(Cost::part(&CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: land(),
                other: false,
                measure: Measure::Count(3),
            },
        )))
        .effect(&return_to_hand(this())),
    ])
    .card();
