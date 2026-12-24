// Generated from the card store by `just card header`: notes go below the end marker.
//! Mycosynth Wellspring {2}
//! Artifact
//!
//! When this artifact enters or is put into a graveyard from the battlefield, you may search your
//! library for a basic land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 7e1f5711e0f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(
    you(),
    &search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::RevealToHand,
    ),
);

pub static CARD: CardDef = Printed::MycosynthWellspring
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
