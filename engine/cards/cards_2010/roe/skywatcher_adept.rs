// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywatcher Adept {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 2/2
//! Flying
//! LEVEL 3+
//! 4/2
//! Flying
// End of the generated card header.
// Provisional (unread 8e2a8ff56082, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywatcherAdept
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{3}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
