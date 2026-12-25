// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze of Shadows
//! Land
//!
//! {T}: Add {C}.
//! {T}: Untap target attacking creature with shadow. Prevent all combat damage that would be dealt
//! to and dealt by that creature this turn.
// End of the generated card header.
// Provisional (unread ad1b01d3a035, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeOfShadows
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Keywords(Keywords::SHADOW),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::All,
                    None,
                    PreventSide::ToAndBy,
                    true,
                ),
            ])),
    ])
    .card();
