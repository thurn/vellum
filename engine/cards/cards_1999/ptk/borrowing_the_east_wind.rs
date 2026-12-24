// Generated from the card store by `just card header`: notes go below the end marker.
//! Borrowing the East Wind {X}{G}{G}
//! Sorcery
//!
//! Borrowing the East Wind deals X damage to each creature with horsemanship and each player.
// End of the generated card header.
// Provisional (unread bffe0b0fdffd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorrowingTheEastWind
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::HORSEMANSHIP),
            ])),
        ),
        amount: Amount::X,
    })])
    .card();
