// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmercreep {4}{B}
//! Creature — Elemental, 3/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Vivid — When this creature enters, each opponent loses X life and you gain X life, where X is
//! the number of colors among permanents you control.
// End of the generated card header.
// Provisional (unread 0e005fa73971, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shimmercreep
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
