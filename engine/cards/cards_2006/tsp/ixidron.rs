// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixidron {3}{U}{U}
//! Creature — Illusion, */*
//!
//! As this creature enters, turn all other nontoken creatures face down. (They're 2/2 creatures.)
//! Ixidron's power and toughness are each equal to the number of face-down creatures on the
//! battlefield.
// End of the generated card header.

use crate::prelude::*;

/// "The number of face-down creatures on the battlefield", whoever controls them.
const FACE_DOWN_CREATURES: Amount =
    Amount::Count(&permanents(Filter::All(&[creature(), Filter::FaceDown])));

pub static CARD: CardDef = Printed::Ixidron
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Also)).effect(&turn_face_down(
            Objects::Other(&permanents(Filter::All(&[creature(), nontoken()]))),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&FACE_DOWN_CREATURES, &FACE_DOWN_CREATURES)],
        }),
    ])
    .card();
