// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Panther {W}
//! Creature — Cat Spirit, 1/2
//!
//! {B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 675c459c1fae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwilightPanther
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
