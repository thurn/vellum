// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of Loss {3}{B}{B}
//! Sorcery
//!
//! Choose up to five {P} worth of modes. You may choose the same mode more than once.
//! {P} — Each player sacrifices a creature of their choice.
//! {P}{P} — Draw a card for each creature that died under your control this turn.
//! {P}{P}{P} — Each opponent loses X life, where X is the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose(
    ModeCount::pawprints(5),
    &[
        Mode::new(&sacrifice_chosen(each_player(), creature(), 1), &[]).pawprints(1),
        Mode::new(
            &Effect::Draw {
                player: you(),
                count: Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
            },
            &[],
        )
        .pawprints(2),
        Mode::new(
            &Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature())),
            },
            &[],
        )
        .pawprints(3),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::SeasonOfLoss
    .abilities(&[Ability::modal(&MODAL)])
    .card();
