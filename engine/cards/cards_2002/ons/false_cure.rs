// Generated from the card store by `just card header`: notes go below the end marker.
//! False Cure {B}{B}
//! Instant
//!
//! Until end of turn, whenever a player gains life, that player loses 2 life for each 1 life they
//! gained.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseCure
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(&Trigger::gains_life(Players::EachPlayer).until(Duration::EndOfTurn))
            .effect(&Effect::LoseLife {
                player: that_player(),
                amount: Amount::Times(2, &Amount::Carried),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Life gained is lost twice over")
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[Card::FalseCure, Card::AngelsMercy])
        .actions(&[
            ME.casts(Card::FalseCure),
            Resolve,
            ME.casts(Card::AngelsMercy),
            Resolve,
            Resolve,
            ME.life(13),
        ])
        .interaction(&["Angel's Mercy"])];
}
