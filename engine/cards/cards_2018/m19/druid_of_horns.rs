// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of Horns {3}{G}
//! Creature — Human Druid, 2/3
//!
//! Whenever you cast an Aura spell that targets this creature, create a 3/3 green Beast creature
//! token.
// End of the generated card header.
// Provisional (unread 1f713fa09ebc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Druid of Horns
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::DruidOfHorns
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[Filter::Subtype(Subtype::Aura), targets_this()]),
    ))
    .effect(&create_tokens(you(), &BEAST, 1))])
    .card()
    .creating(&[&BEAST]);
