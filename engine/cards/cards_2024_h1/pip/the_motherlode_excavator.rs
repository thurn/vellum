// Generated from the card store by `just card header`: notes go below the end marker.
//! The Motherlode, Excavator {3}{R}{R}
//! Legendary Artifact Creature — Robot, 5/5
//!
//! When The Motherlode enters, choose target opponent. You get an amount of {E} (energy counters)
//! equal to the number of nonbasic lands that player controls.
//! Whenever The Motherlode attacks, you may pay {E}{E}{E}{E}. When you do, destroy target nonbasic
//! land defending player controls, and creatures that player controls without flying can't block
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures without flying of the player the restriction is for.
const GROUNDED: Governed = Governed::Block(permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
])));

pub static CARD: CardDef = Printed::TheMotherlodeExcavator
    .abilities(&[
        when_enters(&Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Energy,
            count: Amount::Count(&permanents_controlled_by(&target_player(), nonbasic_land())),
        })
        .target(&TargetSpec::opponent()),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 4)],
                ),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(nonbasic_land()).that_player_controls())
            .effect(&sequence(&[
                destroy(target()),
                change_rule(
                    &RuleChange {
                        players: Players::ThatPlayer,
                        what: GROUNDED,
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOTHERLODE: &str = Card::TheMotherlodeExcavator;
    const BEARS: &str = Prop::GreenCreature;
    const NONBASIC: &str = Prop::NonbasicLand;

    const FOUR: &[Counters] = &[Counters {
        kind: CounterKind::Energy,
        count: 4,
    }];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Motherlode gives energy for each nonbasic land of the opponent")
            .hand(P0, &[MOTHERLODE])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[NONBASIC, NONBASIC, Card::Forest])
            .actions(&[
                ME.casts(MOTHERLODE),
                Resolve,
                Resolve,
                ME.player_counters(CounterKind::Energy, 2),
            ]),
        Scenario::new("paying four energy destroys a nonbasic land and grounds its controller")
            .player_counters(P0, FOUR)
            .battlefield(P0, &[MOTHERLODE])
            .battlefield(P1, &[NONBASIC, BEARS])
            .actions(&[
                ME.attacks_with(MOTHERLODE),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.controls(NONBASIC, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.player_counters(CounterKind::Energy, 0),
            ]),
        Scenario::new("with no nonbasic land to target, nothing keeps creatures from blocking")
            .player_counters(P0, FOUR)
            .battlefield(P0, &[MOTHERLODE])
            .battlefield(P1, &[Card::Forest, BEARS])
            .actions(&[
                ME.attacks_with(MOTHERLODE),
                Resolve,
                ME.yes(),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.controls(Card::Forest, 1),
            ]),
        Scenario::new("The Motherlode leaving combat still destroys the defending player's land")
            .interaction(&[Card::Murder])
            .player_counters(P0, FOUR)
            .hand(P0, &[Card::Murder])
            .battlefield(P0, &[MOTHERLODE, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[NONBASIC])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(MOTHERLODE),
                ME.casts(Card::Murder),
                ME.yes(),
                Resolve,
                THEM.controls(NONBASIC, 0),
            ]),
    ];
}
