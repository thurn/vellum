// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter {2}{B}{B}
//! Instant
//!
//! Buyback—Pay 4 life. (You may pay 4 life in addition to any other costs as you cast this spell.
//! If you do, put this card into your hand as it resolves.)
//! Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Slaughter
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::Life(4)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
