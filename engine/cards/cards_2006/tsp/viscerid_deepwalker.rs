// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscerid Deepwalker {4}{U}
//! Creature — Homarid Warrior, 2/3
//!
//! {U}: This creature gets +1/+0 until end of turn.
//! Suspend 4—{U} (Rather than cast this card from your hand, you may pay {U} and exile it with four
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread e55aeed52953, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisceridDeepwalker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::suspend(4, mana("{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
