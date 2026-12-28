// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Power {2}{B}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • You draw five cards and you lose 5 life.
//! • Create an X/X black Demon creature token with flying, where X is the number of cards in your
//! hand.
//! Entwine {4} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;
// Token printings as made by: Promise of Power
static DEMON: CardDef = Token::DemonToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "Create an X/X black Demon creature token with flying, where X is the number of cards in your
/// hand."
static SIZED_DEMON: SizedTokens = SizedTokens {
    player: you(),
    token: &DEMON,
    count: Amount::Fixed(1),
    size: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
};

pub static CARD: CardDef = Printed::PromiseOfPower
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&sequence(&[draw(you(), 5), lose_life(you(), 5)]), &[]),
        Mode::new(&Effect::CreateSizedTokens(&SIZED_DEMON), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{4}"),
        parts: &[],
    }])
    .card()
    .creating(&[&DEMON]);
