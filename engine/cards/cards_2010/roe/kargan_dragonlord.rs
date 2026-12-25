// Generated from the card store by `just card header`: notes go below the end marker.
//! Kargan Dragonlord {R}{R}
//! Creature — Human Warrior, 2/2
//!
//! Level up {R} ({R}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 4-7
//! 4/4
//! Flying
//! LEVEL 8+
//! 8/8
//! Flying, trample
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 6d5bc0f62511, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarganDragonlord
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{R}"))),
        Ability::static_ability(&LayerSpec::leveled::<4, 7>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<8>(&[
            Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
            Modification::grant(0),
        ])),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
