// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweettooth Witch {2}{B}
//! Creature — Human Warlock, 3/2
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {2}, Sacrifice a Food: Target player loses 2 life.
// End of the generated card header.
// Phase draft a898fc944ae1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::SweettoothWitch
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 2)),
    ])
    .card()
    .creating(&[&FOOD]);
