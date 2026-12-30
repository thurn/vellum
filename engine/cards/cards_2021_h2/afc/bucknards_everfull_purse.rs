// Generated from the card store by `just card header`: notes go below the end marker.
//! Bucknard's Everfull Purse {2}
//! Artifact
//!
//! {1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the result. The player to
//! your right gains control of this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Roll a d4 and create a number of Treasure tokens equal to the result. The player to your
/// right gains control of this artifact."
static FILL_AND_HAND_ON: Effect = sequence(&[
    Effect::roll_d(4, &[]),
    Effect::CreateTokens {
        player: Players::You,
        token: &TREASURE,
        count: Amount::ThatMany,
        arrival: Arrival::NONE,
    },
    modify(
        this(),
        &[Modification::ControlBy(&Players::RightOfController)],
        Duration::Indefinite,
    ),
]);

pub static CARD: CardDef = Printed::BucknardsEverfullPurse
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&FILL_AND_HAND_ON)
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PURSE: &str = Card::BucknardsEverfullPurse;

    pub const SCENARIOS: &[Scenario] = &[
        // The player to your right is the last in turn order.
        Scenario::new("Bucknard's Everfull Purse passes to the right among three players")
            .seats(3)
            .battlefield(P0, &[PURSE, Card::Island])
            .rolls(&[3])
            .actions(&[
                ME.activates(PURSE, 0),
                Resolve,
                ME.controls("Treasure Token", 3),
                Player(P2).controls(PURSE, 1),
            ]),
    ];
}
