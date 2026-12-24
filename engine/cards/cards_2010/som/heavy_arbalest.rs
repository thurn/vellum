// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavy Arbalest {3}
//! Artifact — Equipment
//!
//! Equipped creature doesn't untap during its controller's untap step.
//! Equipped creature has "{T}: This creature deals 2 damage to any target."
//! Equip {4}
// End of the generated card header.
// Phase draft 9eab9a53958c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeavyArbalest
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
