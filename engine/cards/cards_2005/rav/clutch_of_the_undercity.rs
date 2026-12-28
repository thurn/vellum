// Generated from the card store by `just card header`: notes go below the end marker.
//! Clutch of the Undercity {1}{U}{U}{B}
//! Instant
//!
//! Return target permanent to its owner's hand. Its controller loses 3 life.
//! Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClutchOfTheUndercity
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&sequence(&[
                return_to_hand(target()),
                lose_life(controller_of(target()), 3),
            ])),
        Ability::transmute(mana("{1}{U}{B}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
