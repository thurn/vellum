// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Trouble {4}{R}
//! Instant
//!
//! Double the power of each creature you control until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleTrouble
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::MultiplyPt {
            factor: 2,
            power: true,
            toughness: false,
        }],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOUBLE: &str = Card::DoubleTrouble;
    const WALL: &str = Card::WallOfWater;
    const DEAD_WEIGHT: &str = Card::DeadWeight;
    const BIG: &str = Card::HillGiantHerdgorger;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each creature's power is doubled by its own value once")
            .interaction(&[BIG])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Vanilla,
                    BIG,
                ],
            )
            .hand(P0, &[DOUBLE])
            .actions(&[
                ME.casts(DOUBLE),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 1),
                ME.pt(BIG, 14, 6),
            ]),
        Scenario::new("Doubling a negative power makes it more negative")
            .interaction(&[WALL, DEAD_WEIGHT])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    WALL,
                ],
            )
            .hand(P0, &[DEAD_WEIGHT, DOUBLE])
            .actions(&[
                ME.casts(DEAD_WEIGHT),
                Resolve,
                ME.pt(WALL, -2, 3),
                ME.casts(DOUBLE),
                Resolve,
                ME.pt(WALL, -4, 3),
            ]),
    ];
}
