// Generated from the card store by `just card header`: notes go below the end marker.
//! Eject {3}{U}
//! Instant
//!
//! This spell can't be countered.
//! Return target nonland permanent to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eject
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
