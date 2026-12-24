// Generated from the card store by `just card header`: notes go below the end marker.
//! Lilypad Village
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {U}. Spend this mana only to cast a creature spell.
//! {U}, {T}: Surveil 2. Activate only if a Bird, Frog, Otter, or Rat entered the battlefield under
//! your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

static FOUR_KINDS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Bird),
    Filter::Subtype(Subtype::Frog),
    Filter::Subtype(Subtype::Otter),
    Filter::Subtype(Subtype::Rat),
]);

static ONE_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &FOUR_KINDS,
    another: false,
};

pub static CARD: CardDef = Printed::LilypadVillage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .only_if(&ONE_ENTERED)
            .effect(&surveil(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
