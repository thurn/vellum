// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Fate {3}
//! Artifact
//!
//! {T}: Manifest a card from your hand. (Put that card onto the battlefield face down as a 2/2
//! creature. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfFate
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        choose_hidden(
            you(),
            hand_of(&you()),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        Effect::manifest(those()),
    ]))])
    .card();
