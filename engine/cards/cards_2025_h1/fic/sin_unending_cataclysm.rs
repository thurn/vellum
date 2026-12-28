// Generated from the card store by `just card header`: notes go below the end marker.
//! Sin, Unending Cataclysm {5}{G}{U}
//! Legendary Creature — Leviathan Avatar, 5/5
//!
//! Flying, trample
//! As Sin enters, remove all counters from any number of artifacts, creatures, and enchantments.
//! Sin enters with X +1/+1 counters on it, where X is twice the number of counters removed this
//! way.
//! When Sin dies, put its counters on target creature you control, then shuffle this card into its
//! owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS_CREATURES_AND_ENCHANTMENTS: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT),
);

pub static CARD: CardDef = Printed::SinUnendingCataclysm
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::remove_counters_as_enters(
            2,
            &ARTIFACTS_CREATURES_AND_ENCHANTMENTS,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                put_counters_of(this(), target()),
                shuffle_into(
                    Players::OwnerOf(that_card_from_your_graveyard()),
                    that_card_from_your_graveyard(),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then]).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIN: &str = Card::SinUnendingCataclysm;
    const MURDER: &str = Card::Murder;
    const CHALICE: &str = Card::EverflowingChalice;
    const MINE: &str = Card::GemstoneMine;
    const LANDS: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The land's counters can't be chosen, and the creature P0 leaves out keeps its counter.
        Scenario::new("Sin takes the counters of every kind from the permanents chosen")
            .interaction(&[CHALICE, MINE])
            .seats(3)
            .permanents(
                P0,
                &[
                    Permanent::new(CHALICE).counters(CounterKind::Charge, 2),
                    Permanent::new(MINE)
                        .counters(CounterKind::Mining, 3)
                        .tapped(),
                    Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::Stun, 1)],
            )
            .battlefield(P0, LANDS)
            .hand(P0, &[SIN])
            .actions(&[
                ME.casts(SIN),
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 4),
                ME.picks_up_to(CHALICE),
                ME.picks_up_to(Prop::Vanilla),
                ME.done_picking(),
                ME.counters(CHALICE, CounterKind::Charge, 0),
                THEM.counters(Prop::Vanilla, CounterKind::Stun, 0),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
                ME.counters(MINE, CounterKind::Mining, 3),
                ME.counters(SIN, CounterKind::PlusOne, 6),
                ME.pt(SIN, 11, 11),
            ]),
        // A ruling: "Sin's last ability puts all counters that were on Sin onto the target creature,
        // not just its +1/+1 counters."
        Scenario::new("Sin gives each kind of its counters and goes to its library")
            .interaction(&[MURDER, Card::Battlegrowth])
            .permanents(P0, &[Permanent::new(SIN).counters(CounterKind::Oil, 1)])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[MURDER, Card::Battlegrowth])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(SIN),
                Resolve,
                ME.casts(MURDER),
                ME.targets(SIN),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Prop::Vanilla, CounterKind::Oil, 1),
                ME.has(Zone::Graveyard, SIN, 0),
                ME.has(Zone::Library, SIN, 1),
            ]),
    ];
}
