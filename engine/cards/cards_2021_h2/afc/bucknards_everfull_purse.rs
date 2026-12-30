// Generated from the card store by `just card header`: notes go below the end marker.
//! Bucknard's Everfull Purse {2}
//! Artifact
//!
//! {1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the result. The player to
//! your right gains control of this artifact.
// End of the generated card header.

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
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&FILL_AND_HAND_ON),
    ])
    .card()
    .creating(&[&TREASURE]);
