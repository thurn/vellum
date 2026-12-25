// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Master {1}{W}{W}
//! Creature — Human Cleric Avatar, 3/3
//!
//! Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 6-11
//! 6/6
//! Lifelink
//! LEVEL 12+
//! 9/9
//! Lifelink, indestructible
// End of the generated card header.
// Provisional (unread a15bb9a3b14a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentMaster
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec::leveled::<6, 11>(&[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::LIFELINK),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<12>(&[
            Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
            Modification::AddKeywords(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE)),
        ])),
    ])
    .card();
