// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Chain Mauler {1}{R}
//! Creature — Elemental Warrior, 2/2
//!
//! {1}{R}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except
//! by two or more creatures.)
// End of the generated card header.
// Provisional (unread 879c9ae4fe5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameChainMauler
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
