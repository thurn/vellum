// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Trespass {8}{U}{U}{U}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Take an extra turn after this one. Exile Temporal Trespass.
// End of the generated card header.
// Provisional (unread 47e2fea6e121, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalTrespass
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell().effect(&sequence(&[extra_turn(you()), exile(this())]))])
    .card();
