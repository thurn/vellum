// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Houndmaster {R}{W}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, you may search your library for a card named Alpine Watchdog and/or a
//! card named Igneous Cur, reveal them, put them into your hand, then shuffle.
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of other
//! attacking creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineHoundmaster
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::Search {
                player: you(),
                filter: Filter::AnyOf(&[
                    Filter::Named("Alpine Watchdog"),
                    Filter::Named("Igneous Cur"),
                ]),
                count: Amount::Fixed(2),
                found: Found::RevealOneOfEachToHand,
            },
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ])))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Alpine Houndmaster gets +1/+0 for each other attacking creature")
                .interaction(&["Alpine Watchdog", "Igneous Cur"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::AlpineHoundmaster, "Alpine Watchdog", Card::IgneousCur],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::AlpineHoundmaster),
                    Action::choose(P0, DecisionKind::Attacker, "Alpine Watchdog"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::AlpineHoundmaster,
                        token: false,
                        power: 3,
                        toughness: 2,
                    }),
                ]),
        ];
}
