// Generated from the card store by `just card header`: notes go below the end marker.
//! Zarda, the Power Princess {3}{W}
//! Legendary Creature — Human Warrior Hero, 2/4
//!
//! Flying
//! Other Heroes you control have exalted. (Whenever a creature you control attacks alone, it gets
//! +1/+1 until end of turn for each instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (unread 8fe6bd98e777, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZardaThePowerPrincess
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Hero),
        ]))),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::exalted()])
    .card();
