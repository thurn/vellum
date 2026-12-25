// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Fire {3}{R}
//! Instant
//!
//! This spell costs {1} less to cast for each card you've drawn this turn.
//! Inspired Fire deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 439bd723b89b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiredFire
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                Tally::CardsDrawn,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
