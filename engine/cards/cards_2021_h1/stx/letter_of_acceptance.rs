// Generated from the card store by `just card header`: notes go below the end marker.
//! Letter of Acceptance {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {2}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LetterOfAcceptance
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
