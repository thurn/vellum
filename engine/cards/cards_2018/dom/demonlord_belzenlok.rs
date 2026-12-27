// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonlord Belzenlok {4}{B}{B}
//! Legendary Creature — Elder Demon, 6/6
//!
//! Flying, trample
//! When Demonlord Belzenlok enters, exile cards from the top of your library until you exile a
//! nonland card, then put that card into your hand. If the card's mana value is 4 or greater,
//! repeat this process. Demonlord Belzenlok deals 1 damage to you for each card put into your hand
//! this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonlordBelzenlok
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        Effect::Bring(Bring::ExileUntilToHand {
            player: you(),
            hit: nonland(),
            repeat_at: 4,
        }),
        Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
