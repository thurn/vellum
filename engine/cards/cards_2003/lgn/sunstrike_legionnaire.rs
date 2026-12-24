// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstrike Legionnaire {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! This creature doesn't untap during your untap step.
//! Whenever another creature enters, untap this creature.
//! {T}: Tap target creature with mana value 3 or less.
// End of the generated card header.
// Provisional (unread e20a57f67e06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunstrikeLegionnaire
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&Effect::Untap(this())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
