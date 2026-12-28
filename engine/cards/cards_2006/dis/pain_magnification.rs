// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain Magnification {1}{B}{R}
//! Enchantment
//!
//! Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainMagnification
    .abilities(&[Ability::triggered(
        &const {
            Trigger::deals_at_least_to_player(vellum_card::Subject::A(Filter::Any), 3)
                .whose(Players::EachOpponent)
        },
    )
    .effect(&discard(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PAIN: &str = Card::PainMagnification;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pain Magnification triggers on 3 damage from a spell")
                .interaction(&[BOLT])
                .battlefield(P0, &[PAIN, Card::Mountain])
                .hand(P0, &[BOLT])
                .hand(P1, &[Card::Forest])
                .library(P0, &[Card::Forest; 2])
                .library(P1, &[Card::Forest; 2])
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    THEM.life(17),
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                ]),
        ];
}
