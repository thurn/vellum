// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Oyster {2}{U}{U}
//! Creature — Oyster, 0/3
//!
//! You may choose not to untap this creature during your untap step.
//! {T}: For as long as this creature remains tapped, target tapped creature doesn't untap during
//! its controller's untap step, and at the beginning of each of your draw steps, put a -1/-1
//! counter on that creature. When this creature leaves the battlefield or becomes untapped, remove
//! all -1/-1 counters from the creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantOyster
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&sequence(&[
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::TAPPED),
                },
                delay_with(2, target()),
                delay_with(3, target()),
            ])),
        Ability::triggered(
            &Trigger::step(TurnStep::Draw, Players::You)
                .until(Duration::WhileSource(SourceBound::TAPPED)),
        )
        .effect(&add_counters(carried_object(), CounterKind::MinusOne, 1)),
        // Each -1/-1 counter goes, also those that something else put there.
        Ability::triggered(&Trigger::NEXT_UNTAPPED_OR_LEFT).effect(&remove_all_counters_of_kind(
            &carried_object(),
            CounterKind::MinusOne,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OYSTER: &str = Card::GiantOyster;
    const GIANT: &str = Card::HillGiant;
    const ISLAND: &str = Card::Island;

    /// P0 has Giant Oyster and P1 a tapped 3/3.
    const fn oyster(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[OYSTER, ISLAND, ISLAND])
            .permanents(P1, &const { [Permanent::new(GIANT).tapped()] })
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6])
    }

    pub const SCENARIOS: &[Scenario] = &[
        oyster("the creature stays tapped and shrinks in each of your draw steps, then recovers")
            .interaction(&[GIANT])
            .actions(&[
                ME.activates(OYSTER, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(GIANT, 1),
                THEM.counters(GIANT, CounterKind::MinusOne, 0),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(OYSTER),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.counters(GIANT, CounterKind::MinusOne, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(GIANT, 1),
                THEM.counters(GIANT, CounterKind::MinusOne, 1),
                advance_to(4, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(OYSTER, 0),
                advance_to(5, TurnStep::PrecombatMain),
                THEM.counters(GIANT, CounterKind::MinusOne, 0),
                advance_to(5, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(6, TurnStep::PrecombatMain),
                THEM.tapped(GIANT, 0),
            ]),
        // The counters that something else put there go too.
        Scenario::new("every -1/-1 counter goes as Giant Oyster leaves the battlefield")
            .interaction(&[GIANT])
            .battlefield(P0, &[OYSTER])
            .permanents(
                P1,
                &[
                    Permanent::new(GIANT)
                        .tapped()
                        .counters(CounterKind::MinusOne, 2),
                    Permanent::new(ISLAND),
                    Permanent::new(ISLAND),
                    Permanent::new(ISLAND),
                ],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(OYSTER, 1),
                Resolve,
                THEM.pt(GIANT, 1, 1),
                ME.passes(),
                THEM.casts(Prop::Removal),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.controls(OYSTER, 0),
                THEM.pt(GIANT, 3, 3),
            ]),
        // CR 611.2b: "If the 'for as long as' duration never starts, the effect does nothing."
        oyster("nothing holds the creature if Giant Oyster was untapped in response")
            .interaction(&[GIANT, Card::Twiddle])
            .hand(P0, &[Card::Twiddle])
            .actions(&[
                ME.activates(OYSTER, 1),
                ME.casts(Card::Twiddle),
                ME.targets(OYSTER),
                Resolve,
                ME.yes(),
                ME.tapped(OYSTER, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(GIANT, 0),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.counters(GIANT, CounterKind::MinusOne, 0),
            ]),
        oyster("the duration is over once Giant Oyster untaps, even if it is tapped again")
            .interaction(&[GIANT, Card::Twiddle])
            .hand(P0, &[Card::Twiddle, Card::Twiddle])
            .actions(&[
                ME.activates(OYSTER, 1),
                Resolve,
                ME.casts(Card::Twiddle),
                ME.targets(OYSTER),
                Resolve,
                ME.yes(),
                stack(1),
                Resolve,
                ME.casts(Card::Twiddle),
                ME.targets(OYSTER),
                Resolve,
                ME.yes(),
                ME.tapped(OYSTER, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(GIANT, 0),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(OYSTER),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.counters(GIANT, CounterKind::MinusOne, 0),
            ]),
    ];
}
