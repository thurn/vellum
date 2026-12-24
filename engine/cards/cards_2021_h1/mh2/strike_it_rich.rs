// Generated from the card store by `just card header`: notes go below the end marker.
//! Strike It Rich {R}
//! Sorcery
//!
//! Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread e6a9b30b2100, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::StrikeItRich
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &TREASURE, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&TREASURE]);
