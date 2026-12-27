// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverblade Paladin {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, both creatures have double strike.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverbladePaladin
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();
