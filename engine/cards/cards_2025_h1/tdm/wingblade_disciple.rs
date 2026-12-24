// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingblade Disciple {2}{U}
//! Creature — Human Monk, 2/2
//!
//! Flying
//! Flurry — Whenever you cast your second spell each turn, create a 1/1 white Bird creature token
//! with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WingbladeDisciple
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&create_tokens(you(), &BIRD, 1))])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card()
    .creating(&[&BIRD]);
