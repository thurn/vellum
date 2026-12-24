// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Waters {5}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures your opponents control to their owners' hands. Target player
//! draws two cards.
// End of the generated card header.
// Provisional (unread 3d52c30a92f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilingWaters
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(nth_target_player(1), 2),
        ]))])
    .card();
