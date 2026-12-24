// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Waverider {4}{U}{U}
//! Creature — Otter Wizard, 4/4
//!
//! When this creature enters, you may cast target instant or sorcery card with mana value 4 or less
//! from your graveyard without paying its mana cost. If that spell would be put into your
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringWaverider
    .abilities(&[when_enters(&may_cast_on(
        you(),
        target(),
        &const { CastTerms::FREE.exiled_instead() },
    ))
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        instant_or_sorcery(),
        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(4)),
        yours(),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
