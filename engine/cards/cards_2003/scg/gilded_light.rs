// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Light {1}{W}
//! Instant
//!
//! You gain shroud until end of turn. (You can't be the target of spells or abilities.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 152e1aedec64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GildedLight
    .abilities(&[
        Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::SHROUD),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
