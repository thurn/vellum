// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spot, Living Portal {3}{W}{B}
//! Legendary Creature — Human Scientist Villain, 4/4
//!
//! When The Spot enters, exile up to one target nonland permanent and up to one target nonland
//! permanent card from a graveyard.
//! When The Spot dies, put him on the bottom of his owner's library. If you do, return the exiled
//! cards to their owners' hands.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSpotLivingPortal
    .abilities(&[
        when_enters(&sequence(&[
            exile_linked(nth_target(0)),
            exile_linked(nth_target(1)),
        ]))
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, nonland()),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::PERMANENT), nonland()]),
            ),
        ]),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            put_into_library(
                Objects::TriggeredOnIn(Zone::Graveyard),
                LibraryPosition::Bottom,
            ),
            if_then(if_you_do(), &return_to_hand(exiled_with_this())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPOT: &str = Card::TheSpotLivingPortal;

    pub const SCENARIOS: &[Scenario] = &[
        // The Spot is in the library when its ability returns the cards it exiled. The instant in
        // hand lets player 0 respond, so Murder and the dies trigger resolve one at a time.
        Scenario::new("both exiled cards return to their owners' hands after The Spot dies")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SPOT, Prop::Instant])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .battlefield(P1, &[Prop::Flier, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(SPOT),
                Resolve,
                ME.target_count(1),
                ME.targets(Prop::Flier),
                ME.target_count(1),
                Resolve,
                THEM.has(Zone::Exile, Prop::Flier, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.passes(),
                THEM.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.has(Zone::Library, SPOT, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Hand, Prop::Flier, 1),
            ]),
    ];
}
