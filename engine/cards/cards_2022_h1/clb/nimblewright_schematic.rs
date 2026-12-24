// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimblewright Schematic {2}
//! Artifact
//!
//! When this artifact enters or is put into a graveyard from the battlefield, create a 1/1
//! colorless Construct artifact creature token.
// End of the generated card header.
// Provisional (unread 39eb34014767, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nimblewright Schematic
static CONSTRUCT: CardDef = Token::ConstructTokenC.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &CONSTRUCT, 1);

pub static CARD: CardDef = Printed::NimblewrightSchematic
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
