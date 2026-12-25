// Generated from the card store by `just card header`: notes go below the end marker.
//! Mephitic Draught {1}{B}
//! Artifact
//!
//! When this artifact enters or is put into a graveyard from the battlefield, you draw a card and
//! you lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[draw(you(), 1), lose_life(you(), 1)]);

pub static CARD: CardDef = Printed::MephiticDraught
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
