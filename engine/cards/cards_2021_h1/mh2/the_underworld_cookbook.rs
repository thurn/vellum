// Generated from the card store by `just card header`: notes go below the end marker.
//! The Underworld Cookbook {1}
//! Artifact — Book
//!
//! {T}, Discard a card: Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {4}, {T}, Sacrifice this artifact: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft e753283038a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TheUnderworldCookbook
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&FOOD]);
