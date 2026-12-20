// Generated from the card store by `just card header`: notes go below the end marker.
//! Coat with Venom {B}
//! Instant
//!
//! Target creature gets +1/+2 and gains deathtouch until end of turn. (Any amount of damage it
//! deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft baf564ec9511: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoatWithVenom
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
