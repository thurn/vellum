// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Routes {2}{U}
//! Enchantment
//!
//! {2}{U}: Return target white or black creature you control to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeRoutes
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE.union(Colors::BLACK)),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
