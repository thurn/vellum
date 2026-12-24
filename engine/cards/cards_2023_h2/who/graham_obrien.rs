// Generated from the card store by `just card header`: notes go below the end marker.
//! Graham O'Brien {1}{G}
//! Legendary Creature — Human Pilot, 2/2
//!
//! Paradox — Whenever you cast a spell from anywhere other than your hand, create a Food token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (unread 83d6e57db1c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GrahamObrien
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "Paradox")])
    .card()
    .creating(&[&FOOD]);
