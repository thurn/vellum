// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet Master, String Puller {2}{R}
//! Legendary Creature — Human Artificer Villain, 2/4
//!
//! Whenever you attack, goad target creature an opponent controls. It can't block this turn. (Until
//! your next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
//! Whenever one or more goaded creatures deal combat damage to one of your opponents, create a
//! Treasure token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const GOADED_DEALS_COMBAT_DAMAGE: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[creature(), Filter::Goaded]),
    Players::EachOpponent,
);

pub static CARD: CardDef = Printed::PuppetMasterStringPuller
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                goad(target()),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&GOADED_DEALS_COMBAT_DAMAGE).effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Two goaded creatures dealing combat damage to the same opponent create one Treasure",
    )
    .seats(3)
    .interaction(&[
        Card::CoerciveImpetus,
        Card::ParasiticImpetus,
        Card::HillGiant,
    ])
    .hand(P0, &[Card::CoerciveImpetus, Card::ParasiticImpetus])
    .battlefield(
        P0,
        &[
            Card::PuppetMasterStringPuller,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
    .library(P0, &[Card::Mountain, Card::Mountain])
    .library(P1, &[Card::Mountain, Card::Mountain])
    .library(P2, &[Card::Mountain, Card::Mountain])
    .actions(&[
        ME.casts(Card::CoerciveImpetus),
        ME.targets(Card::GrizzlyBears),
        Resolve,
        ME.casts(Card::ParasiticImpetus),
        ME.targets(Card::HillGiant),
        Resolve,
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(Card::GrizzlyBears),
        ME.chooses(DecisionKind::TriggerOrder, Card::CoerciveImpetus),
        Resolve,
        Resolve,
        advance_to(2, TurnStep::PostcombatMain),
        ME.controls("Treasure Token", 1),
    ])];
}
