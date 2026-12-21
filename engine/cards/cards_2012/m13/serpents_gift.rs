// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent's Gift {2}{G}
//! Instant
//!
//! Target creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature
//! is enough to destroy it.)
// End of the generated card header.
// Phase draft 618a0c77a201: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentsGift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
