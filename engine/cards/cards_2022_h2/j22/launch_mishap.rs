// Generated from the card store by `just card header`: notes go below the end marker.
//! Launch Mishap {2}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell. Create a 1/1 colorless Thopter artifact creature
//! token with flying.
// End of the generated card header.
// Phase draft 35c53194c2c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Launch Mishap
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LaunchMishap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &THOPTER, 1),
        ]))])
    .card()
    .creating(&[&THOPTER]);
