// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Reckoning {1}{W}
//! Sorcery
//!
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may
//! cast this spell as though it had flash. (You may cast it any time you could cast an instant.)
//! Destroy target tapped creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MASTERY: Condition = spell_mastery();

pub static CARD: CardDef = Printed::SwiftReckoning
    .flash_if(&MASTERY)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
