// Generated from the card store by `just card header`: notes go below the end marker.
//! Loch Mare {1}{U}
//! Creature — Horse Serpent, 4/5
//!
//! This creature enters with three -1/-1 counters on it.
//! {1}{U}, Remove a counter from this creature: Draw a card.
//! {2}{U}, Remove two counters from this creature: Tap target creature. Put a stun counter on it.
//! (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.

use crate::prelude::*;

static REMOVE_ONE: [CostPart; 1] = [CostPart::remove_any()];
static REMOVE_TWO: [CostPart; 1] = [CostPart::remove_any_n(2)];

pub static CARD: CardDef = Printed::LochMare
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{1}{U}"), &REMOVE_ONE)).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{U}"), &REMOVE_TWO))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARE: &str = Card::LochMare;

    /// Loch Mare as it enters, with three -1/-1 counters, beside enough Islands for both
    /// abilities.
    const fn mare(minus: u8) -> Permanent {
        Permanent::new(MARE).counters(CounterKind::MinusOne, minus)
    }

    const ISLANDS: &[&str] = &[Card::Island; 6];
    const ISLANDS_AND_SWAMP: &[&str] = &[Card::Island, Card::Island, Card::Island, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Loch Mare enters as a 1/2 with three -1/-1 counters")
            .hand(P0, &[MARE])
            .battlefield(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(MARE),
                Resolve,
                ME.counters(MARE, CounterKind::MinusOne, 3),
                ME.pt(MARE, 1, 2),
            ]),
        Scenario::new("Removing a counter draws a card and makes Loch Mare a 2/3")
            .permanents(P0, &[mare(3)])
            .battlefield(P0, ISLANDS)
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(MARE, 1),
                ME.counters(MARE, CounterKind::MinusOne, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.pt(MARE, 2, 3),
            ]),
        Scenario::new("Removing two counters taps and stuns a creature")
            .permanents(P0, &[mare(3)])
            .battlefield(P0, ISLANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(MARE, 2),
                ME.targets(Prop::Vanilla),
                ME.counters(MARE, CounterKind::MinusOne, 1),
                ME.pt(MARE, 3, 4),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                THEM.counters(Prop::Vanilla, CounterKind::Stun, 1),
            ]),
        // A -1/-1 counter from Scar beside two stun counters: paying asks which kind each
        // counter is, and once one kind is left the rest go without a question. (A +1/+1
        // counter would not stay beside -1/-1 counters, see CR 704.5q.)
        Scenario::new("With stun counters too, the cost asks which kind to remove")
            .permanents(P0, &[Permanent::new(MARE).counters(CounterKind::Stun, 2)])
            .battlefield(P0, ISLANDS_AND_SWAMP)
            .battlefield(P1, &[Prop::Vanilla])
            .interaction(&[Card::Scar])
            .hand(P0, &[Card::Scar])
            .actions(&[
                ME.casts(Card::Scar),
                ME.targets(MARE),
                Resolve,
                ME.pt(MARE, 3, 4),
                ME.activates(MARE, 2),
                ME.targets(Prop::Vanilla),
                ME.removes_counter(CounterKind::MinusOne),
                ME.counters(MARE, CounterKind::MinusOne, 0),
                ME.counters(MARE, CounterKind::Stun, 1),
                ME.pt(MARE, 4, 5),
                Resolve,
                THEM.counters(Prop::Vanilla, CounterKind::Stun, 1),
            ]),
        Scenario::new("Once its last counter is gone, Loch Mare can't remove one")
            .permanents(P0, &[mare(1)])
            .battlefield(P0, ISLANDS)
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(MARE, 1),
                Resolve,
                ME.pt(MARE, 4, 5),
                ME.can_activate(MARE, false),
            ]),
    ];
}
