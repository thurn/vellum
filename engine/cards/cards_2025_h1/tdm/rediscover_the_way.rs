// Generated from the card store by `just card header`: notes go below the end marker.
//! Rediscover the Way {U}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Look at the top three cards of your library. Put one of them into your hand and the rest
//! on the bottom of your library in any order.
//! III — Whenever you cast a noncreature spell this turn, target creature you control gains double
//! strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RediscoverTheWay
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)),
        Ability::chapter(3).effect(&grant_trigger(2)),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()).until(Duration::EndOfTurn))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
