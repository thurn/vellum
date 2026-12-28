// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Faerie {2}{G}{W}{U}
//! Snow Creature — Faerie, 3/3
//!
//! Flying
//! {1}{S}: Snow creatures you control get +1/+1 until end of turn. ({S} can be paid with one mana
//! from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&modify(
            permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Supertypes(Supertypes::SNOW),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
