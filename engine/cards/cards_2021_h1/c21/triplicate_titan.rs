// Generated from the card store by `just card header`: notes go below the end marker.
//! Triplicate Titan {9}
//! Artifact Creature — Golem, 9/9
//!
//! Flying, vigilance, trample
//! When this creature dies, create a 3/3 colorless Golem artifact creature token with flying, a 3/3
//! colorless Golem artifact creature token with vigilance, and a 3/3 colorless Golem artifact
//! creature token with trample.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Triplicate Titan
static GOLEM: CardDef = Token::GolemTokenC.keywords(Keywords::FLYING).card();
static GOLEM_2: CardDef = unprinted_token(
    "Golem Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Golem]),
    Colors::NONE,
    Some((3, 3)),
)
.keywords(Keywords::VIGILANCE)
.card();
static GOLEM_3: CardDef = unprinted_token(
    "Golem Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Golem]),
    Colors::NONE,
    Some((3, 3)),
)
.keywords(Keywords::TRAMPLE)
.card();

pub static CARD: CardDef = Printed::TriplicateTitan
    .keywords(
        Keywords::FLYING
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_together(
            you(),
            &[(&GOLEM, 1), (&GOLEM_2, 1), (&GOLEM_3, 1)],
        )),
    ])
    .card()
    .creating(&[&GOLEM, &GOLEM_2, &GOLEM_3]);
