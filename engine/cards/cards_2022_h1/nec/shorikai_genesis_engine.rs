// Generated from the card store by `just card header`: notes go below the end marker.
//! Shorikai, Genesis Engine {2}{W}{U}
//! Legendary Artifact — Vehicle, 8/8
//!
//! {1}, {T}: Draw two cards, then discard a card. Create a 1/1 colorless Pilot creature token with
//! "This token crews Vehicles as though its power were 2 greater."
//! Crew 8 (Tap any number of creatures you control with total power 8 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CREWING_PILOT;

pub static CARD: CardDef = Printed::ShorikaiGenesisEngine
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 2),
            discard(you(), 1),
            create_tokens(you(), &CREWING_PILOT, 1),
        ])),
        Ability::crew(8),
    ])
    .card()
    .creating(&[&CREWING_PILOT]);
