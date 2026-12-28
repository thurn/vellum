// Generated from the card store by `just card header`: notes go below the end marker.
//! Infiltrator's Magemark {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Creatures you control that are enchanted get +1/+1 and can't be blocked except by creatures with
//! defender.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_FILTER: Filter =
    Filter::All(&[creature(), yours(), Filter::Enchanted { ours: false }]);
const ENCHANTED: Objects = permanents(ENCHANTED_FILTER);

pub static CARD: CardDef = Printed::InfiltratorsMagemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: ENCHANTED,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&blocked_by(
            ENCHANTED,
            BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::DEFENDER)),
        )),
    ])
    .card();
