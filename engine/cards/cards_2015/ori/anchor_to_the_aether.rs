// Generated from the card store by `just card header`: notes go below the end marker.
//! Anchor to the Aether {2}{U}
//! Sorcery
//!
//! Put target creature on top of its owner's library. Scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 76f482973c0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnchorToTheAether
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            scry(you(), 1),
        ]))])
    .card();
