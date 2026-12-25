// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabira Vindicator {3}{W}
//! Creature — Human Knight, 2/4
//!
//! Level up {2}{W} ({2}{W}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 2-4
//! 3/6
//! Other creatures you control get +1/+1.
//! LEVEL 5+
//! 4/8
//! Other creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread 2206a92d38de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KabiraVindicator
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}{W}"))),
        Ability::static_ability(&LayerSpec::leveled::<2, 4>(&[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(6)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<5>(&[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(8)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
