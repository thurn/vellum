// Generated from the card store by `just card header`: notes go below the end marker.
//! No Escape {2}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
//! Scry 1.
// End of the generated card header.
// Phase draft db6919067de1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoEscape
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[counter_and_exile(target()), scry(you(), 1)]))])
    .card();
