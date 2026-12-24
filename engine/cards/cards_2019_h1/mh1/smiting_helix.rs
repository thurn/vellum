// Generated from the card store by `just card header`: notes go below the end marker.
//! Smiting Helix {3}{B}
//! Sorcery
//!
//! Smiting Helix deals 3 damage to any target and you gain 3 life.
//! Flashback {R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 18889bbcfa49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmitingHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}{W}"),
        parts: &[],
    }])
    .card();
