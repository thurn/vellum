// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Spear Askari {2}{R}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {1}{R}: This creature gains menace until end of turn. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 91871048f309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingSpearAskari
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
        Ability::flanking(),
    ])
    .card();
