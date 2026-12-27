// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionist's Bracers {2}
//! Artifact — Equipment
//!
//! Whenever an ability of equipped creature is activated, if it isn't a mana ability, copy that
//! ability. You may choose new targets for the copy.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionistsBracers
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesAbility)),
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRACERS: &str = Card::IllusionistsBracers;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const PYROMANCER: &str = Card::ProdigalPyromancer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Illusionist's Bracers copies only the equipped creature's abilities")
                .interaction(&[SORCERER, PYROMANCER])
                .battlefield(
                    P0,
                    &[
                        BRACERS,
                        SORCERER,
                        PYROMANCER,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.activates(BRACERS, 1),
                    ME.targets(SORCERER),
                    Resolve,
                    ME.activates(PYROMANCER, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(19),
                    ME.activates(SORCERER, 0),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
