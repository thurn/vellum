// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa Deathdealer {B}{G}
//! Creature — Demon, 2/2
//!
//! {B}{G}: This creature gets +2/+2 until end of turn.
//! {B}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 97f86cd0d82e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasaDeathdealer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&regenerate(this())),
    ])
    .card();
