// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Attendant {1}{G}
//! Creature — Human Citizen, 2/2
//!
//! {T}: Add one mana of any color. If that mana is spent to cast a non-Human creature spell, that
//! creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NON_HUMAN_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Human))]);

static COUNTER_FOR_NON_HUMAN: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::EntersWithCounters {
        spells: NON_HUMAN_CREATURE,
        counter: CounterKind::PlusOne,
        amount: 1,
    }),
};

pub static CARD: CardDef = Printed::AnimalAttendant
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&COUNTER_FOR_NON_HUMAN)
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ATTENDANT: &str = Card::AnimalAttendant;
    const BEAR: &str = Prop::GreenCreature;
    const HUMAN: &str = Prop::FlashCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("mana spent on a non-Human creature adds a +1/+1 counter")
            .battlefield(P0, &[ATTENDANT, Card::Forest])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.pt(BEAR, 3, 3),
            ]),
        Scenario::new("mana spent on a Human creature adds no counter")
            .battlefield(P0, &[ATTENDANT, Card::Swamp, Card::Plains])
            .hand(P0, &[HUMAN])
            .actions(&[
                ME.casts(HUMAN),
                Resolve,
                ME.counters(HUMAN, CounterKind::PlusOne, 0),
                ME.pt(HUMAN, 3, 2),
            ]),
    ];
}
