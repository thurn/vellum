// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Chest {3}
//! Artifact
//!
//! {4}, Sacrifice this artifact: Roll a d20.
//! 1 | Trapped! — You lose 3 life.
//! 2—9 | Create five Treasure tokens.
//! 10—19 | You gain 3 life and draw three cards.
//! 20 | Search your library for a card. If it's an artifact card, you may put it onto the
//! battlefield. Otherwise, put that card into your hand. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TreasureChest
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::SACRIFICE])).effect(&Effect::roll_d(
            20,
            &[
                row(1, 1, &[lose_life(you(), 3)]),
                row(2, 9, &[create_tokens(you(), &TREASURE, 5)]),
                row(10, 19, &[gain_life(you(), 3), draw(you(), 3)]),
                row(
                    20,
                    20,
                    &[search(
                        you(),
                        Filter::Any,
                        Found::MayEnterElseHand(Types::ARTIFACT),
                    )],
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHEST: &str = Card::TreasureChest;

    const ROLLS_20: Scenario = Scenario::setup()
        .rolls(&[20])
        .battlefield(
            P0,
            &[
                CHEST,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P0, &[Prop::Artifact, Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        ROLLS_20
            .titled("Treasure Chest puts an artifact card it finds onto the battlefield")
            .actions(&[
                ME.activates(CHEST, 0),
                Resolve,
                ME.picks(Prop::Artifact),
                ME.yes(),
                ME.controls(Prop::Artifact, 1),
            ]),
        ROLLS_20
            .titled("Treasure Chest puts an artifact card kept back into its finder's hand")
            .actions(&[
                ME.activates(CHEST, 0),
                Resolve,
                ME.picks(Prop::Artifact),
                ME.no(),
                ME.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        ROLLS_20
            .titled("Treasure Chest puts any other card it finds into its finder's hand")
            .actions(&[
                ME.activates(CHEST, 0),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
