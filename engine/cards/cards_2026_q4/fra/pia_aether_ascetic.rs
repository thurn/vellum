// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia, Aether Ascetic {2}{G}
//! Legendary Creature — Human Druid, 2/2
//!
//! When Pia enters, you may discard a card. If you do, search your library for an enchantment card,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 89f747b868fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiaAetherAscetic
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::Types(Types::ENCHANTMENT),
                Found::RevealToHand,
            ),
        ),
    ]))])
    .card();
