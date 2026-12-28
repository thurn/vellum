// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamanoa {R}{G}{W}
//! Creature — Spirit, 2/4
//!
//! Whenever a noncreature source you control deals damage, you gain that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::Tamanoa
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Any,
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tamanoa gains life for damage from a noncreature spell you control")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::Tamanoa, Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    THEM.life(17),
                    ME.life(23),
                ]),
        ];
}
