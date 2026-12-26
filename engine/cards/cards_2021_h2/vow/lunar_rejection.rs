// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Rejection {1}{U}
//! Instant
//!
//! Cleave {3}{U} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Return target [Wolf or Werewolf] creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarRejection
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Subtype(Subtype::Werewolf),
                ]),
                creature(),
            ])))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .casting(&[CastingOption::cleave(mana("{3}{U}"), 1)])
    .card();
