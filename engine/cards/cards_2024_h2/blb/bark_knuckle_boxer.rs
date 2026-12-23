// Generated from the card store by `just card header`: notes go below the end marker.
//! Bark-Knuckle Boxer {1}{G}
//! Creature — Raccoon Berserker, 3/2
//!
//! Whenever you expend 4, this creature gains indestructible until end of turn. (You expend 4 as
//! you spend your fourth total mana to cast spells during a turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkKnuckleBoxer
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOXER: &str = Card::BarkKnuckleBoxer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bark-Knuckle Boxer gains indestructible until end of turn on expend 4")
            .interaction(&[Card::LightningBolt])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[BOXER, Prop::Vanilla, Card::LightningBolt])
            .hand(P1, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(BOXER),
                stack(1),
                Resolve,
                ME.casts(Prop::Vanilla),
                stack(2),
                Resolve,
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BOXER),
                stack(1),
                Resolve,
                ME.has(Zone::Battlefield, BOXER, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::LightningBolt),
                THEM.targets(BOXER),
                Resolve,
                ME.has(Zone::Graveyard, BOXER, 1),
            ]),
        // Foggy Swamp Hunters's static ability reads a tally, so counting the mana spent
        // makes the layer results stale just as the expend trigger is matched.
        Scenario::new(
            "Bark-Knuckle Boxer sees the fourth mana while a static ability reads a tally",
        )
        .interaction(&[Card::FoggySwampHunters])
        .battlefield(
            P0,
            &[
                BOXER,
                Card::FoggySwampHunters,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::HillGiant])
        .actions(&[ME.casts(Card::HillGiant), stack(2), Resolve, Resolve]),
    ];
}
