// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastmaster's Magemark {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Creatures you control that are enchanted get +1/+1.
//! Whenever a creature you control that's enchanted becomes blocked, it gets +1/+1 until end of
//! turn for each creature blocking it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ENCHANTED_FILTER: Filter =
    Filter::All(&[creature(), yours(), Filter::Enchanted { ours: false }]);
const ENCHANTED: Objects = permanents(ENCHANTED_FILTER);

const BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked { by: None },
    Subject::A(ENCHANTED_FILTER),
);
const BLOCKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::Blocking, &that_card()),
])));

pub static CARD: CardDef = Printed::BeastmastersMagemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: ENCHANTED,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&BLOCKED).effect(&modify(
            that_card(),
            &[Modification::plus_pt_by(&BLOCKERS, &BLOCKERS)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
