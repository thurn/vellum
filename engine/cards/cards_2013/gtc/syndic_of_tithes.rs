// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndic of Tithes {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyndicOfTithes.abilities(&[Ability::EXTORT]).card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYNDIC: &str = Card::SyndicOfTithes;

    pub const SCENARIOS: &[Scenario] = &[
        // The extort trigger resolves before the spell, and the opponent's 1 life comes back
        // to the Syndic's controller.
        Scenario::new("Syndic of Tithes extorts as Lightning Bolt is cast")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SYNDIC, Card::Mountain, Card::Plains])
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
        // With no mana left after the Bolt, {W/B} can't be paid, and nothing is drained.
        Scenario::new("Syndic of Tithes drains nothing with no mana left")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SYNDIC, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(17),
                ME.life(20),
            ]),
        // Platinum Emperion keeps the opponent's life total from changing, so no life is lost
        // this way and none is gained, though {W/B} is paid.
        Scenario::new("Syndic of Tithes gains nothing when the opponent can't lose life")
            .interaction(&[Card::LightningBolt, Card::PlatinumEmperion])
            .battlefield(P0, &[SYNDIC, Card::Mountain, Card::Plains])
            .battlefield(P1, &[Card::PlatinumEmperion])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Plains, 1),
                THEM.life(20),
                ME.life(20),
            ]),
        // Only opponents lose life: with life gain stopped by Rampaging Ferocidon, the Syndic's
        // controller stays at 20 while the opponent loses 1 to extort and 3 to the Bolt.
        Scenario::new("Syndic of Tithes costs its controller no life when no life can be gained")
            .interaction(&[Card::LightningBolt, Card::RampagingFerocidon])
            .battlefield(P0, &[SYNDIC, Card::Mountain, Card::Plains])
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
        // "Whenever you cast a spell": the opponent's Bolt triggers nothing.
        Scenario::new("The opponent's Lightning Bolt does not trigger extort")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SYNDIC, Card::Plains])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                THEM.life(20),
                ME.tapped(Card::Plains, 0),
            ]),
    ];
}
