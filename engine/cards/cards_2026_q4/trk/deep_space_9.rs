// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Space 9 {9}
//! Legendary Artifact — Spacecraft
//!
//! When Deep Space 9 enters and at the beginning of your upkeep, exile the top four cards of your
//! library. Put all permanent cards exiled this way onto the battlefield.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery.)
//! 9+ | Creatures you control get +3/+3.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_AND_UPKEEP: Trigger =
    Trigger::ENTERS.also(&Trigger::step(TurnStep::Upkeep, Players::You));
pub static CARD: CardDef = Printed::DeepSpace9
    .abilities(&[
        Ability::triggered(&ENTERS_AND_UPKEEP).effect(&sequence(&[
            exile(top_of_library(&you(), 4)),
            put_onto_battlefield(&PutOnto {
                objects: Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<9>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Deep Space 9 keeps only the permanent cards it exiles")
                .hand(P0, &[Card::DeepSpace9])
                .battlefield(P0, &[Card::Plains; 9])
                .library(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Island,
                        Prop::Instant,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(Card::DeepSpace9),
                    Resolve,
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    ME.controls(Card::Island, 2),
                    ME.has(Zone::Exile, Prop::Instant, 1),
                ]),
        ];
}
