// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronized Eviction {4}{U}
//! Instant
//!
//! This spell costs {2} less to cast if you control at least two creatures that share a creature
//! type.
//! Put target nonland permanent into its owner's library second from the top.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynchronizedEviction
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::GreatestSharingCreatureType(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&put_into_library(target(), LibraryPosition::FromTop(2))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVICTION: &str = Card::SynchronizedEviction;

    pub const SCENARIOS: &[Scenario] = &[
        // A changeling shares every creature type.
        Scenario::new("Synchronized Eviction costs less with a changeling and a Bear")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::WoodlandChangeling,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::ColorlessCreature])
            .hand(P0, &[EVICTION])
            .interaction(&[Card::WoodlandChangeling])
            .actions(&[
                ME.casts(EVICTION),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.tapped(Card::Island, 3),
            ]),
        // Two creatures with no type in common.
        Scenario::new("Synchronized Eviction costs full price with an Elk and a Bear")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::ColorlessCreature])
            .hand(P0, &[EVICTION])
            .actions(&[
                ME.casts(EVICTION),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.tapped(Card::Island, 5),
            ]),
        // The caster controls no creature.
        Scenario::new("Synchronized Eviction ignores an opponent's two Bears")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(
                P1,
                &[
                    Prop::ColorlessCreature,
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[EVICTION])
            .actions(&[
                ME.casts(EVICTION),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.tapped(Card::Island, 5),
            ]),
    ];
}
