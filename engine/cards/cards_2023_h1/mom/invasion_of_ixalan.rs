// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Ixalan {1}{G}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, look at the top five cards of your library. You may reveal a permanent
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
//!
//! Belligerent Regisaur
//! Creature — Dinosaur, 4/3
//!
//! Trample
//! Whenever you cast a spell, this creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 770e02ede2e0, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfIxalan,
    PrintedShape::InvasionOfIxalan,
    &[
        Printed::InvasionOfIxalan.abilities(&[
            Ability::siege(),
            when_enters(&dig(
                you(),
                5,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
                LibraryOrder::Random,
            )),
        ]),
        Printed::BelligerentRegisaur
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                )),
            ]),
    ],
);
