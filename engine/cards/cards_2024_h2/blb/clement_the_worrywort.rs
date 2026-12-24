// Generated from the card store by `just card header`: notes go below the end marker.
//! Clement, the Worrywort {1}{G}{U}
//! Legendary Creature — Frog Druid, 3/3
//!
//! Vigilance
//! Whenever Clement or another creature you control enters, return up to one target creature you
//! control with lesser mana value to its owner's hand.
//! Frogs you control have "{T}: Add {G} or {U}. Spend this mana only to cast a creature spell."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Clement or another creature you control enters".
const ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(creature_you_control()),
);

pub static CARD: CardDef = Printed::ClementTheWorrywort
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    creature(),
                    yours(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::LessThan,
                        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                    ),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Frog), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        // {G} or {U}.
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        })
        .spent_only(&ManaRestriction {
            cast: creature(),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
