// Generated from the card store by `just card header`: notes go below the end marker.
//! Punishing Fire {1}{R}
//! Instant
//!
//! Punishing Fire deals 2 damage to any target.
//! Whenever an opponent gains life, you may pay {R}. If you do, return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 39e7c16c914d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunishingFire
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::gains_life(Players::EachOpponent))
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
