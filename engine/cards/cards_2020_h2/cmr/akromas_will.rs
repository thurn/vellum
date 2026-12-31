// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Will {3}{W}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Creatures you control gain flying, vigilance, and double strike until end of turn.
//! • Creatures you control gain lifelink, indestructible, and protection from each color until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_YOU_CONTROL: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::AkromasWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &modify(
                    CREATURES_YOU_CONTROL,
                    &[Modification::AddKeywords(
                        Keywords::FLYING
                            .union(Keywords::VIGILANCE)
                            .union(Keywords::DOUBLE_STRIKE),
                    )],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    CREATURES_YOU_CONTROL,
                    &[
                        Modification::AddKeywords(
                            Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
                        ),
                        Modification::AddProtection(Protection::Colors(Colors::ALL)),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
