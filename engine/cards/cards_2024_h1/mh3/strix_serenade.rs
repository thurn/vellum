// Generated from the card store by `just card header`: notes go below the end marker.
//! Strix Serenade {U}
//! Instant
//!
//! Counter target artifact, creature, or planeswalker spell. Its controller creates a 2/2 blue Bird
//! creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Strix Serenade
static BIRD: CardDef = Token::BirdTokenU22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::StrixSerenade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(controller_of(nth_target(0)), &BIRD, 1),
        ]))])
    .card()
    .creating(&[&BIRD]);
