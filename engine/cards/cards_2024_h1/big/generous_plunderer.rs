// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Plunderer {1}{R}
//! Creature — Human Rogue, 2/2
//!
//! Menace
//! At the beginning of your upkeep, you may create a Treasure token. When you do, target opponent
//! creates a tapped Treasure token.
//! Whenever this creature attacks, it deals damage to defending player equal to the number of
//! artifacts they control.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GenerousPlunderer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &create_tokens(you(), &TREASURE, 1)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::opponent())
            .effect(&create_tapped_tokens(target_player(), &TREASURE, 1)),
        whenever_attacks(&Effect::DealDamage {
            to: Recipients::Players(Players::DefendingPlayer),
            amount: Amount::Count(&permanents_controlled_by(
                &defending_player(),
                Filter::Types(Types::ARTIFACT),
            )),
        }),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const PLUNDERER: &str = Card::GenerousPlunderer;
    const MAGDA: &str = Card::MagdaTheHoardmaster;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Generous Plunderer upkeep yes gives you an untapped Treasure and opponent a tapped one")
            .battlefield(P0, &[PLUNDERER])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(TREASURE_TOKEN, 1),
                ME.tapped(TREASURE_TOKEN, 0),
                Resolve,
                THEM.controls(TREASURE_TOKEN, 1),
                THEM.tapped(TREASURE_TOKEN, 1),
            ]),
        setup("Generous Plunderer upkeep no gives nobody a Treasure")
            .battlefield(P0, &[PLUNDERER])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                stack(0),
                ME.controls(TREASURE_TOKEN, 0),
                THEM.controls(TREASURE_TOKEN, 0),
            ]),
        setup("Generous Plunderer upkeep trigger only fires on your upkeep")
            .at(2, P1, TurnStep::Upkeep)
            .battlefield(P0, &[PLUNDERER])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                stack(0),
                ME.controls(TREASURE_TOKEN, 0),
                THEM.controls(TREASURE_TOKEN, 0),
            ]),
        setup("Generous Plunderer attacking deals damage equal to defending player's artifacts")
            .battlefield(P0, &[PLUNDERER])
            .battlefield(P1, &[Prop::Artifact, Prop::Artifact])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PLUNDERER),
                Resolve,
                THEM.life(18),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(16),
            ]),
        setup("Generous Plunderer reflexive trigger targeting an opponent commits a crime with Magda")
            .interaction(&[MAGDA])
            .battlefield(P0, &[PLUNDERER, MAGDA])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                stack(2),
                Resolve,
                ME.controls(TREASURE_TOKEN, 2),
                ME.tapped(TREASURE_TOKEN, 1),
                Resolve,
                THEM.controls(TREASURE_TOKEN, 1),
                THEM.tapped(TREASURE_TOKEN, 1),
            ]),
        setup("Opponent's tapped Treasure from Generous Plunderer cannot pay for mana until it untaps")
            .battlefield(P0, &[PLUNDERER])
            .hand(P1, &[Prop::Artifact])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.tapped(TREASURE_TOKEN, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(TREASURE_TOKEN, 0),
                THEM.casts(Prop::Artifact),
                Resolve,
                THEM.controls(TREASURE_TOKEN, 0),
                THEM.controls(Prop::Artifact, 1),
            ]),
    ];
}
