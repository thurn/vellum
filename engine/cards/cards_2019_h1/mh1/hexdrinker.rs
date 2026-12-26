// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexdrinker {G}
//! Creature — Snake, 2/1
//!
//! Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 3-7
//! 4/4
//! Protection from instants
//! LEVEL 8+
//! 6/6
//! Protection from everything
// End of the generated card header.
// Provisional (unread e9d985f5ae32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hexdrinker
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec::leveled::<3, 7>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddProtection(Protection::From(&Filter::Types(Types::INSTANT))),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<8>(&[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddProtection(Protection::EVERYTHING),
        ])),
    ])
    .card();
