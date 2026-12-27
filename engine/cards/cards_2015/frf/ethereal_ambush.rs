// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Ambush {3}{G}{U}
//! Instant
//!
//! Manifest the top two cards of your library. (To manifest a card, put it onto the battlefield
//! face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature
//! card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealAmbush
    .abilities(&[Ability::spell().effect(&Effect::manifest_top(&Players::You, 2))])
    .card();
