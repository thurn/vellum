// Generated from the card store by `just card header`: notes go below the end marker.
//! One-Clown Band {1}{R}
//! Artifact Creature — Clown Robot Bard, 1/3
//!
//! {2}{R}: Target Robot gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneClownBand
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Robot),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One-Clown Band gives a Robot +2/+0, itself included")
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::OneClownBand,
                    ],
                )
                .actions(&[
                    ME.activates(Card::OneClownBand, 0),
                    Resolve,
                    ME.pt(Card::OneClownBand, 3, 3),
                ]),
        ];
}
