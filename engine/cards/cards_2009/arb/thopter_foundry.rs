// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Foundry {W/B}{U}
//! Artifact
//!
//! {1}, Sacrifice a nontoken artifact: Create a 1/1 blue Thopter artifact creature token with
//! flying. You gain 1 life.
// End of the generated card header.
// Provisional (unread d7c7c3b8b4e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thopter Foundry
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ThopterFoundry
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Token),
        ]))],
    ))
    .effect(&sequence(&[
        create_tokens(you(), &THOPTER, 1),
        gain_life(you(), 1),
    ]))])
    .card()
    .creating(&[&THOPTER]);
