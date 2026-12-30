// Generated from the card store by `just card header`: notes go below the end marker.
//! Misstep {1}{U}
//! Sorcery
//!
//! Creatures target player controls don't untap during that player's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Misstep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::CREATURE),
        )))])
    .card();
