// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Cliffhaven {1}{W}
//! Creature — Kor Knight, 2/2
//!
//! Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-3
//! 2/3
//! Flying
//! LEVEL 4+
//! 4/4
//! Flying, vigilance
// End of the generated card header.
// Provisional (unread 8294cfe6bc28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfCliffhaven
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{3}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 3>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();
