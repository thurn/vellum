// Generated from the card store by `just card header`: notes go below the end marker.
//! Prodigy's Prototype {1}{W}{U}
//! Artifact — Vehicle, 3/4
//!
//! Whenever one or more Vehicles you control attack, create a 1/1 colorless Pilot creature token
//! with "This token crews Vehicles as though its power were 2 greater."
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CREWING_PILOT;

pub static CARD: CardDef = Printed::ProdigysPrototype
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Vehicle),
            Declared::ANY,
        ))
        .effect(&create_tokens(you(), &CREWING_PILOT, 1)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&CREWING_PILOT]);
