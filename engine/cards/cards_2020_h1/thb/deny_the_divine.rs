// Generated from the card store by `just card header`: notes go below the end marker.
//! Deny the Divine {2}{U}
//! Instant
//!
//! Counter target creature or enchantment spell. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenyTheDivine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
        ))
        .effect(&counter_and_exile(target()))])
    .card();
