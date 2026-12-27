// Generated from the card store by `just card header`: notes go below the end marker.
//! Undying Flames {4}{R}{R}
//! Sorcery
//!
//! Exile cards from the top of your library until you exile a nonland card. Undying Flames deals
//! damage to any target equal to that card's mana value.
//! Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps,
//! copy this spell except for its epic ability. You may choose a new target for the copy.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::UndyingFlames
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&Effect::ExileUntil {
                player: Players::You,
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::ManaValue(those()),
                },
            }),
        Ability::epic(),
    ])
    .card();
