// Generated from the card store by `just card header`: notes go below the end marker.
//! Caesar, Legion's Emperor {1}{R}{W}{B}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Whenever you attack, you may sacrifice another creature. When you do, choose two —
//! • Create two 1/1 red and white Soldier creature tokens with haste that are tapped and attacking.
//! • You draw a card and you lose 1 life.
//! • Caesar deals damage equal to the number of creature tokens you control to target opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierTokenWr.keywords(Keywords::HASTE).card();

static MODES: Modal = Modal::choose(
    ModeCount::exactly(2),
    &[
        Mode::new(
            &create_attacking_tokens(Players::You, &SOLDIER, 2, Players::EachOpponent),
            &[],
        ),
        Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Token,
                    yours(),
                ]))),
            },
            &[TargetSpec::opponent()],
        ),
    ],
);

pub static CARD: CardDef = Printed::CaesarLegionsEmperor
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&MODES),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAESAR: &str = Card::CaesarLegionsEmperor;
    const BEARS: &str = Card::GrizzlyBears;
    const SOLDIER: &str = "Soldier Token";

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The damage counts the Soldiers that the first mode has just created.
        Scenario::new("Caesar, Legion's Emperor counts the new Soldiers as it deals damage")
            .battlefield(P0, &[CAESAR, BEARS])
            .library(P0, &[Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAESAR),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                mode(0),
                mode(2),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.attacking(SOLDIER, 2),
                ME.tapped(SOLDIER, 2),
                THEM.life(18),
            ]),
        Scenario::new("Caesar, Legion's Emperor damages only the chosen opponent of two")
            .seats(3)
            .battlefield(P0, &[CAESAR, BEARS])
            .library(P0, &[Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAESAR),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                mode(0),
                mode(2),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                // Caesar and the two Soldiers have dealt their combat damage to P1.
                THEM.life(14),
                Player(P2).life(18),
            ]),
    ];
}
