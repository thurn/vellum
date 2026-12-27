// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Elemental {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Whenever an Aura becomes attached to this creature, create two 1/1 green Saproling creature
//! tokens.
// End of the generated card header.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::BrambleElemental
    .abilities(&[Ability::triggered(&Trigger::becomes_attached(
        vellum_card::Subject::A(Filter::Subtype(Subtype::Aura)),
        &Filter::OneOf(&Objects::This),
    ))
    .effect(&create_tokens(you(), &SAPROLING, 2))])
    .card()
    .creating(&[&SAPROLING]);
