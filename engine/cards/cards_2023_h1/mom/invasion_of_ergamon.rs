// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Ergamon {R}{G}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, create a Treasure token. Then you may discard a card. If you do, draw a
//! card.
//!
//! Truga Cliffcharger
//! Creature — Rhino, 3/4
//!
//! Trample
//! When this creature enters, you may discard a card. If you do, search your library for a land or
//! battle card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 088eb2472244, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfErgamon,
    PrintedShape::InvasionOfErgamon,
    &[
        Printed::InvasionOfErgamon
            .abilities(&[
                Ability::siege(),
                when_enters(&sequence(&[
                    create_tokens(you(), &TREASURE, 1),
                    may(you(), &discard(you(), 1)),
                    if_then(Condition::Did, &draw(you(), 1)),
                ])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::StopThen, Join::Stop])]),
        Printed::TrugaCliffcharger
            .keywords(Keywords::TRAMPLE)
            .abilities(&[when_enters(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(
                    Condition::Did,
                    &search(
                        you(),
                        Filter::AnyOf(&[Filter::Types(Types::LAND), Filter::Types(Types::BATTLE)]),
                        Found::RevealToHand,
                    ),
                ),
            ]))]),
    ],
)
.creating(&[&TREASURE]);
