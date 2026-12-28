// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhaustion {2}{U}
//! Sorcery
//!
//! Creatures and lands target opponent controls don't untap during their next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exhaustion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::CREATURE.union(Types::LAND)),
        )))])
    .card();
