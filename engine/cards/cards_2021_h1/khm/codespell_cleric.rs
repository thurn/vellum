// Generated from the card store by `just card header`: notes go below the end marker.
//! Codespell Cleric {W}
//! Creature — Human Cleric, 1/1
//!
//! Vigilance
//! When this creature enters, if it was the second spell you cast this turn, put a +1/+1 counter on
//! target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It was the second spell you cast this turn", asked as it is cast, when the count of that turn
/// has just taken it in.
const SECOND_SPELL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::CodespellCleric
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&add_counters(target(), CounterKind::PlusOne, 1))
            .target(&TargetSpec::creature())
            .only_if(&Condition::AsCast(&SECOND_SPELL)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRST: &str = Prop::ColorlessCreature;
    const THIRD: &str = Prop::FlashCreature;

    /// The Cleric was the second spell of the turn, whatever is cast before it resolves.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("codespell cleric cast as the second spell gets its counter")
            .interaction(&["Darksteel Relic"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Plains"])
            .hand(P0, &["Darksteel Relic", "Codespell Cleric"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Darksteel Relic"),
                Action::pass(P0),
                Action::cast(P0, "Codespell Cleric"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Codespell Cleric",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new(
            "a third spell cast in response doesn't change that the Cleric was the second",
        )
        .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[FIRST, Card::CodespellCleric, THIRD])
        .actions(&[
            ME.casts(FIRST),
            Resolve,
            ME.casts(Card::CodespellCleric),
            ME.casts(THIRD),
            Resolve,
            Resolve,
            ME.targets(Card::CodespellCleric),
            Resolve,
            ME.pt(Card::CodespellCleric, 2, 2),
        ]),
    ];
}
