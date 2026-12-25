// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimstone Mage {2}{R}
//! Creature — Human Shaman, 2/2
//!
//! Level up {3}{R} ({3}{R}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 2/3
//! {T}: This creature deals 1 damage to any target.
//! LEVEL 3+
//! 2/4
//! {T}: This creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 75302ba25613, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrimstoneMage
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{3}{R}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(4)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
