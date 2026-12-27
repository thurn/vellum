// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte's Reward {1}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to target creature this turn, where X is your
//! devotion to white. If damage is prevented this way, Acolyte's Reward deals that much damage to
//! any target. (Each {W} in the mana costs of permanents you control counts toward your devotion to
//! white.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolytesReward
    .abilities(&[
        Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::any_target()])
            .effect(&prevent_next_amount_then(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::WHITE,
                },
                1,
            )),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage()),
    ])
    .card();
