// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsessive Astronomer {1}{R}
//! Creature — Human Wizard, 2/2
//!
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, discard up to two cards, then draw that many
//! cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsessiveAstronomer
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .card();
