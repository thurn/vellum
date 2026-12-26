// Generated from the card store by `just card header`: notes go below the end marker.
//! Order {3}{W}
//! Instant
//!
//! Exile target attacking creature.
//!
//! Chaos {2}{R}
//! Instant
//!
//! Creatures can't block this turn.
// End of the generated card header.
// Provisional (unread f43f3ea0ed38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OrderChaos,
    PrintedShape::Order,
    &[
        Printed::Order.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&exile(target()))]),
        Printed::Chaos.abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::Types(Types::CREATURE))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))]),
    ],
);
