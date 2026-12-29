// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldritch Immunity {C}
//! Kindred Instant — Eldrazi
//!
//! Target creature you control gains protection from each color until end of turn.
//! Overload {4}{C} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldritchImmunity
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddProtection(Protection::Colors(Colors::WHITE)),
                    Modification::AddProtection(Protection::Colors(Colors::BLUE)),
                    Modification::AddProtection(Protection::Colors(Colors::BLACK)),
                    Modification::AddProtection(Protection::Colors(Colors::RED)),
                    Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                ],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{4}{C}"), 1)])
    .card();
