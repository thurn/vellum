// Generated from the card store by `just card header`: notes go below the end marker.
//! Trading Post {4}
//! Artifact
//!
//! {1}, {T}, Discard a card: You gain 4 life.
//! {1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token.
//! {1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard to your hand.
//! {1}, {T}, Sacrifice an artifact: Draw a card.
// End of the generated card header.
// Phase draft 906b1abb7cfa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Trading Post
static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::TradingPost
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&gain_life(you(), 4)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&create_tokens(you(), &GOAT, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&GOAT]);
