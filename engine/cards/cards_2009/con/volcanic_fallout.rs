// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Fallout {1}{R}{R}
//! Instant
//!
//! This spell can't be countered.
//! Volcanic Fallout deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread f8648d2ba91c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicFallout
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
