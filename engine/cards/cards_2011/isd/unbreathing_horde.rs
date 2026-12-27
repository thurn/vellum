// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbreathing Horde {2}{B}
//! Creature — Zombie, 0/0
//!
//! This creature enters with a +1/+1 counter on it for each other Zombie you control and each
//! Zombie card in your graveyard.
//! If this creature would be dealt damage, prevent that damage and remove a +1/+1 counter from it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ZOMBIE: Filter = Filter::Subtype(Subtype::Zombie);

pub static CARD: CardDef = Printed::UnbreathingHorde
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Sum(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    ZOMBIE,
                    yours(),
                ])))),
                &Amount::Count(&cards_in(Zone::Graveyard, &Players::You, ZOMBIE)),
            ),
        )),
        Ability::replacing(&Replacement::prevents_damage_always_remove_one_counter(
            CounterKind::PlusOne,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HORDE: &str = Card::UnbreathingHorde;
    const CORPSE: &str = Card::WalkingCorpse;
    const SWAMP: &str = Card::Swamp;
    const BOLT: &str = Card::LightningBolt;
    const COUNTER: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Unbreathing Horde counts Zombies and loses one counter to a Bolt")
            .interaction(&[BOLT])
            .battlefield(P0, &[CORPSE, CORPSE, SWAMP, SWAMP, SWAMP, Card::Mountain])
            .battlefield(P1, &[CORPSE])
            .graveyard(P0, &[CORPSE, CORPSE])
            .graveyard(P1, &[CORPSE])
            .hand(P0, &[HORDE, BOLT])
            .actions(&[
                ME.casts(HORDE),
                Resolve,
                ME.counters(HORDE, COUNTER, 4),
                ME.casts(BOLT),
                ME.targets(HORDE),
                Resolve,
                ME.counters(HORDE, COUNTER, 3),
                ME.pt(HORDE, 3, 3),
            ]),
        Scenario::new("Unbreathing Horde with no counter prevents damage all the same")
            .interaction(&[Card::GloriousAnthem, BOLT])
            .battlefield(
                P0,
                &[Card::GloriousAnthem, SWAMP, SWAMP, SWAMP, Card::Mountain],
            )
            .hand(P0, &[HORDE, BOLT])
            .actions(&[
                ME.casts(HORDE),
                Resolve,
                ME.counters(HORDE, COUNTER, 0),
                ME.casts(BOLT),
                ME.targets(HORDE),
                Resolve,
                ME.pt(HORDE, 1, 1),
            ]),
        Scenario::new("Unbreathing Horde returned from a graveyard counts itself")
            .interaction(&[Card::Zombify])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[HORDE])
            .hand(P0, &[Card::Zombify])
            .actions(&[
                ME.casts(Card::Zombify),
                Resolve,
                ME.counters(HORDE, COUNTER, 1),
            ]),
    ];
}
