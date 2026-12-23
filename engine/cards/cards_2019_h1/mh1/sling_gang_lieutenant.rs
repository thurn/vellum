// Generated from the card store by `just card header`: notes go below the end marker.
//! Sling-Gang Lieutenant {3}{B}
//! Creature — Goblin, 1/1
//!
//! When this creature enters, create two 1/1 red Goblin creature tokens.
//! Sacrifice a Goblin: Target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 52be30ee59bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sling-Gang Lieutenant
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SlingGangLieutenant
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&GOBLIN]);
