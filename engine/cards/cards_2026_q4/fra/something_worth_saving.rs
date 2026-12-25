// Generated from the card store by `just card header`: notes go below the end marker.
//! Something Worth Saving {1}{G}
//! Instant
//!
//! Mill four cards. You may put a permanent card from among them into your hand. You gain 1 life.
//! (To mill four cards, put the top four cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 0f11fdc13f42, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomethingWorthSaving
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        gain_life(you(), 1),
    ]))])
    .card();
