// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieving Varmint {1}{B}
//! Creature — Varmint, 2/1
//!
//! Deathtouch, lifelink
//! {T}, Pay 1 life: Add two mana of any one color. Spend this mana only to cast spells you don't
//! own.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NOT_OWNED: ManaRestriction = ManaRestriction {
    cast: Filter::Not(&Filter::Owned(&Players::You)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::ThievingVarmint
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::any_color(2),
    )
    .spent_only(&NOT_OWNED)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
