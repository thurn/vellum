// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! {2}{G}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 046b552946e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentWolf
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
