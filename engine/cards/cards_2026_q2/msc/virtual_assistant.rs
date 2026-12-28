// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtual Assistant {1}{U}
//! Artifact Creature — Illusion Advisor, 3/3
//!
//! Defender
//! Whenever you cast a spell using teamwork, create a 1/1 colorless Robot Hero artifact creature
//! token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The card store's record of this token is Iron Man's 2/1, and this card makes a 1/1.
static ROBOT_HERO: CardDef = unprinted_token(
    "Robot Hero Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Robot, Subtype::Hero]),
    Colors::NONE,
    Some((1, 1)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::VirtualAssistant
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::casts_using_teamwork(Players::You, Filter::Any))
            .effect(&create_tokens(you(), &ROBOT_HERO, 1)),
    ])
    .card()
    .creating(&[&ROBOT_HERO]);
