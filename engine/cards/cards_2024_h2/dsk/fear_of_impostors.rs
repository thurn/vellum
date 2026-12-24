// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Impostors {1}{U}{U}
//! Enchantment Creature — Nightmare, 3/2
//!
//! Flash
//! When this creature enters, counter target spell. Its controller manifests dread. (That player
//! looks at the top two cards of their library, then puts one onto the battlefield face down as a
//! 2/2 creature and the other into their graveyard. If it's a creature card, it can be turned face
//! up any time for its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfImpostors
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&sequence(&[
        counter(target()),
        manifest_dread(Players::ControllerOf(target())),
    ]))
    .target(&TargetSpec::spell())])
    .card();
