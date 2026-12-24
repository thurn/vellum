// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Lannery Storm {2}{R}
//! Legendary Creature — Human Pirate, 2/2
//!
//! Haste
//! Whenever Captain Lannery Storm attacks, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Whenever you sacrifice a Treasure, Captain Lannery Storm gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b9dd21a702cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CaptainLanneryStorm
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Treasure)),
                )
            },
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
