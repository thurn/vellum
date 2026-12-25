// Generated from the card store by `just card header`: notes go below the end marker.
//! Morphling {3}{U}{U}
//! Creature — Shapeshifter, 3/3
//!
//! {U}: Untap this creature.
//! {U}: This creature gains flying until end of turn.
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
//! {1}: This creature gets +1/-1 until end of turn.
//! {1}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 1cd0f2b382bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morphling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this())),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
