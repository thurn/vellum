// Generated from the card store by `just card header`: notes go below the end marker.
//! Gray Merchant of Asphodel {3}{B}{B}
//! Creature — Zombie, 2/4
//!
//! When this creature enters, each opponent loses X life, where X is your devotion to black. You
//! gain life equal to the life lost this way. (Each {B} in the mana costs of permanents you control
//! counts toward your devotion to black.)
// End of the generated card header.
// Provisional (unread e9025acfed79, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrayMerchantOfAsphodel
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
