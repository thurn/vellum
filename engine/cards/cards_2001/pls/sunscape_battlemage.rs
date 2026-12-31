// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscape Battlemage {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! Kicker {1}{G} and/or {2}{U} (You may pay an additional {1}{G} and/or {2}{U} as you cast this
//! spell.)
//! When this creature enters, if it was kicked with its {1}{G} kicker, destroy target creature with
//! flying.
//! When this creature enters, if it was kicked with its {2}{U} kicker, draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .effect(&draw(you(), 2)),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{G}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{2}{U}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ertai's Trickery counters a Battlemage cast with both kickers")
                .interaction(&["Birds of Paradise", "Ertai's Trickery"])
                .seed(0)
                .battlefield(
                    P0,
                    &[
                        "Island", "Island", "Island", "Plains", "Plains", "Plains", "Forest",
                        "Forest",
                    ],
                )
                .hand(P0, &["Sunscape Battlemage"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Birds of Paradise", "Island"])
                .hand(P1, &["Ertai's Trickery"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: "Sunscape Battlemage",
                        face: FaceIx::FRONT,
                        costs: Castings::only(0).with(1),
                    },
                    Action::cast(P1, "Ertai's Trickery"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Birds of Paradise",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Ertai's Trickery"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Sunscape Battlemage"),
                        count: 1,
                    }),
                ]),
        ];
}
