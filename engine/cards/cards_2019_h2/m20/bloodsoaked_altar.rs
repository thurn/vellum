// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsoaked Altar {4}{B}{B}
//! Artifact
//!
//! {T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black Demon creature token
//! with flying. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5cac41f93724, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bloodsoaked Altar
static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BloodsoakedAltar
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Life(2),
        CostPart::discard(Filter::Any),
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .as_a_sorcery()
    .effect(&create_tokens(you(), &DEMON, 1))])
    .card()
    .creating(&[&DEMON]);
