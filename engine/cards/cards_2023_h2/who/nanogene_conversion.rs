// Generated from the card store by `just card header`: notes go below the end marker.
//! Nanogene Conversion {3}{U}
//! Sorcery
//!
//! Choose target creature you control. Each other creature becomes a copy of that creature until
//! end of turn, except it isn't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NanogeneConversion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&Effect::BecomeCopy {
            objects: permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::OneOf(&target())),
            ])),
            of: target(),
            except: Some(ExceptIx::new(0)),
            duration: Duration::EndOfTurn,
        })])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
