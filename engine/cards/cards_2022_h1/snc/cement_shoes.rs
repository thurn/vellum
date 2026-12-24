// Generated from the card store by `just card header`: notes go below the end marker.
//! Cement Shoes {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and has "At the beginning of your end step, tap this creature."
//! Equipped creature doesn't untap during its controller's untap step.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 6a78a45944ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CementShoes
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&Effect::Tap(this())),
    ])
    .card();
