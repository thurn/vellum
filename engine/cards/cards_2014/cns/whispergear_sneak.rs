// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispergear Sneak {1}
//! Artifact Creature — Construct, 1/1
//!
//! Draft this card face up.
//! During the draft, you may turn this card face down. If you do, look at any unopened booster pack
//! in the draft or any booster pack not being looked at by another player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispergearSneak
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::TurnDownToLookAtPack),
    ])
    .card();
