// Generated from the card store by `just card header`: notes go below the end marker.
//! Containment Membrane {2}{U}
//! Enchantment — Aura
//!
//! Surge {U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Phase draft 5c71a74d7ca5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContainmentMembrane
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{U}"))])
    .card();
