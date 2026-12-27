// Generated from the card store by `just card header`: notes go below the end marker.
//! Unblinking Bleb {3}{U}
//! Creature — Illusion, 1/3
//!
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! Whenever this creature or another permanent is turned face up, you may scry 2. (Look at the top
//! two cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (unread 5da60ff17a28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnblinkingBleb
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::TurnedFaceUp,
                vellum_card::Subject::ThisOr(Filter::Any),
            )
        },
    )
    .effect(&may(you(), &scry(you(), 2)))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
