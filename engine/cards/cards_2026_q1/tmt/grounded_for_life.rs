// Generated from the card store by `just card header`: notes go below the end marker.
//! Grounded for Life {4}{W}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a tapped creature.
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread 8ce30ef2a995, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroundedForLife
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
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])
    .card();
