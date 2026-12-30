// Generated from the card store by `just card header`: notes go below the end marker.
//! The Face of Boe {1}{U}{R}{W}
//! Legendary Creature — Alien Advisor, 0/4
//!
//! {T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather
//! than its mana cost. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST: Effect = Effect::MayCast {
    player: Players::You,
    card: cards_in(Zone::Hand, &Players::You, Filter::Any),
    terms: &CastTerms::PLAIN,
    free_below: None,
    copy: false,
    face: CastFace::Up,
    within_x: false,
    any_number: false,
    instead: Some(CastSubstitute::SuspendCost),
};

pub static CARD: CardDef = Printed::TheFaceOfBoe
    .abilities(&[Ability::activated(Cost::TAP).as_a_sorcery().effect(&CAST)])
    .card();
