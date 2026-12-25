// Generated from the card store by `just card header`: notes go below the end marker.
//! Coralhelm Commander {U}{U}
//! Creature — Merfolk Soldier, 2/2
//!
//! Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 2-3
//! 3/3
//! Flying
//! LEVEL 4+
//! 4/4
//! Flying
//! Other Merfolk creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 916e749bbe6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralhelmCommander
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec::leveled::<2, 3>(&[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Merfolk),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
