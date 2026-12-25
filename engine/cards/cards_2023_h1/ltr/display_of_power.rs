// Generated from the card store by `just card header`: notes go below the end marker.
//! Display of Power {1}{R}{R}
//! Instant
//!
//! This spell can't be copied.
//! Copy any number of target instant and/or sorcery spells. You may choose new targets for the
//! copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisplayOfPower
    .abilities(&[Ability::spell()
        .cant_be_copied()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Spell,
            instant_or_sorcery(),
        ))
        .effect(&copy_spell(target()))])
    .card();
