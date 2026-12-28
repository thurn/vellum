// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapid Rescue {G}
//! Instant
//!
//! Mill two cards. You may put a permanent card from among the milled cards into your hand. You
//! gain 2 life. (To mill two cards, put the top two cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RapidRescue
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            mill(you(), 2),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        gain_life(you(), 2),
    ]))])
    .card();
