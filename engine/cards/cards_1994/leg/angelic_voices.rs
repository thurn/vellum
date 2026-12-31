// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Voices {2}{W}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1 as long as you control no nonartifact, nonwhite creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicVoices
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::Colors(Colors::WHITE)),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
