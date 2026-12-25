// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Blacksmith {1}{W}{W}
//! Creature — Human Artificer, 2/2
//!
//! {T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn.
// End of the generated card header.
// Provisional (unread b61ad5728c54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianBlacksmith
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 2))])
    .card();
