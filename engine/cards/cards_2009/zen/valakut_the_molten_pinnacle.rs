// Generated from the card store by `just card header`: notes go below the end marker.
//! Valakut, the Molten Pinnacle
//! Land
//!
//! This land enters tapped.
//! Whenever a Mountain you control enters, if you control at least five other Mountains, you may
//! have this land deal 3 damage to any target.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Mountain),
        Filter::Whose(&Players::You),
    ])),
);

const AT_LEAST_FIVE_OTHER_MOUNTAINS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Mountain),
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::ValakutTheMoltenPinnacle
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&TRIGGER)
            .only_if(&AT_LEAST_FIVE_OTHER_MOUNTAINS)
            .target(&TargetSpec::any_target())
            .effect(&may(you(), &deal_damage_to_any_target(3))),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
