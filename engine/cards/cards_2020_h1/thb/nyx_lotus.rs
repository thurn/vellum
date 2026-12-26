// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx Lotus {4}
//! Legendary Artifact
//!
//! Nyx Lotus enters tapped.
//! {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that color.
//! (Your devotion to a color is the number of mana symbols of that color in the mana costs of
//! permanents you control.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxLotus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::devotion_to_chosen()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOTUS: &str = Card::NyxLotus;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;
    const TUSKER: &str = Card::KalonianTusker;
    const PETAL: &str = Card::LotusPetal;
    const COFFERS: &str = Card::CabalCoffers;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nyx Lotus adds its controller's devotion to the chosen color")
            .interaction(&[LIONS])
            .battlefield(P0, &[LOTUS, BEARS, BEARS, LIONS])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(LOTUS, 1),
                ME.chooses_color(Colors::GREEN),
                ME.mana(ManaColor::Green, 2),
            ]),
        Scenario::new("Nyx Lotus pays for a spell of the color it is devoted to")
            .interaction(&[TUSKER])
            .hand(P0, &[TUSKER])
            .battlefield(P0, &[LOTUS, BEARS, BEARS, LIONS])
            .actions(&[ME.casts(TUSKER), Resolve, ME.controls(TUSKER, 1)]),
        Scenario::new("Paying with Nyx Lotus adds only the chosen color's devotion")
            .interaction(&[LIONS, TUSKER, PETAL, COFFERS])
            .hand(P0, &[TUSKER])
            .battlefield(
                P0,
                &[
                    LOTUS, BEARS, BEARS, LIONS, LIONS, LIONS, PETAL, COFFERS, SWAMP,
                ],
            )
            .actions(&[ME.casts(TUSKER), Resolve, ME.mana(ManaColor::Green, 0)]),
    ];
}
