// Generated from the card store by `just card header`: notes go below the end marker.
//! Counsel of the Soratami {2}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (unread d962968c9fc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CounselOfTheSoratami
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
