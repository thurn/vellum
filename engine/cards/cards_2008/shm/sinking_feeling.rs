// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinking Feeling {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! Enchanted creature has "{1}, Put a -1/-1 counter on this creature: Untap this creature."
// End of the generated card header.
// Provisional (unread 8d7232740527, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinkingFeeling
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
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
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::This(CostAction::PutCounters(
            CounterKind::MinusOne,
            1,
        ))],
    ))
    .effect(&Effect::Untap(this()))])
    .card();
