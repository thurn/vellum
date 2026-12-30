// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Vapors {1}{U}
//! Sorcery
//!
//! Lands target player controls don't untap during their next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaVapors
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::LAND),
        )))])
    .card();
