// Generated from the card store by `just card header`: notes go below the end marker.
//! Ikiral Outrider {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! Level up {4} ({4}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-3
//! 2/6
//! Vigilance
//! LEVEL 4+
//! 3/10
//! Vigilance
// End of the generated card header.
// Provisional (unread a67a40697bc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IkiralOutrider
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{4}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 3>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(10)),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ])),
    ])
    .card();
