// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda's Summons {4}{W}{W}
//! Enchantment
//!
//! Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have
//! flying, and are Angels in addition to their other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardasSummons
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddSubtype(Subtype::Angel),
        ],
    })])
    .card();
