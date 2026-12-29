// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Visionary {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Target creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalVisionary
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tidal Visionary turns an opposing creature green for the turn")
                .battlefield(
                    P0,
                    &[
                        Card::TidalVisionary,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Prop::Removal])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(Card::TidalVisionary, 0),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.chooses_color(Colors::GREEN),
                    THEM.colored(Zone::Battlefield, Prop::Vanilla, Colors::GREEN),
                ]),
        ];
}
