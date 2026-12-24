// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Flitter {3}{B}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature enters, create two 1/1 black Goblin Rogue creature tokens.
//! Sacrifice a Goblin: This creature has base power and toughness 3/3 until end of turn.
// End of the generated card header.
// Phase draft de6f41c22df4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Marsh Flitter
static GOBLIN_ROGUE: CardDef = Token::GoblinRogueToken.card();

pub static CARD: CardDef = Printed::MarshFlitter
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN_ROGUE, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(3),
                &Amount::Fixed(3),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&GOBLIN_ROGUE]);
