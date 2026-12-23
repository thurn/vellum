// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Vampire {4}{B}{B}
//! Creature — Vampire Skeleton, 3/3
//!
//! Flying
//! When this creature enters, create two 1/1 black Bat creature tokens with flying.
//! {3}{B}{B}, Sacrifice a Bat: Create two 1/1 black Bat creature tokens with flying.
//! Sacrifice a Bat: Regenerate this creature.
// End of the generated card header.
// Phase draft 17267675c2a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Skeletal Vampire
static BAT: CardDef = Token::BatTokenB11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SkeletalVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &BAT, 2)),
        Ability::activated(Cost::of(
            mana("{3}{B}{B}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Bat))],
        ))
        .effect(&create_tokens(you(), &BAT, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Bat,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card()
    .creating(&[&BAT]);
