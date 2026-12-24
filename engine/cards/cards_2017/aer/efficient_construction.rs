// Generated from the card store by `just card header`: notes go below the end marker.
//! Efficient Construction {3}{U}
//! Enchantment
//!
//! Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 250548c991b7, rulings, ui): `just set debt` says what is left to settle.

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
