// Generated from the card store by `just card header`: notes go below the end marker.
//! Nuka-Cola Vending Machine {3}
//! Artifact
//!
//! {1}, {T}: Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain
//! 3 life.")
//! Whenever you sacrifice a Food, create a tapped Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, TREASURE};

pub static CARD: CardDef = Printed::NukaColaVendingMachine
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &FOOD,
            1,
        )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&FOOD, &TREASURE]);
