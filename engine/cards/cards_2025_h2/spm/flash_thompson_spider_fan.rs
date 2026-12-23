// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Thompson, Spider-Fan {1}{W}
//! Legendary Creature — Human Citizen, 2/2
//!
//! Flash
//! When Flash Thompson enters, choose one or both —
//! • Heckle — Tap target creature.
//! • Hero Worship — Untap target creature.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashThompsonSpiderFan
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::range(1, 2),
            &[
                Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()])
                    .costed(ManaCost::NONE, Some("Heckle")),
                Mode::new(&Effect::Untap(target()), &[TargetSpec::creature()])
                    .costed(ManaCost::NONE, Some("Hero Worship")),
            ],
        )),
    ])
    .card();
