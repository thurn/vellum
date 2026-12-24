// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Plunderer {3}{B}
//! Creature — Human Pirate, 1/4
//!
//! Whenever another creature you control dies, create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 61323bbd0403, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PitilessPlunderer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
