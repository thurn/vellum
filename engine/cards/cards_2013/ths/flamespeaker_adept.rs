// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamespeaker Adept {2}{R}
//! Creature — Human Shaman, 2/3
//!
//! Whenever you scry, this creature gets +2/+0 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft c85311c875e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamespeakerAdept
    .abilities(&[
        Ability::triggered(&Trigger::scries(Players::You)).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
