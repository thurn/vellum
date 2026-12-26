// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Rain {1}{R}{R}
//! Sorcery
//!
//! Destroy target land. If that land was nonbasic, Molten Rain deals 2 damage to the land's
//! controller.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenRain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
        // Whether the land was nonbasic is asked before it is destroyed: an indestructible
        // one stays, and one that leaves keeps no record of its types.
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ),
            &sequence(&[destroy(target()), deal_damage_to(its_controller(), 2)]),
            &destroy(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAIN: &str = Card::MoltenRain;
    const CITADEL: &str = Card::DarksteelCitadel;
    const DESERT: &str = Card::Wasteland;
    const REKNIT: &str = Card::Reknit;

    const fn raining(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[RAIN])
    }

    pub const SCENARIOS: &[Scenario] = &[
        raining("An indestructible nonbasic land stays and its controller takes 2 damage")
            .interaction(&[CITADEL])
            .battlefield(P1, &[CITADEL])
            .actions(&[
                ME.casts(RAIN),
                ME.targets(CITADEL),
                Resolve,
                THEM.controls(CITADEL, 1),
                THEM.life(18),
            ]),
        raining("A destroyed nonbasic land's controller takes 2 damage")
            .interaction(&[DESERT])
            .battlefield(P1, &[DESERT])
            .actions(&[
                ME.casts(RAIN),
                ME.targets(DESERT),
                Resolve,
                THEM.has(Zone::Graveyard, DESERT, 1),
                THEM.life(18),
            ]),
        raining("A destroyed basic land's controller takes no damage")
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.casts(RAIN),
                ME.targets(Card::Plains),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Plains, 1),
                THEM.life(20),
            ]),
        Scenario::new("A basic land regenerates and its controller takes no damage")
            .interaction(&[REKNIT])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::Plains])
            .hand(P0, &[REKNIT, RAIN])
            .actions(&[
                ME.casts(REKNIT),
                ME.targets(Card::Plains),
                Resolve,
                ME.casts(RAIN),
                ME.targets(Card::Plains),
                Resolve,
                THEM.controls(Card::Plains, 1),
                THEM.tapped(Card::Plains, 1),
                THEM.life(20),
            ]),
    ];
}
