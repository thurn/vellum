// Generated from the card store by `just card header`: notes go below the end marker.
//! Vote Out {3}{B}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread e46a30aa94fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoteOut
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
