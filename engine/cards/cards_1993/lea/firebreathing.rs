// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebreathing {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {R}: Enchanted creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firebreathing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An Aura phases out with the creature it enchants")
                .interaction(&["Tolarian Drake"])
                .seed(0)
                .battlefield(P0, &["Mountain", "Mountain", "Mountain", "Island"])
                .hand(P0, &["Tolarian Drake", "Firebreathing"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Tolarian Drake"),
                    Action::cast(P0, "Firebreathing"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Tolarian Drake",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Firebreathing",
                        count: 0,
                    }),
                ]),
        ];
}
