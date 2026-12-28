// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Palace
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color in your commander's color identity. If you spend this mana
//! to cast your commander, it enters with a number of additional +1/+1 counters on it equal to the
//! number of times it's been cast from the command zone this game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTERS_FOR_COMMANDER: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::EntersWithCountersBy {
        spells: Filter::YOUR_COMMANDER_CARD,
        counter: CounterKind::PlusOne,
        amount: &Amount::CastsOfCommander(Objects::This),
    }),
};

pub static CARD: CardDef = Printed::OpalPalace
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::commander_identity(1)],
        )
        .spent_only(&COUNTERS_FOR_COMMANDER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
