// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Galleon {4}{U}
//! Creature — Human Pirate, 5/4
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 72e0dcd1c0fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredGalleon
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Subtype(Subtype::Island),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
