// Generated from the card store by `just card header`: notes go below the end marker.
//! Zulaport Enforcer {B}
//! Creature — Human Warrior, 1/1
//!
//! Level up {4} ({4}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 3/3
//! LEVEL 3+
//! 5/5
//! This creature can't be blocked except by black creatures.
// End of the generated card header.
// Provisional (unread dcfe2f04788b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZulaportEnforcer
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{4}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[Modification::SetBasePt(
            &Amount::Fixed(3),
            &Amount::Fixed(3),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();
