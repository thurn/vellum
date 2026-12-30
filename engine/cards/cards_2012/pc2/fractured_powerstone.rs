// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractured Powerstone {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {T}: Roll the planar die. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturedPowerstone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .effect(&Effect::Keyword(&KeywordEffect::RollPlanarDie))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STONE: &str = Card::FracturedPowerstone;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Rolling the planar die with Ichor Elixir does nothing outside Planechase",
    )
    .at(1, P0, TurnStep::PrecombatMain)
    .interaction(&[Card::IchorElixir])
    .battlefield(P0, &[STONE, Card::IchorElixir])
    .actions(&[
        ME.activates(STONE, 1),
        Resolve,
        ME.tapped(STONE, 1),
        ME.life(20),
    ])];
}
