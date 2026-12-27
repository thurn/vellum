// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Construct {4}
//! Artifact Creature — Construct, 4/5
//!
//! When this creature enters, sacrifice a permanent that's one or more colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UginsConstruct
    .abilities(&[when_enters(&sacrifice_chosen(you(), Filter::Colored, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONSTRUCT: &str = Card::UginsConstruct;

    pub const SCENARIOS: &[Scenario] = &[
        // The Construct and Ornithopter are colorless, and so are the lands.
        Scenario::new("Ugin's Construct sacrifices nothing colorless")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::ColorlessCreature,
                ],
            )
            .hand(P0, &[CONSTRUCT])
            .actions(&[
                ME.casts(CONSTRUCT),
                Resolve,
                Resolve,
                ME.controls(CONSTRUCT, 1),
                ME.controls(Prop::ColorlessCreature, 1),
                ME.controls(Card::Island, 4),
            ]),
        Scenario::new("Ugin's Construct sacrifices a colored permanent")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::ColorlessCreature,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[CONSTRUCT])
            .actions(&[
                ME.casts(CONSTRUCT),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Prop::ColorlessCreature, 1),
            ]),
    ];
}
