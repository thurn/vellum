// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormshriek Feral {4}{R}
//! Creature — Dragon, 3/3
//!
//! Flying, haste
//! {1}{R}: This creature gets +1/+0 until end of turn.
//!
//! Flush Out {1}{R}
//! Sorcery — Omen
//!
//! Discard a card. If you do, draw two cards. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StormshriekFeral,
    PrintedShape::StormshriekFeral,
    &[
        Printed::StormshriekFeral
            .keywords(Keywords::FLYING.union(Keywords::HASTE))
            .abilities(&[
                Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
                    this(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )),
            ]),
        Printed::FlushOut.abilities(&[Ability::spell().effect(&sequence(&[
            discard(you(), 1),
            if_then(Condition::Did, &draw(you(), 2)),
        ]))]),
    ],
);
