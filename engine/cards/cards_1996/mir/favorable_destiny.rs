// Generated from the card store by `just card header`: notes go below the end marker.
//! Favorable Destiny {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+2 as long as it's white.
//! Enchanted creature has shroud as long as its controller controls another creature. (It can't be
//! the target of spells or abilities.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static IS_WHITE: Condition = Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE));

/// The enchanted creature is one of them, so two creatures means another one.
const ITS_CONTROLLERS_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ControllerOf(Objects::AttachedTo),
    filter: creature(),
});

pub static CARD: CardDef = Printed::FavorableDestiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_WHITE),
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                ITS_CONTROLLERS_CREATURES,
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
