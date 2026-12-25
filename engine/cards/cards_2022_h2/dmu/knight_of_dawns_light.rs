// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Dawn's Light {1}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike
//! If you would gain life, you gain that much life plus 1 instead.
//! {1}{W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfDawnsLight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
