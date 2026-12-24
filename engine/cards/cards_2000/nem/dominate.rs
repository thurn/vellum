// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominate {X}{1}{U}{U}
//! Instant
//!
//! Gain control of target creature with mana value X or less.
// End of the generated card header.
// Provisional (unread 8fd98031a8a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dominate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();
