// Generated from the card store by `just card header`: notes go below the end marker.
//! Deny the Divine {2}{U}
//! Instant
//!
//! Counter target creature or enchantment spell. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
// End of the generated card header.
// Phase draft d3578ce6fb4a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenyTheDivine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&counter_and_exile(target()))])
    .card();
