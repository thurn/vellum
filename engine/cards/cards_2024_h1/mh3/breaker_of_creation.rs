// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaker of Creation {6}{C}{C}
//! Creature — Eldrazi, 8/4
//!
//! When you cast this spell, you gain 1 life for each colorless permanent you control.
//! Hexproof from each color
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakerOfCreation
    .keywords(Keywords::hexproof_from(Colors(0x1f)))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[yours(), Filter::Colorless]))),
            }),
        Ability::annihilator(2),
    ])
    .card();
