// Generated from the card store by `just card header`: notes go below the end marker.
//! Freyalise's Winds {2}{G}{G}
//! Enchantment
//!
//! Whenever a permanent becomes tapped, put a wind counter on it.
//! If a permanent with a wind counter on it would untap during its controller's untap step, remove
//! all wind counters from it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreyalisesWinds
    .abilities(&[
        Ability::triggered(
            &const { Trigger::becomes_tapped(vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&add_counters(that_card(), CounterKind::Wind, 1)),
        Ability::replacing(&Replacement::loses_counters_instead_of_untapping(
            &with_counter(CounterKind::Wind),
            CounterKind::Wind,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINDS: &str = Card::FreyalisesWinds;
    const WIND: CounterKind = CounterKind::Wind;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an attacker gets a wind counter, stays tapped once, and then untaps")
            .battlefield(P0, &[WINDS, Prop::Vanilla])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.counters(Prop::Vanilla, WIND, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, WIND, 0),
                advance_to(5, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("a land tapped for mana gets a wind counter too, whoever controls it")
            .battlefield(P0, &[WINDS])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::LlanowarElves])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .interaction(&[Card::LlanowarElves])
            .actions(&[
                THEM.casts(Card::LlanowarElves),
                Resolve,
                THEM.counters(Card::Forest, WIND, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(Card::Forest, 1),
                THEM.counters(Card::Forest, WIND, 0),
            ]),
        Scenario::new("all of a permanent's wind counters are removed at once")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(WINDS),
                    Permanent::new(Prop::Vanilla).tapped().counters(WIND, 3),
                ],
            )
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, WIND, 0),
            ]),
        // Ruling: "no wind counters will be removed from it because it wouldn't untap."
        Scenario::new("a permanent that doesn't untap anyway keeps its wind counters")
            .interaction(&[Card::BasaltMonolith])
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(WINDS),
                    Permanent::new(Card::BasaltMonolith)
                        .tapped()
                        .counters(WIND, 1),
                ],
            )
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::BasaltMonolith, 1),
                ME.counters(Card::BasaltMonolith, WIND, 1),
            ]),
        Scenario::new("a creature that can't become untapped keeps its wind counters")
            .interaction(&[Card::FrozenInIce])
            .battlefield(
                P0,
                &[
                    WINDS,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::FrozenInIce])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::FrozenInIce),
                Resolve,
                Resolve,
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, WIND, 1),
            ]),
        Scenario::new("an untap by a spell is not replaced")
            .interaction(&[Card::Twiddle])
            .permanents(
                P0,
                &[
                    Permanent::new(WINDS),
                    Permanent::new(Card::Island),
                    Permanent::new(Prop::Vanilla).tapped().counters(WIND, 1),
                ],
            )
            .hand(P0, &[Card::Twiddle])
            .actions(&[
                ME.casts(Card::Twiddle),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.yes(),
                ME.tapped(Prop::Vanilla, 0),
                ME.counters(Prop::Vanilla, WIND, 1),
            ]),
    ];
}
