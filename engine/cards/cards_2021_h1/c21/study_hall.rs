// Generated from the card store by `just card header`: notes go below the end marker.
//! Study Hall
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color. When you spend this mana to cast your commander, scry X,
//! where X is the number of times it's been cast from the command zone this game.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SCRY_FOR_COMMANDER: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::YOUR_COMMANDER_CARD,
        ability: AbilityIx::new(2),
    }),
};

pub static CARD: CardDef = Printed::StudyHall
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        )
        .spent_only(&SCRY_FOR_COMMANDER),
        Ability::triggered(&Trigger::REFLEXIVE)
            .effect(&Effect::Scry {
                player: you(),
                count: Amount::CastsOfCommander(Objects::TriggeredOn),
            })
            .where_x(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
