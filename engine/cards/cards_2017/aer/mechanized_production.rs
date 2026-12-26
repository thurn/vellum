// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechanized Production {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant artifact you control
//! At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you
//! control eight or more artifacts with the same name as one another, you win the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechanizedProduction
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&sequence(&[
            create_copy(you(), Objects::AttachedTo),
            if_then(
                Condition::ShareNameAtLeast {
                    among: &permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ])),
                    count: 8,
                },
                &win_game(you()),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::MechanizedProduction;
    const RING: &str = Card::SolRing;
    const FLIER: &str = Card::Ornithopter;
    const LAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the new token is the eighth artifact with that name")
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[AURA])
            .battlefield(
                P0,
                &[
                    LAND, LAND, LAND, LAND, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER,
                ],
            )
            .actions(&[
                ME.casts(AURA),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.controls(FLIER, 7),
                Resolve,
                wins(ME),
            ]),
        Scenario::new(
            "eight artifacts with a different name win even when the enchanted artifact is gone",
        )
        .interaction(&[Card::Disenchant, RING])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[AURA])
        .battlefield(
            P0,
            &[
                LAND, LAND, LAND, LAND, RING, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER,
                FLIER,
            ],
        )
        .battlefield(P1, &[Card::Plains; 2])
        .hand(P1, &[Card::Disenchant])
        .actions(&[
            ME.casts(AURA),
            ME.targets(RING),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            ME.passes(),
            THEM.casts(Card::Disenchant),
            THEM.targets(RING),
            stack(1),
            ME.has(Zone::Graveyard, AURA, 1),
            ME.controls(RING, 0),
            Resolve,
            wins(ME),
        ]),
        Scenario::new("removing just the Aura still copies the enchanted artifact")
            .interaction(&[Card::Disenchant, RING])
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[AURA])
            .battlefield(P0, &[LAND, LAND, LAND, LAND, RING])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P1, &[Card::Disenchant])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(Card::Disenchant),
                THEM.targets(AURA),
                stack(1),
                ME.has(Zone::Graveyard, AURA, 1),
                Resolve,
                ME.controls(RING, 2),
            ]),
        Scenario::new("destroying the Aura and its host together copies the last known artifact")
            .interaction(&[Card::NevinyrralsDisk])
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[AURA])
            .battlefield(P0, &[LAND, LAND, LAND, LAND, FLIER, Card::NevinyrralsDisk])
            .actions(&[
                ME.casts(AURA),
                ME.targets(FLIER),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.activates(Card::NevinyrralsDisk, 1),
                Resolve,
                stack(1),
                ME.has(Zone::Graveyard, AURA, 1),
                ME.has(Zone::Graveyard, FLIER, 1),
                Resolve,
                ME.controls(FLIER, 1),
            ]),
    ];
}
