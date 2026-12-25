// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Room {2}{U}
//! Enchantment — Room
//!
//! When you unlock this door, create a token that's a copy of target creature you control, except
//! it's a Reflection in addition to its other creature types.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Fractured Realm {5}{U}{U}
//! Enchantment — Room
//!
//! If a triggered ability of a permanent you control triggers, that ability triggers an additional
//! time.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::MirrorRoomFracturedRealm,
    &halves(
        Printed::MirrorRoom
            .abilities(&[Ability::triggered(&Trigger::UNLOCKS_THIS_DOOR)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])
            .excepts(&[CopyException(&[CopyChange::AddSubtype(
                Subtype::Reflection,
            )])]),
        Printed::FracturedRealm.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::Any,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        })]),
    ),
));

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
