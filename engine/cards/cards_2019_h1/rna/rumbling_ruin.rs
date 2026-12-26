// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Ruin {5}{R}
//! Creature — Elemental, 6/6
//!
//! When this creature enters, count the number of +1/+1 counters on creatures you control.
//! Creatures your opponents control with power less than or equal to that number can't block this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTERS: Amount = Amount::Counters(
    permanents(Filter::All(&[creature(), yours()])),
    CounterKind::PlusOne,
);

pub static CARD: CardDef = Printed::RumblingRuin
    .abilities(&[when_enters(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(
                    Stat::Power,
                    Comparison::AtMost,
                    StatValue::Amount(&COUNTERS),
                ),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LANDS: &[&str] = &[Card::Mountain; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only an opponent's creature with more power than the count can block")
            .hand(P0, &[Card::RumblingRuin])
            .battlefield(P0, LANDS)
            .permanents(
                P0,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::RumblingRuin),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                // Done and the creature with power 3.
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
            ]),
        Scenario::new("the count stays as it was once the counted creature has left")
            .hand(P0, &[Card::RumblingRuin])
            .battlefield(P0, LANDS)
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 2),
                    Permanent::new(Prop::GreenWhiteCreature),
                ],
            )
            .hand(P1, &[Prop::Removal])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .actions(&[
                ME.casts(Card::RumblingRuin),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::GreenCreature),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
