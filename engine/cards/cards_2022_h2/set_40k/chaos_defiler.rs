// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Defiler {3}{B}{R}
//! Artifact Creature — Demon Construct, 5/4
//!
//! Trample
//! Battle Cannon — When this creature enters or dies, for each opponent, choose a nonland permanent
//! that player controls. Destroy one of them chosen at random.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Battle Cannon".
static BATTLE_CANNON: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
        players: Players::EachOpponent,
        among: nonland(),
        prompt: Prompt::new(Purpose::Choose).most(1),
    }),
    // An indestructible permanent is never the one picked (ruling of 2022-10-07).
    choose_at_random(Objects::Matching(
        &those(),
        Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
    )),
    destroy(those()),
]);

pub static CARD: CardDef = Printed::ChaosDefiler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&BATTLE_CANNON),
        Ability::triggered(&Trigger::DIES)
            .effect(&BATTLE_CANNON)
            .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Battle Cannon")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEFILER: &str = Card::ChaosDefiler;
    const BEARS: &str = Card::GrizzlyBears;
    const MYR: &str = Card::DarksteelMyr;
    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the one nonland permanent an opponent has is destroyed")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, LANDS)
            .hand(P0, &[DEFILER])
            .battlefield(P1, &[BEARS, Card::Island])
            .actions(&[
                ME.casts(DEFILER),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("an indestructible permanent is left, and nothing is destroyed")
            .interaction(&[MYR])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, LANDS)
            .hand(P0, &[DEFILER])
            .battlefield(P1, &[MYR, Card::Island])
            .actions(&[
                ME.casts(DEFILER),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, MYR, 0),
            ]),
    ];
}
