// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnificent End {4}{W}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a tapped creature.
//! Magnificent End deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 473c623b1d5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagnificentEnd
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
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
