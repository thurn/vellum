// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarah Jane Smith {1}{W}
//! Legendary Creature — Human Detective, 2/1
//!
//! Whenever you cast a historic spell, investigate. This ability triggers only once each turn.
//! (Artifacts, legendaries, and Sagas are historic. To investigate, create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (unread bb6395636ddf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::SarahJaneSmith
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .triggers_once_each_turn()
            .effect(&investigate()),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
