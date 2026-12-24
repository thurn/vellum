// Generated from the card store by `just card header`: notes go below the end marker.
//! Crovax, Ascendant Hero {4}{W}{W}
//! Legendary Creature — Human Noble, 4/4
//!
//! Other white creatures get +1/+1.
//! Nonwhite creatures get -1/-1.
//! Pay 2 life: Return Crovax to its owner's hand.
// End of the generated card header.
// Provisional (unread 5ca63e004e45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrovaxAscendantHero
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::WHITE)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&return_to_hand(this())),
    ])
    .card();
