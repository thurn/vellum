// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromgald Cabal {1}{B}{B}
//! Creature — Human Knight, 2/2
//!
//! {T}, Pay 1 life: Counter target white spell.
// End of the generated card header.
// Provisional (unread 9319559c8cfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromgaldCabal
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Colors(Colors::WHITE),
            ))
            .effect(&counter(target())),
    ])
    .card();
