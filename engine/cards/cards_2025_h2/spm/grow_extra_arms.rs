// Generated from the card store by `just card header`: notes go below the end marker.
//! Grow Extra Arms {1}{G}
//! Instant
//!
//! This spell costs {1} less to cast if it targets a Spider.
//! Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It targets a Spider."
const TARGETS_A_SPIDER: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(Filter::Subtype(Subtype::Spider))),
    only: false,
};

pub static CARD: CardDef = Printed::GrowExtraArms
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_SPIDER,
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
