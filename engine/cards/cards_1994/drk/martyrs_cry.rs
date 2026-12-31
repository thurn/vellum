// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr's Cry {W}{W}
//! Sorcery
//!
//! Exile all white creatures. For each creature exiled this way, its controller draws a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrsCry
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ]))),
        for_each_object(those(), &draw(controller_of(Objects::Each), 1)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
