// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowering of the White Tree {W}{W}
//! Legendary Enchantment
//!
//! Legendary creatures you control get +2/+1 and have ward {1}.
//! Nonlegendary creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread e38a386c0c5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloweringOfTheWhiteTree
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1), Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
