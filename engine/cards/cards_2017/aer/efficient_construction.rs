// Generated from the card store by `just card header`: notes go below the end marker.
//! Efficient Construction {3}{U}
//! Enchantment
//!
//! Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with
//! flying.
// End of the generated card header.
// Phase draft 250548c991b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Efficient Construction
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EfficientConstruction
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
