// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. McCoy, Surly Surgeon {2}{W}{W}
//! Legendary Creature — Human Doctor, 2/2
//!
//! When Dr. McCoy enters, put a +1/+1 counter on another target creature you control.
//! If another creature you control with a +1/+1 counter on it would be destroyed, instead remove
//! all +1/+1 counters from it and all damage already dealt to it is healed.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrMccoySurlySurgeon
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::if_another_destroyed(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])))
        .effect(&sequence(&[
            remove_all_counters_of_kind(&that_card(), CounterKind::PlusOne),
            remove_all_damage(that_card()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It), (1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MCCOY: &str = Card::DrMccoySurlySurgeon;
    const SKELETONS: &str = Card::DrudgeSkeletons;
    const BOA: &str = Card::RiverBoa;
    const OGRE: &str = Card::HillGiant;
    const PYROCLASM: &str = Card::Pyroclasm;
    const WRATH: &str = Card::WrathOfGod;

    pub const SCENARIOS: &[Scenario] = &[
        // Dr. McCoy dies to the same damage, and still saves the others. The Skeletons lose their
        // counter and stay untapped. The Boa regenerates, so it is tapped and keeps its counter.
        Scenario::new("Two creatures dying together can be saved by different effects")
            .interaction(&[SKELETONS, BOA, PYROCLASM])
            .hand(P0, &[PYROCLASM])
            .battlefield(
                P0,
                &[
                    MCCOY,
                    Card::Swamp,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::new(SKELETONS).counters(CounterKind::PlusOne, 1),
                    Permanent::new(BOA).counters(CounterKind::PlusOne, 1),
                ],
            )
            .actions(&[
                ME.activates(SKELETONS, 0),
                Resolve,
                ME.activates(BOA, 0),
                Resolve,
                ME.casts(PYROCLASM),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(MCCOY),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.answers(DecisionKind::ChooseObject, Pick::Done),
                ME.has(Zone::Graveyard, MCCOY, 1),
                ME.counters(SKELETONS, CounterKind::PlusOne, 0),
                ME.tapped(SKELETONS, 0),
                ME.pt(SKELETONS, 1, 1),
                ME.counters(BOA, CounterKind::PlusOne, 1),
                ME.tapped(BOA, 1),
            ]),
        Scenario::new("Dr. McCoy saves only his controller's other creatures that have a counter")
            .interaction(&[SKELETONS, BOA, OGRE, WRATH])
            .hand(P0, &[WRATH])
            .battlefield(
                P0,
                &[BOA, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .permanents(
                P0,
                &[
                    Permanent::new(MCCOY).counters(CounterKind::PlusOne, 1),
                    Permanent::new(OGRE).counters(CounterKind::PlusOne, 3),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(SKELETONS).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(WRATH),
                Resolve,
                ME.has(Zone::Graveyard, MCCOY, 1),
                ME.has(Zone::Graveyard, BOA, 1),
                THEM.has(Zone::Graveyard, SKELETONS, 1),
                ME.pt(OGRE, 3, 3),
                ME.counters(OGRE, CounterKind::PlusOne, 0),
            ]),
    ];
}
