// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Void {4}{B}{B}{B}
//! Creature — Demon, 7/7
//!
//! Flying
//! Whenever this creature deals combat damage to a player, exile the top seven cards of that
//! player's library, then put a creature card from among them onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfTheVoid
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&that_player(), 7)),
            choose(
                you(),
                matching(&those(), creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORD: &str = Card::LordOfTheVoid;
    const BEARS: &str = Prop::Vanilla;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Lord of the Void takes a creature card from the exiled seven")
                .battlefield(P0, &[LORD])
                .library(
                    P1,
                    &[
                        ISLAND, ISLAND, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                    ],
                )
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(LORD),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.controls(BEARS, 1),
                    THEM.has(Zone::Exile, ISLAND, 6),
                ]),
        ];
}
