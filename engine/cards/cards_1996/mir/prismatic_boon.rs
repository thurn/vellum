// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Boon {X}{W}{U}
//! Instant
//!
//! Choose a color. X target creatures gain protection from the chosen color until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticBoon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
