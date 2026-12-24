// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanted Scoundrels {1}{B}
//! Creature — Human Pirate, 4/3
//!
//! When this creature dies, target opponent creates two Treasure tokens. (They're artifacts with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 0b601cc0aff5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WantedScoundrels
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(
            Players::Target(SpecIx::new(0)),
            &TREASURE,
            2,
        ))])
    .card()
    .creating(&[&TREASURE]);
