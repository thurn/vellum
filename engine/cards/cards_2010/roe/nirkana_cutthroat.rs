// Generated from the card store by `just card header`: notes go below the end marker.
//! Nirkana Cutthroat {2}{B}
//! Creature — Vampire Warrior, 3/2
//!
//! Level up {2}{B} ({2}{B}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 4/3
//! Deathtouch
//! LEVEL 3+
//! 5/4
//! First strike, deathtouch
// End of the generated card header.
// Provisional (unread 00c7aeb110df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NirkanaCutthroat
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}{B}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH)),
        ])),
    ])
    .card();
