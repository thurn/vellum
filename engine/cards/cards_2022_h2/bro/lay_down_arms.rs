// Generated from the card store by `just card header`: notes go below the end marker.
//! Lay Down Arms {W}
//! Sorcery
//!
//! Exile target creature with mana value less than or equal to the number of Plains you control.
//! Its controller gains 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LayDownArms
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Whose(&Players::You),
                    ])))),
                ),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            gain_life(controller_of(target()), 3),
        ]))])
    .card();
