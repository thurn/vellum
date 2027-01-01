// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Hidetsugu {3}{R}{R}
//! Legendary Creature — Ogre Shaman, 4/3
//!
//! {T}: Heartless Hidetsugu deals damage to each player equal to half that player's life total,
//! rounded down.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartlessHidetsugu
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::Damage(
        DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Half {
                    of: &Amount::Life(Players::ThatPlayer),
                    round_up: false,
                },
            )],
        },
    ))])
    .card();
