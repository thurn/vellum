// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanish into Eternity {2}{W}
//! Instant
//!
//! This spell costs {3} more to cast if it targets a creature.
//! Exile target nonland permanent.
// End of the generated card header.
// Provisional (unread ed6cce0c65f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanishIntoEternity
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
            SpellCost::More(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&exile(target())),
    ])
    .card();
