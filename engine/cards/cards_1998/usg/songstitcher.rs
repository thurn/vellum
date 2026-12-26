// Generated from the card store by `just card header`: notes go below the end marker.
//! Songstitcher {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}: Prevent all combat damage that would be dealt this turn by target attacking creature
//! with flying.
// End of the generated card header.
// Provisional (unread bf1c4c8ca984, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Songstitcher
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::All,
            None,
            PreventSide::By,
            true,
        ))])
    .card();
