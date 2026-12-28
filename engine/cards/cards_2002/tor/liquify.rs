// Generated from the card store by `just card header`: notes go below the end marker.
//! Liquify {2}{U}
//! Instant
//!
//! Counter target spell with mana value 3 or less. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Liquify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(3)))
        .effect(&counter_and_exile(target()))])
    .card();
