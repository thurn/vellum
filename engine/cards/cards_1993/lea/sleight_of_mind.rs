// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleight of Mind {U}
//! Instant
//!
//! Change the text of target spell or permanent by replacing all instances of one color word with
//! another. (For example, you may change "target black spell" to "target blue spell." This effect
//! lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleightOfMind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&change_text(
            target(),
            TextWords::Colors,
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
