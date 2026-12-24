// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Overlord {4}{B}{R}{R}{G}
//! Creature — Dragon, 8/8
//!
//! Flying, trample, haste
//! {R}: This creature gets +1/+0 until end of turn.
//! {B}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3c6b16ed3410, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteOverlord
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&regenerate(this())),
    ])
    .card();
