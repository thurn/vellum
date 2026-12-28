// Generated from the card store by `just card header`: notes go below the end marker.
//! Lulu, Stern Guardian {2}{U}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Whenever an opponent attacks you, choose target creature attacking you. Put a stun counter on
//! that creature.
//! {3}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AN_OPPONENT_ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachOpponent, Filter::Any, Declared::ANY.at_you());

pub static CARD: CardDef = Printed::LuluSternGuardian
    .abilities(&[
        Ability::triggered(&AN_OPPONENT_ATTACKS_YOU)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::AttackingPlayer(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Stun, 1)),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&Effect::Proliferate),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const LULU: &str = Card::LuluSternGuardian;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only a creature that attacks you may get the stun counter")
            .seats(3)
            .battlefield(P0, &[LULU])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::GreenCreature, Prop::GreenWhiteCreature],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .library(P2, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                at(THEM, ME),
                THEM.attacks_with(Prop::GreenCreature),
                at(THEM, ME),
                THEM.attacks_with(Prop::GreenWhiteCreature),
                at(THEM, Player(P2)),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::GreenCreature),
                stack(1),
                Resolve,
                THEM.counters(Prop::GreenCreature, CounterKind::Stun, 1),
                THEM.counters(Prop::Vanilla, CounterKind::Stun, 0),
            ]),
        Scenario::new("An attack on another player alone does not trigger Lulu")
            .seats(3)
            .battlefield(P0, &[LULU])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .library(P2, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                at(THEM, Player(P2)),
                stack(0),
            ]),
    ];
}
