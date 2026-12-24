// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Arts {2}{R}
//! Creature — Dragon Noble, 3/1
//!
//! When this creature enters or dies, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread d4644c648f22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
static JOINED_EFFECT_0: Effect = create_tokens(you(), &TREASURE, 1);

pub static CARD: CardDef = Printed::PatronOfTheArts
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&TREASURE]);
