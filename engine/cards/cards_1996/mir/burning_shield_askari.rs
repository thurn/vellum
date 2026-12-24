// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Shield Askari {2}{R}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {R}{R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 0e467041a1c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningShieldAskari
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::flanking(),
    ])
    .card();
