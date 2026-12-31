// Generated from the card store by `just card header`: notes go below the end marker.
//! Mowu, Loyal Companion {3}{G}
//! Legendary Creature — Dog, 3/3
//!
//! Vigilance, trample
//! If one or more +1/+1 counters would be put on Mowu, that many plus one +1/+1 counters are put on
//! it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MowuLoyalCompanion
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &Filter::OneOf(&Objects::This),
        Some(CounterKind::PlusOne),
        false,
        Rewrite::Plus(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOWU: &str = Card::MowuLoyalCompanion;
    const NEXUS: &str = Card::MaskwoodNexus;
    const JADE: &str = Card::JadeOrbOfDragonkind;
    const BIOMANCER: &str = Card::MasterBiomancer;
    const SEASON: &str = Card::DoublingSeason;
    const GROWTH: &str = Card::Battlegrowth;
    const BEARS: &str = Prop::Vanilla;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const PLUS: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Mowu made a Dragon enters with the Jade Orb counter and one more of its own",
        )
        .interaction(&[NEXUS, JADE])
        .battlefield(P0, &[NEXUS, JADE, FOREST, FOREST, FOREST])
        .hand(P0, &[MOWU])
        .actions(&[ME.casts(MOWU), Resolve, Resolve, ME.counters(MOWU, PLUS, 2)]),
        // "The characteristics of the permanent as it would exist on the battlefield" (CR 614.12)
        // include no abilities.
        Scenario::new("Mowu enters under Humility with the Jade Orb counter alone")
            .interaction(&[NEXUS, JADE, Card::Humility])
            .battlefield(P0, &[NEXUS, JADE, Card::Humility, FOREST, FOREST, FOREST])
            .hand(P0, &[MOWU])
            .actions(&[ME.casts(MOWU), Resolve, Resolve, ME.counters(MOWU, PLUS, 1)]),
        Scenario::new("Mowu adds one to Master Biomancer's counters before they are doubled")
            .interaction(&[BIOMANCER, SEASON])
            .battlefield(P0, &[BIOMANCER, SEASON, FOREST, FOREST, FOREST, FOREST])
            .hand(P0, &[MOWU])
            .actions(&[
                ME.casts(MOWU),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(MOWU),
                ME.counters(MOWU, PLUS, 6),
            ]),
        Scenario::new("Mowu adds one to Master Biomancer's counters after they are doubled")
            .interaction(&[BIOMANCER, SEASON])
            .battlefield(P0, &[BIOMANCER, SEASON, FOREST, FOREST, FOREST, FOREST])
            .hand(P0, &[MOWU])
            .actions(&[
                ME.casts(MOWU),
                Resolve,
                ME.picks(SEASON),
                ME.counters(MOWU, PLUS, 5),
            ]),
        Scenario::new("Clone enters as Mowu with one more counter than Master Biomancer gives")
            .interaction(&[BIOMANCER, Card::Clone])
            .battlefield(P0, &[BIOMANCER, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[MOWU])
            .hand(P0, &[Card::Clone])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(MOWU),
                ME.counters(MOWU, PLUS, 3),
                THEM.counters(MOWU, PLUS, 0),
            ]),
        Scenario::new("Mowu adds one to the counters put on it and none to another creature's")
            .interaction(&[GROWTH])
            .battlefield(P0, &[MOWU, BEARS, FOREST, FOREST])
            .hand(P0, &[GROWTH, GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(MOWU),
                Resolve,
                ME.counters(MOWU, PLUS, 2),
                ME.casts(GROWTH),
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, PLUS, 1),
                ME.counters(MOWU, PLUS, 2),
            ]),
        Scenario::new("Mowu adds nothing to a trample counter put on it")
            .interaction(&[Card::FullyGrown])
            .battlefield(P0, &[MOWU, FOREST, FOREST, FOREST])
            .hand(P0, &[Card::FullyGrown])
            .actions(&[
                ME.casts(Card::FullyGrown),
                Resolve,
                ME.counters(MOWU, CounterKind::Trample, 1),
                ME.counters(MOWU, PLUS, 0),
            ]),
    ];
}
