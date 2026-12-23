// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempting Witch {2}{B}
//! Creature — Human Warlock, 1/3
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {2}, {T}, Sacrifice a Food: Target player loses 3 life.
// End of the generated card header.
// Phase draft b2bb0355f8cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TemptingWitch
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Food)),
            ],
        ))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 3)),
    ])
    .card()
    .creating(&[&FOOD]);
