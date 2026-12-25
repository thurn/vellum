// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Champion {1}{B}
//! Creature — Zombie Warrior, 1/1
//!
//! Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-3
//! 4/2
//! LEVEL 4+
//! 7/3
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 7a3658caf885, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullChampion
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{3}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 3>(&[Modification::SetBasePt(
            &Amount::Fixed(4),
            &Amount::Fixed(2),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(3)),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
