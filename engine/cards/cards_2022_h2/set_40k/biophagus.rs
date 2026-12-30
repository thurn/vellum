// Generated from the card store by `just card header`: notes go below the end marker.
//! Biophagus {1}{G}
//! Creature — Human Tyranid Wizard, 1/3
//!
//! Genomic Enhancement — {T}: Add one mana of any color. If this mana is spent to cast a creature
//! spell, that creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER_FOR_CREATURE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::EntersWithCounters {
        spells: creature(),
        counter: CounterKind::PlusOne,
        amount: 1,
    }),
};

pub static CARD: CardDef = Printed::Biophagus
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&COUNTER_FOR_CREATURE)])
    .flavor_words(&[FlavorWord::new(0, "Genomic Enhancement")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIOPHAGUS: &str = Card::Biophagus;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("mana spent on a creature spell adds a +1/+1 counter")
            .battlefield(P0, &[BIOPHAGUS, Card::Forest])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.pt(BEAR, 3, 3),
            ]),
        Scenario::new("mana spent on an artifact spell adds no counter")
            .battlefield(P0, &[BIOPHAGUS, Card::Forest])
            .hand(P0, &[Prop::Artifact])
            .actions(&[
                ME.casts(Prop::Artifact),
                Resolve,
                ME.controls(Prop::Artifact, 1),
            ]),
    ];
}
