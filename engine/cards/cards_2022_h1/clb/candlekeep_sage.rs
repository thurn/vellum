// Generated from the card store by `just card header`: notes go below the end marker.
//! Candlekeep Sage {2}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "When this creature enters or leaves the battlefield, draw a
//! card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAW: Effect = draw(you(), 1);

pub static CARD: CardDef = Printed::CandlekeepSage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0), Modification::grant(1)],
    })])
    .grants(&[
        when_enters(&DRAW),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&DRAW)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
