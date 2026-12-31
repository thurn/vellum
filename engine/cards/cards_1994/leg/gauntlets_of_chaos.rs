// Generated from the card store by `just card header`: notes go below the end marker.
//! Gauntlets of Chaos {5}
//! Artifact
//!
//! {5}, Sacrifice this artifact: Exchange control of target artifact, creature, or land you control
//! and target permanent an opponent controls that shares one of those types with it. If those
//! permanents are exchanged this way, destroy all Auras attached to them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENT_TYPES: Types = Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND);

pub static CARD: CardDef = Printed::GauntletsOfChaos
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(PERMANENT_TYPES),
                    Filter::Whose(&Players::You),
                ])),
                TargetSpec::permanent(Filter::Whose(&Players::EachOpponent))
                    .sharing_one_of(0, PERMANENT_TYPES),
            ])
            .effect(&sequence(&[
                exchange_control(nth_target(0), nth_target(1)),
                if_then(
                    if_you_do(),
                    &destroy(permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::AttachedTo(&Objects::And(&nth_target(0), &nth_target(1))),
                    ]))),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exchanging creatures destroys the Auras on them")
                .interaction(&[Card::HolyStrength])
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::GauntletsOfChaos,
                        Card::GoblinPiker,
                    ],
                )
                .hand(P0, &[Card::HolyStrength])
                .battlefield(P1, &[Card::GrizzlyBears])
                .actions(&[
                    ME.casts(Card::HolyStrength),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    ME.activates(Card::GauntletsOfChaos, 0),
                    Resolve,
                    ME.controls(Card::GrizzlyBears, 1),
                    THEM.controls(Card::GoblinPiker, 1),
                    ME.has_cards(Zone::Graveyard, 2),
                ]),
        ];
}
