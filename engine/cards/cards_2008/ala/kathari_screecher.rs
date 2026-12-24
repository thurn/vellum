// Generated from the card store by `just card header`: notes go below the end marker.
//! Kathari Screecher {2}{U}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! Unearth {2}{U} ({2}{U}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 8258ff46edfe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KathariScreecher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::unearth(mana("{2}{U}"), 1),
        Ability::unearth_exile(),
    ])
    .card();
