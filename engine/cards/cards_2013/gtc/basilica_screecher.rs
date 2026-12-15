// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Screecher {1}{B}
//! Creature — Bat, 1/2
//!
//! Flying
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasilicaScreecher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::EXTORT])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCREECHER: &str = Card::BasilicaScreecher;

    pub const SCENARIOS: &[Scenario] = &[
        // Extort triggers when Lightning Bolt is cast and resolves before the Bolt.
        Scenario::new("Basilica Screecher extorts as Lightning Bolt is cast")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SCREECHER, Card::Mountain, Card::Swamp])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.life(19),
                ME.life(21),
                Resolve,
                THEM.life(16),
            ]),
        // With life gain prohibited, an incorrect loss by the caster cannot be offset.
        Scenario::new("Basilica Screecher drains only the opponent when nobody can gain life")
            .interaction(&[Card::LightningBolt, Card::RampagingFerocidon])
            .battlefield(P0, &[SCREECHER, Card::Mountain, Card::Swamp])
            .battlefield(P1, &[Card::RampagingFerocidon])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.life(16),
                ME.life(20),
            ]),
        // Two Screechers each trigger extort, and each trigger is paid separately.
        Scenario::new("Two Basilica Screechers trigger extort separately")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    SCREECHER,
                    SCREECHER,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                THEM.life(19),
                ME.life(21),
                Resolve,
                ME.yes(),
                THEM.life(18),
                ME.life(22),
                Resolve,
                THEM.life(15),
            ]),
        // With no mana left after casting Lightning Bolt, extort cannot be paid.
        Scenario::new("Basilica Screecher drains nothing with no mana left")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SCREECHER, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(17),
                ME.life(20),
            ]),
    ];
}
