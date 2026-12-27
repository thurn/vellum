// Generated from the card store by `just card header`: notes go below the end marker.
//! Clone Shell {5}
//! Artifact Creature — Shapeshifter, 2/2
//!
//! Imprint — When this creature enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom of your library in any order.
//! When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the
//! battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloneShell
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::FaceDown(1),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        })
        .imprint(),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            Effect::TurnFaceUp(exiled_with_this()),
            put_onto_battlefield(&onto_battlefield_under(
                matching(&exiled_with_this(), creature()),
                you(),
            )),
        ])),
    ])
    .card();
