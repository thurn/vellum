// Generated from the card store by `just card header`: notes go below the end marker.
//! Storyweave {2}{G}
//! Instant
//!
//! Choose one —
//! • Put two +1/+1 counters on target creature you control.
//! • Put two lore counters on target Saga you control. The next time one or more enchantment
//! creatures you control enter this turn, each enters with two additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTMENT_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    creature(),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::Storyweave
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::Lore, 2),
                replace_until(
                    &Replacement::next_enter_with_counters(
                        &ENCHANTMENT_CREATURES,
                        CounterKind::PlusOne,
                        &Amount::Fixed(2),
                    ),
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Saga),
                Filter::Whose(&Players::You),
            ]))],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORYWEAVE: &str = Card::Storyweave;
    const ERA: &str = Card::EraOfEnlightenment;
    const HAND: &str = "Hand of Enlightenment";
    const FATED: &str = Card::FatedIntervention;
    const DOG: &str = Card::SpiritedCompanion;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Storyweave finishes a Saga whose creature enters with its counters, once")
            .interaction(&[ERA, DOG])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(P0, &[Permanent::new(ERA).counters(CounterKind::Lore, 1)])
            .hand(P0, &[STORYWEAVE, DOG])
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.casts(STORYWEAVE),
                Resolve,
                Action::order_trigger(P0, ERA, 1),
                Resolve,
                Resolve,
                ME.life(22),
                ME.pt(HAND, 4, 4),
                ME.counters(HAND, CounterKind::PlusOne, 2),
                // The first event used the effect up.
                ME.casts(DOG),
                Resolve,
                ME.counters(DOG, CounterKind::PlusOne, 0),
            ]),
        Scenario::new(
            "Two enchantment creatures that enter together after Storyweave each get counters",
        )
        .interaction(&[ERA, FATED])
        .battlefield(P0, &[Card::Forest; 8])
        .permanents(P0, &[Permanent::new(ERA)])
        .hand(P0, &[STORYWEAVE, FATED])
        .library(P0, &[Card::Forest; 2])
        .actions(&[
            ME.casts(STORYWEAVE),
            Resolve,
            Action::order_trigger(P0, ERA, 0),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.casts(FATED),
            Resolve,
            ME.done_picking(),
            ME.controls("Centaur Token", 2),
            ME.token_pt("Centaur Token", 5, 5),
        ]),
    ];
}
