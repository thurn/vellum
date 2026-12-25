// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter's Rest {1}{U}
//! Snow Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! As long as you control another snow permanent, enchanted creature doesn't untap during its
//! controller's untap step.
// End of the generated card header.
// Provisional (unread 21e85ff976cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintersRest
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::SNOW),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
