// Generated from the card store by `just card header`: notes go below the end marker.
//! Combustible Gearhulk {4}{R}{R}
//! Artifact Creature — Construct, 6/6
//!
//! First strike
//! When this creature enters, target opponent may have you draw three cards. If the player doesn't,
//! you mill three cards, then this creature deals damage to that player equal to the total mana
//! value of those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombustibleGearhulk
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&sequence(&[
        may(target_player(), &draw(you(), 3)),
        if_then(
            Condition::Not(&Condition::Did),
            &sequence(&[
                Effect::Mill {
                    player: you(),
                    count: Amount::Fixed(3),
                },
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::ManaValue(those()),
                },
            ]),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
