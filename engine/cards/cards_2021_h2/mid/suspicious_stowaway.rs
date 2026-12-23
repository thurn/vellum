// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspicious Stowaway {1}{U}
//! Creature — Human Rogue Werewolf, 1/1
//!
//! This creature can't be blocked.
//! Whenever this creature deals combat damage to a player, draw a card, then discard a card.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Seafaring Werewolf
//! Creature — Werewolf, 2/1
//!
//! This creature can't be blocked.
//! Whenever this creature deals combat damage to a player, draw a card.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 2544c66c2057: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SuspiciousStowaway,
    PrintedShape::SuspiciousStowaway,
    &[
        Printed::SuspiciousStowaway.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::daybound(),
        ]),
        Printed::SeafaringWerewolf.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
            Ability::nightbound(),
        ]),
    ],
);
