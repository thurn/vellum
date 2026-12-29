// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken Palace
//! Land — Cave
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {1}{U}, {T}, Exile seven cards from your graveyard: Add {U}. When you spend this mana to cast a
//! spell or activate an ability, copy that spell or ability. You may choose new targets for the
//! copy. (Mana abilities can't be copied.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COPIES_WHAT_IT_PAYS_FOR: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::CopyPaidAction {
        ability: AbilityIx::new(3),
    }),
};

pub static CARD: CardDef = Printed::SunkenPalace
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana(
            Cost::of(
                mana("{1}{U}"),
                &[
                    CostPart::TAP,
                    CostPart::exile(7, Zone::Graveyard, Filter::Any),
                ],
            ),
            ManaSet::one(ManaColor::Blue),
        )
        .spent_only(&COPIES_WHAT_IT_PAYS_FOR),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
