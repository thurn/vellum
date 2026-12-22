// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Tutelage {2}{U}
//! Enchantment
//!
//! When this enchantment enters, draw a card, then discard a card.
//! Whenever you draw a card, target opponent mills two cards. (They put the top two cards of their
//! library into their graveyard.)
// End of the generated card header.
// Phase draft 84404a706138: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisTutelage
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::opponent())
            .effect(&mill(target_player(), 2)),
    ])
    .card();
