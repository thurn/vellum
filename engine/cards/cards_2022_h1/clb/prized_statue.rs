// Generated from the card store by `just card header`: notes go below the end marker.
//! Prized Statue {2}
//! Artifact
//!
//! When this artifact enters or is put into a graveyard from the battlefield, create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 87e003ae6839, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
static JOINED_EFFECT_0: Effect = create_tokens(you(), &TREASURE, 1);

pub static CARD: CardDef = Printed::PrizedStatue
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&TREASURE]);
