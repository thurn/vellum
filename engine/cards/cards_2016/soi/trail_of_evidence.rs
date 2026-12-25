// Generated from the card store by `just card header`: notes go below the end marker.
//! Trail of Evidence {2}{U}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 8d3482e88e40, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::TrailOfEvidence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
