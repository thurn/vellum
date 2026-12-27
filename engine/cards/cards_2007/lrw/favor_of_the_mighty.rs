// Generated from the card store by `just card header`: notes go below the end marker.
//! Favor of the Mighty {1}{W}
//! Kindred Enchantment — Giant
//!
//! Each creature with the greatest mana value has protection from each color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavorOfTheMighty
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            Filter::Greatest(Stat::ManaValue, Types::CREATURE),
        ])),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::ALL))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAVOR: &str = Card::FavorOfTheMighty;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;
    const GIANT: &str = Card::HillGiant;
    const PYROCLASM: &str = Card::Pyroclasm;
    const EDICT: &str = Card::DiabolicEdict;
    const ALARM: &str = Card::RaiseTheAlarm;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("creatures tied for the greatest mana value are all protected")
            .interaction(&[PYROCLASM])
            .battlefield(P0, &[FAVOR, BEARS, LIONS, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[BEARS, LIONS])
            .hand(P0, &[PYROCLASM])
            .actions(&[
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.controls(BEARS, 1),
                ME.controls(LIONS, 0),
                THEM.controls(LIONS, 0),
            ]),
        Scenario::new("a creature with a greater mana value takes the protection as it enters")
            .interaction(&[PYROCLASM, GIANT])
            .battlefield(
                P0,
                &[
                    FAVOR,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[GIANT, PYROCLASM, PYROCLASM])
            .actions(&[
                ME.casts(GIANT),
                Resolve,
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls(BEARS, 0),
                // Four damage in all would destroy the Giant without protection.
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls(GIANT, 1),
            ]),
        Scenario::new("the next greatest is protected once the greatest has left")
            .interaction(&[PYROCLASM, GIANT, EDICT])
            .battlefield(
                P0,
                &[
                    FAVOR,
                    BEARS,
                    LIONS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[GIANT])
            .hand(P0, &[EDICT, PYROCLASM])
            .actions(&[
                ME.casts(EDICT),
                ME.targets_player(THEM),
                Resolve,
                THEM.controls(GIANT, 0),
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(LIONS, 0),
            ]),
        Scenario::new("tokens with mana value 0 are protected when no creature has more")
            .interaction(&[PYROCLASM, ALARM])
            .battlefield(
                P0,
                &[
                    FAVOR,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[ALARM, PYROCLASM])
            .actions(&[
                ME.casts(ALARM),
                Resolve,
                ME.casts(PYROCLASM),
                Resolve,
                ME.controls("Soldier Token", 2),
            ]),
    ];
}
