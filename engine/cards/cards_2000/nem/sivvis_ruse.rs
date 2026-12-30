// Generated from the card store by `just card header`: notes go below the end marker.
//! Sivvi's Ruse {2}{W}{W}
//! Instant
//!
//! If an opponent controls a Mountain and you control a Plains, you may cast this spell without
//! paying its mana cost.
//! Prevent all damage that would be dealt this turn to creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SivvisRuse
    .casting(&[CastingOption::alternative_if(
        &Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        ManaCost::NONE,
        &[],
    )])
    .abilities(&[Ability::spell().effect(&prevent_all_damage(permanents(creature_you_control())))])
    .card();
