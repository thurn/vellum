// Generated from the card store by `just card header`: notes go below the end marker.
//! Children of Korlis {W}
//! Creature — Human Rebel Cleric, 1/1
//!
//! Sacrifice this creature: You gain life equal to the life you've lost this turn. (Damage causes
//! loss of life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildrenOfKorlis
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
        }),
    ])
    .card();
