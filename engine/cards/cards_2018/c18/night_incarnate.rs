// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Incarnate {4}{B}
//! Creature — Elemental, 3/4
//!
//! Deathtouch
//! When this creature leaves the battlefield, all creatures get -3/-3 until end of turn.
//! Evoke {3}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 074b9f78f691, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightIncarnate
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{B}"),
        parts: &[],
    }])
    .card();
