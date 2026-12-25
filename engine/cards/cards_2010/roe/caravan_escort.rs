// Generated from the card store by `just card header`: notes go below the end marker.
//! Caravan Escort {W}
//! Creature — Human Knight, 1/1
//!
//! Level up {2} ({2}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-4
//! 2/2
//! LEVEL 5+
//! 5/5
//! First strike
// End of the generated card header.
// Provisional (unread 6a756c6fd7fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaravanEscort
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 4>(&[Modification::SetBasePt(
            &Amount::Fixed(2),
            &Amount::Fixed(2),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<5>(&[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ])),
    ])
    .card();
