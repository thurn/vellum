// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastbreaker of Bala Ged {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! Level up {2}{G} ({2}{G}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-3
//! 4/4
//! LEVEL 4+
//! 6/6
//! Trample
// End of the generated card header.
// Provisional (unread 9f3c8f793d0e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastbreakerOfBalaGed
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}{G}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 3>(&[Modification::SetBasePt(
            &Amount::Fixed(4),
            &Amount::Fixed(4),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ])),
    ])
    .card();
