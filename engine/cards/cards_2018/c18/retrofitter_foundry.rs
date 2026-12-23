// Generated from the card store by `just card header`: notes go below the end marker.
//! Retrofitter Foundry {1}
//! Artifact
//!
//! {3}: Untap this artifact.
//! {2}, {T}: Create a 1/1 colorless Servo artifact creature token.
//! {1}, {T}, Sacrifice a Servo: Create a 1/1 colorless Thopter artifact creature token with flying.
//! {T}, Sacrifice a Thopter: Create a 4/4 colorless Construct artifact creature token.
// End of the generated card header.
// Phase draft 6f2baf38f91b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Retrofitter Foundry
static SERVO: CardDef = Token::ServoToken.card();
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();
static CONSTRUCT: CardDef = Token::ConstructTokenC44.card();

pub static CARD: CardDef = Printed::RetrofitterFoundry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::Untap(this())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SERVO,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Servo)),
            ],
        ))
        .effect(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Thopter)),
        ]))
        .effect(&create_tokens(you(), &CONSTRUCT, 1)),
    ])
    .card()
    .creating(&[&SERVO, &THOPTER, &CONSTRUCT]);
