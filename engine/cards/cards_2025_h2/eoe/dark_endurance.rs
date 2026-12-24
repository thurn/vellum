// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Endurance {1}{B}
//! Instant
//!
//! This spell costs {1} less to cast if it targets a blocking creature.
//! Target creature gets +2/+0 and gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It targets a blocking creature."
const TARGETS_A_BLOCKING_CREATURE: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(Filter::All(&[creature(), Filter::Blocking]))),
    only: false,
};

pub static CARD: CardDef = Printed::DarkEndurance
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_BLOCKING_CREATURE,
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
