// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Delver {1}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Room abilities of dungeons you own trigger an additional
//! time."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonDelver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::DungeonRoomsYouOwn,
            cause: TriggerCause::Any,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
