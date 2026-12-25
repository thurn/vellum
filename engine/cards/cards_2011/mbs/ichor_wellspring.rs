// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Wellspring {2}
//! Artifact
//!
//! When this artifact enters or is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread 389335e8479a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = draw(you(), 1);

pub static CARD: CardDef = Printed::IchorWellspring
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
