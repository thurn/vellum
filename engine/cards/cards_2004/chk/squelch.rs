// Generated from the card store by `just card header`: notes go below the end marker.
//! Squelch {1}{U}
//! Instant
//!
//! Counter target activated ability. (Mana abilities can't be targeted.)
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squelch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();
