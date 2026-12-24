// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye's Shot {4}{W}
//! Sorcery
//!
//! This spell costs {2} less to cast if it targets a tapped creature.
//! Exile target creature.
// End of the generated card header.
// Provisional (unread 17e6d5b08673, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HawkeyesShot
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&exile(target())),
    ])
    .card();
