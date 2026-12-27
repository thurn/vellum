// Generated from the card store by `just card header`: notes go below the end marker.
//! Kederekt Leviathan {6}{U}{U}
//! Creature — Leviathan, 5/5
//!
//! When this creature enters, return all other nonland permanents to their owners' hands.
//! Unearth {6}{U} ({6}{U}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 659f853c6166, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KederektLeviathan
    .abilities(&[
        when_enters(&return_to_hand(Objects::Other(&permanents(Filter::Not(
            &Filter::Types(Types::LAND),
        ))))),
        Ability::unearth(mana("{6}{U}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
