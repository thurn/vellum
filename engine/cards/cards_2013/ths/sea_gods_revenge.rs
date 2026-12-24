// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea God's Revenge {5}{U}
//! Sorcery
//!
//! Return up to three target creatures your opponents control to their owners' hands. Scry 1. (Look
//! at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 5805c1932e7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGodsRevenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), scry(you(), 1)]))])
    .card();
