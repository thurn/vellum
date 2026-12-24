// Generated from the card store by `just card header`: notes go below the end marker.
//! Young Red Dragon {3}{R}
//! Creature — Dragon, 3/2
//!
//! Flying
//! This creature can't block.
//!
//! Bathe in Gold {1}{R}
//! Instant — Adventure
//!
//! Create a Treasure token. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 7b64b1935599, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = card_with_shape(
    Card::YoungRedDragon,
    PrintedShape::YoungRedDragon,
    &[
        Printed::YoungRedDragon
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Block(Objects::This),
                when: When::Never,
            })]),
        Printed::BatheInGold.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        ))]),
    ],
)
.creating(&[&TREASURE]);
