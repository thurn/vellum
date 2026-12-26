// Generated from the card store by `just card header`: notes go below the end marker.
//! No Escape {2}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
//! Scry 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoEscape
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[counter_and_exile(target()), scry(you(), 1)]))])
    .card();
