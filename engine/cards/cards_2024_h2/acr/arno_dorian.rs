// Generated from the card store by `just card header`: notes go below the end marker.
//! Arno Dorian {2}{B}{R}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Deathtouch
//! Other Assassins you control get +2/+0.
//! Disguise {B}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArnoDorian
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Assassin),
            yours(),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{B}{R}")))])
    .card();
