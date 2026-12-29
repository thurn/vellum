// Generated from the card store by `just card header`: notes go below the end marker.
//! Twins of Discord {7}
//! Creature — Eldrazi, 8/6
//!
//! Whenever you attack, choose odd or even. Creatures with mana value of that quality can't block
//! this turn. (Zero is even.)
//! Each other colorless creature you control has bloodthirst 2. (If an opponent was dealt damage
//! this turn, that creature enters with two additional +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_BLOCK_CHOSEN_PARITY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::Parity),
    ]))),
    when: When::Never,
};

static COLORLESS_CREATURES: Filter =
    Filter::All(&[Filter::Colorless, Filter::Types(Types::CREATURE), yours()]);

pub static CARD: CardDef = Printed::TwinsOfDiscord
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            choose_value(you(), ChosenKind::Parity),
            change_rule(&CANT_BLOCK_CHOSEN_PARITY, Duration::EndOfTurn),
        ])),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &COLORLESS_CREATURES,
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::DealtDamageThisTurn(Players::EachOpponent)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWINS: &str = Card::TwinsOfDiscord;
    const ORNITHOPTER: &str = Card::Ornithopter;
    const LIONS: &str = Card::SavannahLions;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Choosing even stops 0-MV and 2-MV creatures from blocking while 1-MV can block")
            .interaction(&[LIONS])
            .battlefield(P0, &[TWINS])
            .battlefield(P1, &[ORNITHOPTER, LIONS, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TWINS),
                Resolve,
                ME.chooses_named("Even"),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, LIONS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("Choosing odd stops 1-MV creatures from blocking while 0-MV and 2-MV can block")
            .interaction(&[LIONS])
            .battlefield(P0, &[TWINS])
            .battlefield(P1, &[ORNITHOPTER, LIONS, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TWINS),
                Resolve,
                ME.chooses_named("Odd"),
                THEM.deciding(DecisionKind::Blocker, 3),
                THEM.chooses(DecisionKind::Blocker, ORNITHOPTER),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("Bloodthirst 2 gives counters to other colorless creatures only, not colored ones or itself")
            .interaction(&[BOLT, LIONS])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[BOLT, TWINS, ORNITHOPTER, LIONS])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.casts(TWINS),
                Resolve,
                ME.counters(TWINS, CounterKind::PlusOne, 0),
                ME.casts(ORNITHOPTER),
                Resolve,
                ME.counters(ORNITHOPTER, CounterKind::PlusOne, 2),
                ME.casts(LIONS),
                Resolve,
                ME.counters(LIONS, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Bloodthirst 2 gives no counters when no opponent was dealt damage this turn")
            .battlefield(P0, &[TWINS])
            .hand(P0, &[ORNITHOPTER])
            .actions(&[
                ME.casts(ORNITHOPTER),
                Resolve,
                ME.counters(ORNITHOPTER, CounterKind::PlusOne, 0),
            ]),
    ];
}
