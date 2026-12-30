// Generated from the card store by `just card header`: notes go below the end marker.
//! The War Games {2}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded
//! for as long as this Saga remains on the battlefield.
//! II, III — Put a +1/+1 counter on each Warrior creature.
//! IV — You may exile a nontoken creature you control. When you do, exile all Warriors.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::TheWarGames
    .abilities(&[
        Ability::chapters::<1, 1>().effect(&sequence(&[
            create_tapped_tokens(each_player(), &WARRIOR, 3),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::GoadedMatching(those()),
                    when: When::AsUsual,
                },
                duration: Duration::WhileSource(SourceBound::REMAINS),
            },
        ])),
        Ability::chapters::<2, 3>().effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Warrior),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::chapters::<4, 4>().effect(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    creature_you_control(),
                    Filter::Not(&Filter::Token),
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            reflexive(if_you_do(), 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .effect(&exile(permanents(Filter::Subtype(Subtype::Warrior)))),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARRIOR: &str = "Warrior Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player's Warriors arrive goaded, and are not once the Saga is gone")
            .interaction(&[Card::Disenchant])
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[Card::TheWarGames, Card::Disenchant])
            .battlefield(P0, &[Card::Plains; 6])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::TheWarGames),
                Resolve,
                Resolve,
                ME.controls(WARRIOR, 3),
                THEM.controls(WARRIOR, 3),
                ME.casts(Card::Disenchant),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::DeclareAttackers),
                THEM.attacking(WARRIOR, 0),
            ]),
        Scenario::new("each player's Warriors have to attack while the Saga remains")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[Card::TheWarGames])
            .battlefield(P0, &[Card::Plains; 4])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::TheWarGames),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::DeclareAttackers),
                THEM.attacking(WARRIOR, 3),
                // Yours are goaded too: they attack on your next turn without being asked.
                advance_to(3, TurnStep::DeclareAttackers),
                ME.attacking(WARRIOR, 3),
            ]),
    ];
}
