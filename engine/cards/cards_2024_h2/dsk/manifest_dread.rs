// Generated from the card store by `just card header`: notes go below the end marker.
//! Manifest Dread {1}{G}
//! Sorcery
//!
//! Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face
//! down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana
//! cost if it's a creature card.)
// End of the generated card header.
// Provisional (unread 14627e863872, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManifestDread
    .abilities(&[Ability::spell().effect(&manifest_dread(you()))])
    .card();
