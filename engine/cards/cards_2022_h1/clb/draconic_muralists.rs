// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Muralists {3}{G}
//! Creature — Dragon Bard, 4/3
//!
//! When this creature dies, you may search your library for a Dragon card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 92f5fe943911, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconicMuralists
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Dragon), Found::RevealToHand),
    ))])
    .card();
