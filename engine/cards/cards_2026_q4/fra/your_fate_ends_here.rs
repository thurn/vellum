// Generated from the card store by `just card header`: notes go below the end marker.
//! Your Fate Ends Here {2}{W}
//! Instant
//!
//! Destroy target creature or planeswalker with mana value 3 or greater. Surveil 1. (Look at the
//! top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 8761887b6052, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YourFateEndsHere
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(3)]),
                Filter::All(&[Filter::Types(Types::PLANESWALKER), mana_value_at_least(3)]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), surveil(you(), 1)]))])
    .card();
