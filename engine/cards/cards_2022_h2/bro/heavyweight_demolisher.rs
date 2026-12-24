// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavyweight Demolisher {7}
//! Artifact Creature — Construct, 8/6
//!
//! Menace
//! At the beginning of your upkeep, tap this creature unless you pay {3}.
//! Unearth {6}{R}{R} ({6}{R}{R}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 023cc9c42824, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::HeavyweightDemolisher
        .keywords(Keywords::MENACE)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&Effect::Tap(this()), you(), mana("{3}"))),
            Ability::unearth(mana("{6}{R}{R}"), 2),
            Ability::unearth_exile(),
        ])
        .card();
