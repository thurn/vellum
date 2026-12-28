// Generated from the card store by `just card header`: notes go below the end marker.
//! T'Pring, Never Parted {3}{G}{U}
//! Legendary Creature — Vulcan Citizen, 3/3
//!
//! Kal-if-fee — When T'Pring enters, choose another target creature you control and target creature
//! an opponent controls. You may have the chosen creatures fight each other. Whenever a creature
//! that fought this way dies this turn, you draw a card.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

// A delayed trigger carries one object, so each creature that fought is watched by its own. The
// watches are set as the creatures fight, because a fight that deals no damage is still a fight.
const WATCH_AND_FIGHT: Effect = sequence(&[
    delay_with(1, target()),
    delay_with(1, nth_target(1)),
    fight(target(), nth_target(1)),
]);

// With either target gone, neither creature fights.
const BOTH_CAN_FIGHT: Condition = Condition::All(&[
    Condition::Is(target(), Filter::Types(Types::CREATURE)),
    Condition::Is(nth_target(1), Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::TpringNeverParted
    .abilities(&[
        when_enters(&if_then(BOTH_CAN_FIGHT, &may(you(), &WATCH_AND_FIGHT))).targeting(&[
            TargetSpec::permanent(creature_you_control()).other(),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ]),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::Carried(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("T'Pring draws when a creature that fought dies")
            .hand(P0, &[Card::TpringNeverParted])
            .battlefield(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.casts(Card::TpringNeverParted),
                Resolve,
                Resolve,
                ME.yes(),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        Scenario::new("T'Pring's creatures do not fight with one of them gone")
            .hand(P0, &[Card::TpringNeverParted])
            .hand(P1, &[Prop::Removal])
            .battlefield(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(Card::TpringNeverParted),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::GreenWhiteCreature),
                Resolve,
                ME.has(Zone::Hand, Prop::GreenWhiteCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
