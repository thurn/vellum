// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue of Knowledge {4}{U}
//! Enchantment
//!
//! If a permanent entering causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
//!
//! Vantress Visions {1}{U}
//! Instant — Adventure
//!
//! Copy target activated or triggered ability you control. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERING_TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(yours()),
        cause: TriggerCause::PermanentEntering(&Filter::Any),
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = card_with_shape(
    Card::VirtueOfKnowledge,
    PrintedShape::VirtueOfKnowledge,
    &[
        Printed::VirtueOfKnowledge.abilities(&[Ability::rule_change(&ENTERING_TRIGGERS_AGAIN)]),
        Printed::VantressVisions.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell(target()))]),
    ],
);
