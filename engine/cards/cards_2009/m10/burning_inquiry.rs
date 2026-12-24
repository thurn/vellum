// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Inquiry {R}
//! Sorcery
//!
//! Each player draws three cards, then discards three cards at random.
// End of the generated card header.
// Phase draft 04830acb414f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningInquiry
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(each_player(), 3),
        discard_at_random(each_player(), Amount::Fixed(3)),
    ]))])
    .card();
