// Generated from the card store by `just card header`: notes go below the end marker.
//! Guildmages' Forum
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color. If that mana is spent on a multicolored creature spell,
//! that creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER_FOR_MULTICOLORED: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::EntersWithCounters {
        spells: Filter::All(&[creature(), Filter::Multicolored]),
        counter: CounterKind::PlusOne,
        amount: 1,
    }),
};

pub static CARD: CardDef = Printed::GuildmagesForum
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        )
        .spent_only(&COUNTER_FOR_MULTICOLORED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
