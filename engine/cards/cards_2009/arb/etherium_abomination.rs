// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Abomination {3}{U}{B}
//! Artifact Creature — Horror, 4/3
//!
//! Unearth {1}{U}{B} ({1}{U}{B}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 30a5201b1047, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumAbomination
    .abilities(&[
        Ability::unearth(mana("{1}{U}{B}"), 1),
        Ability::unearth_exile(),
    ])
    .card();
